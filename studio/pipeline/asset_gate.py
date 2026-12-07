#!/usr/bin/env python3
"""Pre-code Episode Blueprint asset verifier (real GeoJSON polygons & transparent-alpha PNG props).

Brand-neutral Studio gate parameterized by `BrandGuardrails.directing`:
  - Verifies every entry in `episode_blueprint.json`'s `asset_manifest` exists on disk.
  - When `forbid_bbox_geojson` is enabled, rejects axis-aligned 4-vertex rectangular placeholders
    for geographic territory polygons (countries, provinces, states, regions, islands, lakes).
  - When `require_prop_alpha` is enabled, verifies PNG prop/cutout/icon assets carry an alpha
    channel (RGBA, Grayscale+Alpha, or indexed PNG with `tRNS` transparency chunk).
"""

from __future__ import annotations

import argparse
import json
import os
import struct
import sys
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.brand import BrandGuardrails, resolve_brand

_PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
_GEOJSON_KINDS = frozenset({"geojson", "territory", "polygon", "vector_map", "border", "country", "region"})
_PROP_KINDS = frozenset({"prop", "cutout", "icon", "illustration", "sprite", "landmark"})


def inspect_png_header(path: Path) -> dict[str, Any]:
    """Stream PNG IHDR (33 bytes) and seek chunks only for indexed PNGs needing `tRNS`."""
    with path.open("rb") as fh:
        head = fh.read(33)
        if len(head) < 33 or head[:8] != _PNG_SIGNATURE:
            raise ValueError("not a valid PNG file")
        ihdr_len, ihdr_type = struct.unpack(">I4s", head[8:16])
        if ihdr_type != b"IHDR" or ihdr_len < 13:
            raise ValueError("missing PNG IHDR chunk")
        width, height, bit_depth, color_type = struct.unpack(">IIBB", head[16:26])
        has_trns = False
        if color_type == 3:
            fh.seek(8 + 12 + ihdr_len, os.SEEK_SET)
            while True:
                hdr = fh.read(8)
                if len(hdr) < 8:
                    break
                chunk_len, chunk_type = struct.unpack(">I4s", hdr)
                if chunk_type == b"tRNS":
                    has_trns = True
                    break
                if chunk_type == b"IEND":
                    break
                fh.seek(chunk_len + 4, os.SEEK_CUR)
    has_alpha = color_type in (4, 6) or (color_type == 3 and has_trns)
    return {
        "width": width,
        "height": height,
        "bit_depth": bit_depth,
        "color_type": color_type,
        "has_alpha": has_alpha,
    }


def _is_axis_aligned_rectangle(ring: list[Any], tol: float = 1e-4) -> bool:
    """Return True if a GeoJSON linear ring represents a crude 4-corner axis-aligned rectangle."""
    pts: list[tuple[float, float]] = []
    for coord in ring:
        if not isinstance(coord, (list, tuple)) or len(coord) < 2:
            continue
        pts.append((float(coord[0]), float(coord[1])))
    if len(pts) >= 2 and abs(pts[0][0] - pts[-1][0]) <= tol and abs(pts[0][1] - pts[-1][1]) <= tol:
        pts = pts[:-1]
    if len(pts) != 4:
        return False
    xs = sorted({round(p[0], 4) for p in pts})
    ys = sorted({round(p[1], 4) for p in pts})
    if len(xs) != 2 or len(ys) != 2:
        return False
    # All 4 corners must form the Cartesian product of 2 x-values and 2 y-values
    corners = {(xs[0], ys[0]), (xs[0], ys[1]), (xs[1], ys[0]), (xs[1], ys[1])}
    rounded_pts = {(round(p[0], 4), round(p[1], 4)) for p in pts}
    return rounded_pts == corners


def _iter_geojson_exterior_rings(obj: Any) -> list[list[Any]]:
    rings: list[list[Any]] = []
    if not isinstance(obj, dict):
        return rings
    gtype = obj.get("type")
    if gtype == "FeatureCollection":
        for feat in obj.get("features") or []:
            rings.extend(_iter_geojson_exterior_rings(feat))
    elif gtype == "Feature":
        rings.extend(_iter_geojson_exterior_rings(obj.get("geometry")))
    elif gtype == "GeometryCollection":
        for geom in obj.get("geometries") or []:
            rings.extend(_iter_geojson_exterior_rings(geom))
    elif gtype == "Polygon":
        coords = obj.get("coordinates") or []
        if coords and isinstance(coords[0], list):
            rings.append(coords[0])
    elif gtype == "MultiPolygon":
        for poly in obj.get("coordinates") or []:
            if poly and isinstance(poly[0], list):
                rings.append(poly[0])
    return rings


def _resolve_asset_path(raw_path: str, *, target_dir: Path | None, repo_root: Path) -> Path:
    p = Path(raw_path)
    if p.is_absolute():
        return p
    if target_dir is not None:
        candidate = target_dir / p
        if candidate.exists():
            return candidate
    repo_candidate = repo_root / p
    if repo_candidate.exists():
        return repo_candidate
    return (target_dir / p) if target_dir is not None else repo_candidate


def evaluate_asset_manifest(
    blueprint: dict[str, Any],
    *,
    target_dir: Path | None = None,
    brand: BrandGuardrails | str | None = None,
    repo_root: Path = REPO_ROOT,
    forbid_bbox_geojson: bool | None = None,
    require_prop_alpha: bool | None = None,
) -> dict[str, Any]:
    """Validate an Episode Blueprint's `asset_manifest` entries against existence, GeoJSON, and alpha rules."""
    guardrails = resolve_brand(brand, document=blueprint, repo_root=repo_root)
    eff_forbid_bbox = (
        forbid_bbox_geojson if forbid_bbox_geojson is not None else guardrails.directing.forbid_bbox_geojson
    )
    eff_require_alpha = (
        require_prop_alpha if require_prop_alpha is not None else guardrails.directing.require_prop_alpha
    )

    manifest = blueprint.get("asset_manifest") or []
    findings: list[dict[str, Any]] = []
    checked = 0

    for entry in manifest:
        if not isinstance(entry, dict):
            continue
        checked += 1
        asset_id = str(entry.get("id", f"asset_{checked}"))
        kind = str(entry.get("kind", "")).strip().lower()
        raw_path = str(entry.get("path", "")).strip()
        if not raw_path:
            findings.append({
                "rule": "ASSET_MANIFEST_MISSING_FILE",
                "severity": "high",
                "asset_id": asset_id,
                "detail": f"Asset '{asset_id}' declares an empty path.",
            })
            continue

        resolved = _resolve_asset_path(raw_path, target_dir=target_dir, repo_root=repo_root)
        if not resolved.is_file():
            findings.append({
                "rule": "ASSET_MANIFEST_MISSING_FILE",
                "severity": "high",
                "asset_id": asset_id,
                "detail": f"Asset '{asset_id}' ({kind}) not found on disk: {resolved}",
            })
            continue

        suffix = resolved.suffix.lower()
        if eff_forbid_bbox and (kind in _GEOJSON_KINDS or suffix == ".geojson"):
            try:
                payload = json.loads(resolved.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError) as exc:
                findings.append({
                    "rule": "ASSET_GEOJSON_BBOX_RECT",
                    "severity": "high",
                    "asset_id": asset_id,
                    "detail": f"GeoJSON asset '{asset_id}' is unreadable or invalid JSON: {exc}",
                })
                continue
            rings = _iter_geojson_exterior_rings(payload)
            if rings and all(_is_axis_aligned_rectangle(r) for r in rings):
                findings.append({
                    "rule": "ASSET_GEOJSON_BBOX_RECT",
                    "severity": "high",
                    "asset_id": asset_id,
                    "detail": (
                        f"GeoJSON asset '{asset_id}' ({resolved.name}) contains only 4-corner axis-aligned "
                        "bounding-box rectangle(s); replace with real Natural Earth or OSM territory polygons."
                    ),
                })

        if eff_require_alpha and kind in _PROP_KINDS and suffix == ".png":
            try:
                info = inspect_png_header(resolved)
            except (OSError, ValueError) as exc:
                findings.append({
                    "rule": "ASSET_PROP_MISSING_ALPHA",
                    "severity": "high",
                    "asset_id": asset_id,
                    "detail": f"PNG prop '{asset_id}' ({resolved.name}) failed header check: {exc}",
                })
                continue
            if info["width"] <= 0 or info["height"] <= 0 or not info["has_alpha"]:
                findings.append({
                    "rule": "ASSET_PROP_MISSING_ALPHA",
                    "severity": "high",
                    "asset_id": asset_id,
                    "detail": (
                        f"PNG prop '{asset_id}' ({resolved.name}) has color_type={info['color_type']} "
                        "without an alpha channel; prepare a transparent-background PNG cutout in media/."
                    ),
                })

    return {
        "brand": guardrails.brand_id,
        "status": "FAIL" if findings else "PASS",
        "assets_checked": checked,
        "findings": findings,
    }


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Verify Episode Blueprint asset_manifest files, GeoJSON polygons, and PNG alpha.")
    ap.add_argument("--blueprint", type=Path, required=True, help="Path to episode_blueprint.json")
    ap.add_argument("--target-dir", type=Path, default=None, help="Episode directory resolving relative media/ paths")
    ap.add_argument("--brand", type=str, default=None, help="Brand ID override")
    ap.add_argument("--repo-root", type=Path, default=REPO_ROOT)
    ap.add_argument("--json-out", type=Path, default=None)
    args = ap.parse_args(argv)

    bp = json.loads(args.blueprint.read_text(encoding="utf-8"))
    target_dir = args.target_dir or (args.blueprint.parent.parent if args.blueprint.parent.name == "docs" else args.blueprint.parent)
    report = evaluate_asset_manifest(bp, target_dir=target_dir, brand=args.brand, repo_root=args.repo_root)
    rendered = json.dumps(report, indent=2, ensure_ascii=False)
    if args.json_out:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(rendered + "\n", encoding="utf-8")
    print(rendered)
    return 0 if report["status"] == "PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())
