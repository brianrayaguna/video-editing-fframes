#!/usr/bin/env python3
"""Fetch and stitch commercial-safe Web Mercator satellite, DEM, and boundary assets.

Defaults to 100% free, commercial-safe open-data sources:
  - Satellite: VersaTiles `satellite-raster` (512px WebP, Sentinel-2 Global Mosaic CC BY 4.0
    + NASA Blue Marble Public Domain) or EOxCloudless 2016 (CC BY 4.0).
  - Elevation: Mapterhorn (512px Terrarium WebP, Copernicus DEM GLO-30 + open national DEMs)
    or AWS Terrain Tiles (256px Terrarium PNG with bathymetry).
  - Boundaries: geoBoundaries API v6 (CC BY 4.0) crisp ADM0/ADM1/ADM2 GeoJSON.

Uses only the Python standard library and `ffmpeg` (`tile=COLSxROWS`), requiring no Pillow/PIL.
Outputs conformal Web Mercator mosaics, `map_bounds.json` matching
`fframes_geoverum_kit::hd_terrain::MercSlabBounds`, and `<name>.credits.json`.

Examples:
    python3 brands/geoverum/tools/fetch_hd_map.py \
        --name nusantara_z7 --lon-min 99.84 --lon-max 122.34 --lat-min -12.55 --lat-max 8.41 \
        --zoom 7 --out-dir productions/geoverum-ep003-example/media/images

    python3 brands/geoverum/tools/fetch_hd_map.py \
        --name java_z9 --lon-min 105.0 --lon-max 114.6 --lat-min -8.8 --lat-max -5.8 \
        --zoom 9 --provider versatiles --dem-provider mapterhorn --borders IDN --admin-level ADM1 \
        --out-dir productions/geoverum-ep003-example/media/images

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

USER_AGENT = "GeoverumCartography/2.0 (+https://github.com/video-editing-fframes)"

SAT_PROVIDERS: dict[str, dict] = {
    "versatiles": {
        "url": "https://tiles.versatiles.org/tiles/satellite-raster/{z}/{x}/{y}",
        "ext": "webp",
        "tile_size": 512,
        "max_zoom": 12,
        "license": "CC BY 4.0 (Sentinel-2 Global Mosaic) + Public Domain (NASA Blue Marble)",
        "commercial_offline_safe": True,
        "on_screen_credit": "Imagery: Sentinel-2 / NASA Blue Marble via VersaTiles",
        "description_credit": (
            "Satellite imagery via VersaTiles (https://versatiles.org/sources/): "
            "Sentinel-2 Global Mosaic (CC BY 4.0) and NASA Blue Marble Next Generation (Public Domain)."
        ),
    },
    "eox2016": {
        "url": "https://tiles.maps.eox.at/wmts/1.0.0/s2cloudless_3857/default/g/{z}/{y}/{x}.jpg",
        "ext": "jpg",
        "tile_size": 256,
        "max_zoom": 14,
        "license": "CC BY 4.0",
        "commercial_offline_safe": True,
        "on_screen_credit": "Imagery: EOxCloudless 2016 (Copernicus Sentinel data)",
        "description_credit": (
            "EOxCloudless https://cloudless.eox.at by EOX IT Services GmbH "
            "(Contains modified Copernicus Sentinel data 2016 & 2017, CC BY 4.0)."
        ),
    },
    "esri": {
        "url": "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}",
        "ext": "jpg",
        "tile_size": 256,
        "max_zoom": 14,
        "license": "Esri Master License (online preview only; verify offline/commercial rights)",
        "commercial_offline_safe": False,
        "on_screen_credit": "Imagery: Esri, Earthstar Geographics",
        "description_credit": (
            "Esri, Vantor, Earthstar Geographics, and the GIS User Community "
            "(WARNING: Esri terms restrict offline export; prefer versatiles or eox2016 for publication)."
        ),
    },
}

DEM_PROVIDERS: dict[str, dict] = {
    "mapterhorn": {
        "url": "https://tiles.mapterhorn.com/{z}/{x}/{y}.webp",
        "ext": "webp",
        "tile_size": 512,
        "max_zoom": 14,
        "encoding": "terrarium",
        "license": "Open Data (CC BY 4.0 / Public Domain; offline & commercial permitted)",
        "commercial_offline_safe": True,
        "on_screen_credit": "Elevation: Mapterhorn (Copernicus DEM GLO-30)",
        "description_credit": (
            "Elevation tiles: Mapterhorn (https://mapterhorn.com/attribution), "
            "based on Copernicus DEM GLO-30 and open national elevation datasets."
        ),
    },
    "terrarium": {
        "url": "https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png",
        "ext": "png",
        "tile_size": 256,
        "max_zoom": 14,
        "encoding": "terrarium",
        "license": "Open Data (Mapzen / USGS / SRTM / ETOPO1)",
        "commercial_offline_safe": True,
        "on_screen_credit": "Elevation & bathymetry: AWS Terrain Tiles (SRTM / ETOPO1)",
        "description_credit": (
            "Elevation and bathymetry: AWS Terrain Tiles (Mapzen / Tilezen; USGS, SRTM, GMTED2010, ETOPO1)."
        ),
    },
}

GEOBOUNDARIES_API_URL = "https://www.geoboundaries.org/api/current/gbOpen/{iso3}/{adm}/"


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
    tile_size: int = 256,
) -> dict:
    if lon_min >= lon_max:
        raise ValueError(f"lon_min ({lon_min}) must be < lon_max ({lon_max})")
    if lat_min >= lat_max:
        raise ValueError(f"lat_min ({lat_min}) must be < lat_max ({lat_max})")
    if not (0 <= zoom <= 14):
        raise ValueError(f"zoom ({zoom}) must be in 0..=14")
    if tile_size not in (256, 512):
        raise ValueError(f"tile_size ({tile_size}) must be 256 or 512")

    x_min = lon_to_tile_x(lon_min, zoom)
    x_max = lon_to_tile_x(lon_max, zoom)
    y_min = lat_to_tile_y(lat_max, zoom)  # north has smaller tile y
    y_max = lat_to_tile_y(lat_min, zoom)

    cols = x_max - x_min + 1
    rows = y_max - y_min + 1
    slab_w = round(slab_d * (cols / rows), 4)
    return {
        "z": zoom,
        "tile_size": tile_size,
        "x_min": x_min,
        "x_max": x_max,
        "y_min": y_min,
        "y_max": y_max,
        "cols": cols,
        "rows": rows,
        "tile_count": cols * rows,
        "width": cols * tile_size,
        "height": rows * tile_size,
        "lon_min": tile_to_lon(x_min, zoom),
        "lon_max": tile_to_lon(x_max + 1, zoom),
        "lat_min": tile_to_lat(y_max + 1, zoom),
        "lat_max": tile_to_lat(y_min, zoom),
        "slab_w": slab_w,
        "slab_d": slab_d,
    }


def subdivide_grid_for_256(grid_512: dict) -> dict:
    """Return a zoom+1 256px tile grid covering the exact pixel extent of a 512px grid."""
    if grid_512["z"] >= 14:
        raise ValueError("Cannot subdivide zoom 14 grid to zoom 15")
    x_min = grid_512["x_min"] * 2
    x_max = (grid_512["x_max"] + 1) * 2 - 1
    y_min = grid_512["y_min"] * 2
    y_max = (grid_512["y_max"] + 1) * 2 - 1
    cols = x_max - x_min + 1
    rows = y_max - y_min + 1
    return {
        **grid_512,
        "z": grid_512["z"] + 1,
        "tile_size": 256,
        "x_min": x_min,
        "x_max": x_max,
        "y_min": y_min,
        "y_max": y_max,
        "cols": cols,
        "rows": rows,
        "tile_count": cols * rows,
        "width": cols * 256,
        "height": rows * 256,
    }


def _is_valid_image_bytes(data: bytes, ext: str) -> bool:
    e = ext.lower().lstrip(".")
    if e == "webp":
        return len(data) >= 12 and data[:4] == b"RIFF" and data[8:12] == b"WEBP"
    if e == "png":
        return len(data) >= 24 and data[:8] == b"\x89PNG\r\n\x1a\n"
    if e in ("jpg", "jpeg"):
        return len(data) >= 32 and data[:2] == b"\xff\xd8"
    return len(data) > 32


def _download_one(url: str, dst: Path, retries: int = 4, ext: str | None = None) -> None:
    if dst.exists() and dst.stat().st_size > 16:
        if ext is None or _is_valid_image_bytes(dst.read_bytes(), ext):
            return
    last_err: Exception | None = None
    for attempt in range(retries):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
            with urllib.request.urlopen(req, timeout=30) as resp:
                data = resp.read()
            if ext is not None:
                if not _is_valid_image_bytes(data, ext):
                    raise RuntimeError(f"Invalid {ext} tile ({len(data)} bytes) from {url}")
            elif len(data) <= 16:
                raise RuntimeError(f"Suspiciously small response ({len(data)} bytes) from {url}")
            dst.write_bytes(data)
            return
        except Exception as err:
            last_err = err
            time.sleep(0.6 * (attempt + 1))
    raise RuntimeError(f"Failed downloading {url}: {last_err}")


def fetch_and_stitch_layer(
    grid: dict,
    url_template: str,
    ext: str,
    out_file: Path,
    tile_dir: Path,
    workers: int,
    lossless_png: bool = False,
    target_size: tuple[int, int] | None = None,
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
        futs = [ex.submit(_download_one, url, path, 4, ext) for url, path in tasks]
        for fut in futs:
            fut.result()

    out_file.parent.mkdir(parents=True, exist_ok=True)
    vf = f"tile={grid['cols']}x{grid['rows']}"
    if target_size is not None and target_size != (grid["width"], grid["height"]):
        if lossless_png:
            raise ValueError("Refusing to rescale Terrarium DEM RGB tiles; keep native 1:1 grid")
        vf = f"{vf},scale={target_size[0]}:{target_size[1]}:flags=lanczos"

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
        vf,
        "-frames:v",
        "1",
    ]
    if lossless_png:
        cmd.extend(["-c:v", "png"])
    elif out_file.suffix.lower() in (".jpg", ".jpeg"):
        cmd.extend(["-q:v", "2"])
    cmd.append(str(out_file))
    subprocess.run(cmd, check=True)


def fetch_geoboundaries(
    iso3_codes: list[str],
    admin_level: str,
    out_dir: Path,
    prefix: str,
    simplified: bool = False,
) -> list[dict]:
    """Download crisp CC BY 4.0 administrative boundary GeoJSON via geoBoundaries API v6."""
    results: list[dict] = []
    out_dir.mkdir(parents=True, exist_ok=True)
    adm = admin_level.upper()
    if adm not in ("ADM0", "ADM1", "ADM2"):
        raise ValueError(f"Unsupported admin_level {adm}; expected ADM0, ADM1, or ADM2")

    for raw_code in iso3_codes:
        iso3 = raw_code.strip().upper()
        if not iso3:
            continue
        meta_url = GEOBOUNDARIES_API_URL.format(iso3=iso3, adm=adm)
        req = urllib.request.Request(meta_url, headers={"User-Agent": USER_AGENT})
        with urllib.request.urlopen(req, timeout=30) as resp:
            meta = json.loads(resp.read().decode("utf-8"))
        dl_key = "simplifiedGeometryGeoJSON" if simplified else "gjDownloadURL"
        gj_url = meta.get(dl_key) or meta.get("gjDownloadURL")
        if not gj_url:
            raise RuntimeError(f"geoBoundaries returned no GeoJSON URL for {iso3}/{adm}")
        out_path = out_dir / f"{prefix}_{iso3.lower()}_{adm.lower()}.geojson"
        _download_one(gj_url, out_path)
        results.append(
            {
                "iso3": iso3,
                "admin_level": adm,
                "file": out_path.name,
                "source_url": gj_url,
                "license": meta.get("boundaryLicense", "CC BY 4.0"),
                "boundary_name": meta.get("boundaryName", iso3),
            }
        )
    return results


def build_credits_document(
    name: str,
    layers: list[str],
    sat_provider_id: str | None,
    dem_provider_id: str | None,
    boundaries: list[dict],
) -> dict:
    entries: list[dict] = []
    on_screen: list[str] = []
    desc_lines: list[str] = []
    all_safe = True

    if "sat" in layers and sat_provider_id:
        p = SAT_PROVIDERS[sat_provider_id]
        all_safe = all_safe and bool(p["commercial_offline_safe"])
        entries.append(
            {
                "layer": "satellite",
                "provider": sat_provider_id,
                "license": p["license"],
                "commercial_offline_safe": p["commercial_offline_safe"],
                "credit": p["description_credit"],
            }
        )
        on_screen.append(p["on_screen_credit"])
        desc_lines.append(p["description_credit"])

    if "dem" in layers and dem_provider_id:
        p = DEM_PROVIDERS[dem_provider_id]
        all_safe = all_safe and bool(p["commercial_offline_safe"])
        entries.append(
            {
                "layer": "elevation",
                "provider": dem_provider_id,
                "license": p["license"],
                "commercial_offline_safe": p["commercial_offline_safe"],
                "credit": p["description_credit"],
            }
        )
        on_screen.append(p["on_screen_credit"])
        desc_lines.append(p["description_credit"])

    if boundaries:
        licenses = sorted({b.get("license", "CC BY 4.0") for b in boundaries})
        license_str = "; ".join(licenses)
        entries.append(
            {
                "layer": "boundaries",
                "provider": "geoboundaries",
                "license": license_str,
                "commercial_offline_safe": True,
                "files": [b["file"] for b in boundaries],
                "credit": f"Administrative boundaries: geoBoundaries (https://www.geoboundaries.org/, {license_str}).",
            }
        )
        on_screen.append(f"Borders: geoBoundaries ({license_str})")
        desc_lines.append(
            f"Administrative boundaries: geoBoundaries (https://www.geoboundaries.org/, {license_str})."
        )

    return {
        "schema_version": 2,
        "asset_name": name,
        "commercial_offline_safe": all_safe,
        "on_screen_credit": " | ".join(on_screen),
        "youtube_description_credit": "\n".join(desc_lines),
        "sources": entries,
    }


def run_self_test() -> int:
    grid_256 = compute_tile_grid(99.85, 122.30, -12.50, 8.35, zoom=8, slab_d=30.0, tile_size=256)
    assert grid_256["x_min"] == 199 and grid_256["x_max"] == 214, f"unexpected x bounds: {grid_256}"
    assert grid_256["y_min"] == 122 and grid_256["y_max"] == 136, f"unexpected y bounds: {grid_256}"
    assert grid_256["cols"] == 16 and grid_256["rows"] == 15
    assert grid_256["width"] == 4096 and grid_256["height"] == 3840
    assert abs(grid_256["slab_w"] - 32.0) < 1e-4

    grid_512 = compute_tile_grid(99.85, 122.30, -12.50, 8.35, zoom=7, slab_d=30.0, tile_size=512)
    assert grid_512["width"] == grid_512["cols"] * 512
    assert grid_512["height"] == grid_512["rows"] * 512
    sub_256 = subdivide_grid_for_256(grid_512)
    assert sub_256["z"] == 8
    assert sub_256["width"] == grid_512["width"]
    assert sub_256["height"] == grid_512["height"]

    credits = build_credits_document("test_map", ["sat", "dem"], "versatiles", "mapterhorn", [])
    assert credits["commercial_offline_safe"] is True
    assert "VersaTiles" in credits["on_screen_credit"]
    assert "Mapterhorn" in credits["on_screen_credit"]

    esri_credits = build_credits_document("esri_map", ["sat", "dem"], "esri", "terrarium", [])
    assert esri_credits["commercial_offline_safe"] is False

    print("SELF-TEST PASS: 256px/512px Mercator grids, subdivision, and license credits verified.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Fetch commercial-safe Web Mercator satellite, DEM, and boundary assets."
    )
    parser.add_argument("--self-test", action="store_true", help="Run offline unit self-test")
    parser.add_argument("--name", help="Output layer prefix (e.g. nusantara_hero_z7)")
    parser.add_argument("--lon-min", type=float, help="West longitude in degrees")
    parser.add_argument("--lon-max", type=float, help="East longitude in degrees")
    parser.add_argument("--lat-min", type=float, help="South latitude in degrees")
    parser.add_argument("--lat-max", type=float, help="North latitude in degrees")
    parser.add_argument(
        "--zoom",
        type=int,
        default=7,
        help="Web Mercator zoom level (default: 7 for 512px VersaTiles/Mapterhorn = z8 equivalent)",
    )
    parser.add_argument(
        "--provider",
        choices=sorted(SAT_PROVIDERS.keys()),
        default="versatiles",
        help="Satellite provider (default: versatiles — CC BY 4.0 + Public Domain, 512px)",
    )
    parser.add_argument(
        "--dem-provider",
        choices=sorted(DEM_PROVIDERS.keys()),
        default="mapterhorn",
        help="DEM elevation provider (default: mapterhorn — 512px Terrarium WebP, Copernicus GLO-30)",
    )
    parser.add_argument("--slab-d", type=float, default=30.0, help="3D terrain slab depth in meters (default: 30.0)")
    parser.add_argument("--layers", default="sat,dem", help="Comma-separated layers: sat, dem (default: sat,dem)")
    parser.add_argument(
        "--borders",
        default="",
        help="Optional comma-separated ISO3 codes for crisp geoBoundaries GeoJSON (e.g. IDN,MYS,SGP)",
    )
    parser.add_argument(
        "--admin-level",
        default="ADM1",
        choices=["ADM0", "ADM1", "ADM2"],
        help="geoBoundaries administrative level (default: ADM1)",
    )
    parser.add_argument(
        "--simplified-borders",
        action="store_true",
        help="Download geoBoundaries simplified GeoJSON instead of full resolution",
    )
    parser.add_argument("--out-dir", type=Path, help="Output directory (e.g. productions/<ep>/media/images)")
    parser.add_argument("--workers", type=int, default=16, help="Concurrent tile download threads (default: 16)")
    parser.add_argument("--keep-tiles", action="store_true", help="Keep raw tile directory instead of cleaning up")
    parser.add_argument("--dry-run", action="store_true", help="Print computed tile grid and credits without downloading")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()

    required = [args.name, args.lon_min, args.lon_max, args.lat_min, args.lat_max, args.out_dir]
    if any(v is None for v in required):
        parser.error("--name, --lon-min, --lon-max, --lat-min, --lat-max, and --out-dir are required (or use --self-test)")

    layers = [s.strip().lower() for s in args.layers.split(",") if s.strip()]
    sat_cfg = SAT_PROVIDERS[args.provider]
    dem_cfg = DEM_PROVIDERS[args.dem_provider]

    if "sat" in layers and args.zoom > sat_cfg["max_zoom"]:
        parser.error(f"--zoom {args.zoom} exceeds max_zoom {sat_cfg['max_zoom']} for provider '{args.provider}'")
    if "dem" in layers and args.zoom > dem_cfg["max_zoom"]:
        parser.error(f"--zoom {args.zoom} exceeds max_zoom {dem_cfg['max_zoom']} for dem-provider '{args.dem_provider}'")

    # Anchor base grid on DEM tile size when DEM is enabled so Terrarium RGB is never resampled.
    base_tile_size = dem_cfg["tile_size"] if "dem" in layers else sat_cfg["tile_size"]
    grid = compute_tile_grid(
        args.lon_min,
        args.lon_max,
        args.lat_min,
        args.lat_max,
        args.zoom,
        args.slab_d,
        tile_size=base_tile_size,
    )
    grid["name"] = args.name
    grid["provider"] = args.provider if "sat" in layers else None
    grid["dem_provider"] = args.dem_provider if "dem" in layers else None

    if args.dry_run:
        credits = build_credits_document(
            args.name,
            layers,
            args.provider if "sat" in layers else None,
            args.dem_provider if "dem" in layers else None,
            [],
        )
        print(json.dumps({"grid": grid, "credits": credits}, indent=2))
        return 0

    if shutil.which("ffmpeg") is None:
        print("ERROR: ffmpeg not found on PATH", file=sys.stderr)
        return 2

    if "sat" in layers and not sat_cfg["commercial_offline_safe"]:
        print(
            f"WARNING: provider '{args.provider}' restricts offline/commercial export. "
            "Prefer --provider versatiles or --provider eox2016 for YouTube/commercial publishing.",
            file=sys.stderr,
        )

    tmp_root = (args.out_dir / f".tiles_{args.name}") if args.keep_tiles else Path(tempfile.mkdtemp(prefix="geoverum_tiles_"))
    boundaries: list[dict] = []
    try:
        if "dem" in layers:
            dem_out = args.out_dir / f"{args.name}_dem.png"
            fetch_and_stitch_layer(
                grid,
                dem_cfg["url"],
                dem_cfg["ext"],
                dem_out,
                tmp_root / "dem",
                args.workers,
                lossless_png=True,
            )
            grid["dem_file"] = dem_out.name

        if "sat" in layers:
            sat_out = args.out_dir / f"{args.name}_sat.jpg"
            sat_grid = grid
            target_size: tuple[int, int] | None = None
            if sat_cfg["tile_size"] == 256 and base_tile_size == 512:
                if args.zoom + 1 <= sat_cfg["max_zoom"]:
                    sat_grid = subdivide_grid_for_256(grid)
                else:
                    target_size = (grid["width"], grid["height"])
            elif sat_cfg["tile_size"] == 512 and base_tile_size == 256:
                target_size = (grid["width"], grid["height"])
            fetch_and_stitch_layer(
                sat_grid,
                sat_cfg["url"],
                sat_cfg["ext"],
                sat_out,
                tmp_root / "sat",
                args.workers,
                lossless_png=False,
                target_size=target_size,
            )
            grid["sat_file"] = sat_out.name

        if args.borders.strip():
            iso_list = [c.strip() for c in args.borders.split(",") if c.strip()]
            boundaries = fetch_geoboundaries(
                iso_list,
                args.admin_level,
                args.out_dir,
                args.name,
                simplified=args.simplified_borders,
            )
            grid["boundaries"] = boundaries
    finally:
        if not args.keep_tiles:
            shutil.rmtree(tmp_root, ignore_errors=True)

    credits = build_credits_document(
        args.name,
        layers,
        args.provider if "sat" in layers else None,
        args.dem_provider if "dem" in layers else None,
        boundaries,
    )
    credits_path = args.out_dir / f"{args.name}.credits.json"
    credits_path.write_text(json.dumps(credits, indent=2) + "\n", encoding="utf-8")
    grid["credits_file"] = credits_path.name

    bounds_path = args.out_dir / "map_bounds.json"
    existing = {}
    if bounds_path.exists():
        try:
            existing = json.loads(bounds_path.read_text(encoding="utf-8"))
        except Exception:
            existing = {}
    existing[args.name] = grid
    bounds_path.write_text(json.dumps(existing, indent=2) + "\n", encoding="utf-8")

    print(json.dumps({"grid": grid, "credits": credits}, indent=2))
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
