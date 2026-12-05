#!/usr/bin/env python3
"""Fetch and stitch Web Mercator Ultra-HD satellite + AWS Terrarium DEM mosaics.

Uses only the Python standard library and `ffmpeg` (`tile=COLSxROWS`), requiring no Pillow/PIL.
Outputs conformal Web Mercator mosaics and exact bounding metadata matching
`fframes_geoverum_kit::hd_terrain::MercSlabBounds`.

Examples:
    python3 brands/geoverum/tools/fetch_hd_map.py \
        --name hero_z8 --lon-min 99.84 --lon-max 122.34 --lat-min -12.55 --lat-max 8.41 \
        --zoom 8 --out-dir productions/geoverum-ep003-example/media/images

    python3 brands/geoverum/tools/fetch_hd_map.py --self-test
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import math
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

ESRI_SAT_URL = "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}"
TERRARIUM_DEM_URL = "https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png"
USER_AGENT = "GeoverumCartography/1.0"


def lon_to_tile_x(lon_deg: float, zoom: int) -> int:
    n = 1 << zoom
    x = int(math.floor((lon_deg + 180.0) / 360.0 * n))
    return max(0, min(n - 1, x))


def lat_to_tile_y(lat_deg: float, zoom: int) -> int:
    lat_c = max(-85.05112878, min(85.05112878, lat_deg))
    rad = math.radians(lat_c)
    n = 1 << zoom
    y = int(math.floor((1.0 - math.log(math.tan(rad) + 1.0 / math.cos(rad)) / math.pi) / 2.0 * n))
    return max(0, min(n - 1, y))


def tile_to_lon(x: float, zoom: int) -> float:
    return x / float(1 << zoom) * 360.0 - 180.0


def tile_to_lat(y: float, zoom: int) -> float:
    n = math.pi - 2.0 * math.pi * y / float(1 << zoom)
    return math.degrees(math.atan(0.5 * (math.exp(n) - math.exp(-n))))


def compute_tile_grid(
    lon_min: float,
    lon_max: float,
    lat_min: float,
    lat_max: float,
    zoom: int,
    slab_d: float = 30.0,
) -> dict:
    if lon_min >= lon_max:
        raise ValueError(f"lon_min ({lon_min}) must be < lon_max ({lon_max})")
    if lat_min >= lat_max:
        raise ValueError(f"lat_min ({lat_min}) must be < lat_max ({lat_max})")
    if not (0 <= zoom <= 14):
        raise ValueError(f"zoom ({zoom}) must be in 0..=14")

    x_min = lon_to_tile_x(lon_min, zoom)
    x_max = lon_to_tile_x(lon_max, zoom)
    y_min = lat_to_tile_y(lat_max, zoom)  # north has smaller tile y
    y_max = lat_to_tile_y(lat_min, zoom)

    cols = x_max - x_min + 1
    rows = y_max - y_min + 1
    slab_w = round(slab_d * (cols / rows), 4)
    return {
        "z": zoom,
        "x_min": x_min,
        "x_max": x_max,
        "y_min": y_min,
        "y_max": y_max,
        "cols": cols,
        "rows": rows,
        "tile_count": cols * rows,
        "width": cols * 256,
        "height": rows * 256,
        "lon_min": tile_to_lon(x_min, zoom),
        "lon_max": tile_to_lon(x_max + 1, zoom),
        "lat_min": tile_to_lat(y_max + 1, zoom),
        "lat_max": tile_to_lat(y_min, zoom),
        "slab_w": slab_w,
        "slab_d": slab_d,
    }


def _download_one(url: str, dst: Path, retries: int = 3) -> None:
    if dst.exists() and dst.stat().st_size > 200:
        return
    last_err: Exception | None = None
    for attempt in range(retries):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
            with urllib.request.urlopen(req, timeout=25) as resp:
                data = resp.read()
            if len(data) <= 200:
                raise RuntimeError(f"Suspiciously small tile ({len(data)} bytes) from {url}")
            dst.write_bytes(data)
            return
        except Exception as err:
            last_err = err
            time.sleep(0.5 * (attempt + 1))
    raise RuntimeError(f"Failed downloading {url}: {last_err}")


def fetch_and_stitch_layer(
    grid: dict,
    url_template: str,
    ext: str,
    out_file: Path,
    tile_dir: Path,
    workers: int,
) -> None:
    tile_dir.mkdir(parents=True, exist_ok=True)
    z = grid["z"]
    tasks: list[tuple[str, Path]] = []
    idx = 0
    for y in range(grid["y_min"], grid["y_max"] + 1):
        for x in range(grid["x_min"], grid["x_max"] + 1):
            url = url_template.format(z=z, x=x, y=y)
            tasks.append((url, tile_dir / f"tile_{idx:05d}.{ext}"))
            idx += 1

    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as ex:
        futs = [ex.submit(_download_one, url, path) for url, path in tasks]
        for fut in futs:
            fut.result()

    out_file.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        "ffmpeg",
        "-y",
        "-loglevel",
        "error",
        "-framerate",
        "1",
        "-i",
        str(tile_dir / f"tile_%05d.{ext}"),
        "-vf",
        f"tile={grid['cols']}x{grid['rows']}",
        "-frames:v",
        "1",
    ]
    if ext == "jpg":
        cmd.extend(["-q:v", "2"])
    cmd.append(str(out_file))
    subprocess.run(cmd, check=True)


def run_self_test() -> int:
    grid = compute_tile_grid(99.85, 122.30, -12.50, 8.35, zoom=8, slab_d=30.0)
    assert grid["x_min"] == 199 and grid["x_max"] == 214, f"unexpected x bounds: {grid}"
    assert grid["y_min"] == 122 and grid["y_max"] == 136, f"unexpected y bounds: {grid}"
    assert grid["cols"] == 16 and grid["rows"] == 15
    assert grid["width"] == 4096 and grid["height"] == 3840
    assert abs(grid["slab_w"] - 32.0) < 1e-4
    assert grid["lon_min"] <= 99.85 and grid["lon_max"] >= 122.30
    assert grid["lat_min"] <= -12.50 and grid["lat_max"] >= 8.35
    print("SELF-TEST PASS: Web Mercator tile grid & conformal bounds verified.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Fetch and stitch Web Mercator Esri World Imagery + AWS Terrarium DEM mosaics."
    )
    parser.add_argument("--self-test", action="store_true", help="Run offline unit self-test")
    parser.add_argument("--name", help="Output layer prefix (e.g. nusantara_hero_z8)")
    parser.add_argument("--lon-min", type=float, help="West longitude in degrees")
    parser.add_argument("--lon-max", type=float, help="East longitude in degrees")
    parser.add_argument("--lat-min", type=float, help="South latitude in degrees")
    parser.add_argument("--lat-max", type=float, help="North latitude in degrees")
    parser.add_argument("--zoom", type=int, default=8, help="Web Mercator zoom level (default: 8)")
    parser.add_argument("--slab-d", type=float, default=30.0, help="3D terrain slab depth in meters (default: 30.0)")
    parser.add_argument("--layers", default="sat,dem", help="Comma-separated layers: sat, dem (default: sat,dem)")
    parser.add_argument("--out-dir", type=Path, help="Output directory (e.g. productions/<ep>/media/images)")
    parser.add_argument("--workers", type=int, default=24, help="Concurrent tile download threads (default: 24)")
    parser.add_argument("--keep-tiles", action="store_true", help="Keep raw tile directory instead of cleaning up")
    parser.add_argument("--dry-run", action="store_true", help="Print computed tile grid and MercSlabBounds without downloading")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()

    required = [args.name, args.lon_min, args.lon_max, args.lat_min, args.lat_max, args.out_dir]
    if any(v is None for v in required):
        parser.error("--name, --lon-min, --lon-max, --lat-min, --lat-max, and --out-dir are required (or use --self-test)")

    grid = compute_tile_grid(args.lon_min, args.lon_max, args.lat_min, args.lat_max, args.zoom, args.slab_d)
    grid["name"] = args.name

    if args.dry_run:
        print(json.dumps(grid, indent=2))
        return 0

    if shutil.which("ffmpeg") is None:
        print("ERROR: ffmpeg not found on PATH", file=sys.stderr)
        return 2

    layers = [s.strip().lower() for s in args.layers.split(",") if s.strip()]
    tmp_root = (args.out_dir / f".tiles_{args.name}") if args.keep_tiles else Path(tempfile.mkdtemp(prefix="geoverum_tiles_"))
    try:
        if "sat" in layers:
            sat_out = args.out_dir / f"{args.name}_sat.jpg"
            fetch_and_stitch_layer(grid, ESRI_SAT_URL, "jpg", sat_out, tmp_root / "sat", args.workers)
            grid["sat_file"] = sat_out.name
        if "dem" in layers:
            dem_out = args.out_dir / f"{args.name}_dem.png"
            fetch_and_stitch_layer(grid, TERRARIUM_DEM_URL, "png", dem_out, tmp_root / "dem", args.workers)
            grid["dem_file"] = dem_out.name
    finally:
        if not args.keep_tiles:
            shutil.rmtree(tmp_root, ignore_errors=True)

    bounds_path = args.out_dir / "map_bounds.json"
    existing = {}
    if bounds_path.exists():
        try:
            existing = json.loads(bounds_path.read_text(encoding="utf-8"))
        except Exception:
            existing = {}
    existing[args.name] = grid
    bounds_path.write_text(json.dumps(existing, indent=2) + "\n", encoding="utf-8")

    print(json.dumps(grid, indent=2))
    print(
        "\nRust MercSlabBounds:\n"
        f"MercSlabBounds {{\n"
        f"    lon_min: {grid['lon_min']:.15},\n"
        f"    lon_max: {grid['lon_max']:.15},\n"
        f"    lat_min: {grid['lat_min']:.15},\n"
        f"    lat_max: {grid['lat_max']:.15},\n"
        f"    slab_w: {grid['slab_w']:.4},\n"
        f"    slab_d: {grid['slab_d']:.4},\n"
        f"}}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
