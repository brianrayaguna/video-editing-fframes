#!/usr/bin/env python3
"""Rights, licensing, provenance, and editorial fact-check governance gate.

Cross-verifies episode rights manifests against `assets/fonts/MANIFEST.json` and
`assets/maps/CREDITS.json`, plus music sync/master/Content-ID, archival licensing,
PII/trademark clearance, and fact/border citations.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
CLEARED_CONTENT_ID_STATES = {"cleared", "whitelisted", "royalty_free"}
VALID_ARCHIVAL_LICENSES = {"public_domain", "creative_commons", "fair_use", "licensed"}


def _load_registered_ofl_fonts(repo_root: Path) -> set[str]:
    manifest = repo_root / "assets" / "fonts" / "MANIFEST.json"
    if not manifest.exists():
        return set()
    data = json.loads(manifest.read_text(encoding="utf-8"))
    families: set[str] = set()
    for entry in data.get("fonts", []):
        fam = str(entry.get("family", "")).strip().lower()
        if fam:
            families.add(fam)
        for fobj in entry.get("files", []):
            fname = str(fobj.get("file", "")).strip().lower()
            if fname:
                families.add(fname)
    return families


def _load_registered_map_datasets(repo_root: Path) -> dict[str, dict]:
    credits_path = repo_root / "assets" / "maps" / "CREDITS.json"
    if not credits_path.exists():
        return {}
    data = json.loads(credits_path.read_text(encoding="utf-8"))
    return {str(d.get("id", "")): d for d in data.get("datasets", []) if d.get("id")}


def audit_rights_manifest(manifest_path: Path, *, repo_root: Path = REPO_ROOT) -> dict:
    """Validate rights, licensing, attribution, PII/trademark, and fact-check clearance."""
    payload = json.loads(manifest_path.read_text(encoding="utf-8"))
    ofl_fonts = _load_registered_ofl_fonts(repo_root)
    map_datasets = _load_registered_map_datasets(repo_root)

    hard_failures: list[dict] = []
    advisories: list[dict] = []
    required_credits: list[str] = []

    if not str(payload.get("chain_of_title_owner", "")).strip():
        hard_failures.append({
            "rule": "PII_TRADEMARK_UNCLEARED",
            "detail": "chain_of_title_owner must be non-empty.",
        })

    if not bool(payload.get("pii_and_trademark_cleared", False)):
        hard_failures.append({
            "rule": "PII_TRADEMARK_UNCLEARED",
            "detail": "pii_and_trademark_cleared is False; trademark/logo/PII review incomplete.",
        })

    for font in payload.get("fonts", []):
        fam = str(font.get("family", "")).strip()
        lic = str(font.get("license", "")).strip().lower()
        receipt = str(font.get("commercial_receipt", "")).strip() or str(font.get("license_receipt", "")).strip()
        in_ofl = fam.lower() in ofl_fonts
        if not in_ofl and not receipt:
            hard_failures.append({
                "rule": "FONT_LICENSE_UNVERIFIED",
                "detail": f"Font '{fam}' ({lic}) is not in assets/fonts/MANIFEST.json and lacks commercial_receipt/license_receipt proof.",
            })

    for track in payload.get("music", []):
        title = str(track.get("title", "untitled"))
        sync_ok = bool(track.get("sync_cleared", False))
        master_ok = bool(track.get("master_cleared", False))
        cid = str(track.get("content_id_status", "uncleared")).strip().lower()
        if not (sync_ok and master_ok and cid in CLEARED_CONTENT_ID_STATES):
            hard_failures.append({
                "rule": "MUSIC_CLEARANCE_MISSING",
                "detail": f"Music '{title}' clearance incomplete (sync={sync_ok}, master={master_ok}, content_id={cid}).",
            })

    for arch in payload.get("archival_media", []):
        asset = str(arch.get("asset", "unknown"))
        ltype = str(arch.get("license_type", "unknown")).strip().lower()
        attrib = str(arch.get("attribution", "")).strip()
        if ltype not in VALID_ARCHIVAL_LICENSES:
            hard_failures.append({
                "rule": "ARCHIVAL_LICENSE_MISSING",
                "detail": f"Archival asset '{asset}' has unverified license_type '{ltype}'.",
            })
        elif ltype in ("creative_commons", "licensed", "fair_use") and not attrib:
            hard_failures.append({
                "rule": "ARCHIVAL_LICENSE_MISSING",
                "detail": f"Archival asset '{asset}' ({ltype}) requires non-empty attribution.",
            })
        if attrib:
            required_credits.append(attrib)

    for ds in payload.get("cartographic_datasets", []):
        ds_id = str(ds.get("dataset_id", "")).strip()
        credit = str(ds.get("credit_on_screen", "")).strip()
        registered = map_datasets.get(ds_id)
        if registered is None and not credit:
            hard_failures.append({
                "rule": "MAP_ATTRIBUTION_MISSING",
                "detail": f"Unregistered cartographic dataset '{ds_id}' missing credit_on_screen.",
            })
        elif not credit:
            advisories.append({
                "rule": "MAP_ATTRIBUTION_MISSING",
                "detail": f"Dataset '{ds_id}' omitted recommended on-screen credit '{registered.get('on_screen_credit', '')}'.",
            })
        if credit:
            required_credits.append(credit)

    for fc in payload.get("fact_checks", []):
        claim = str(fc.get("claim", ""))
        src = str(fc.get("source_url", "")).strip()
        verified = bool(fc.get("verified", False))
        if not verified or not src:
            hard_failures.append({
                "rule": "FACT_CHECK_UNVERIFIED",
                "detail": f"Fact claim '{claim[:60]}' is unverified or missing source_url.",
            })
        if fc.get("geopolitical_borders_verified") is False:
            hard_failures.append({
                "rule": "MAP_BORDERS_UNVERIFIED",
                "detail": f"Fact claim '{claim[:60]}' has geopolitical_borders_verified=False.",
            })

    return {
        "status": "FAIL" if hard_failures else "PASS",
        "episode_id": payload.get("episode_id", ""),
        "hard_failures": hard_failures,
        "advisories": advisories,
        "required_credits": required_credits,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Audit episode rights, licensing, and fact-check manifest.")
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--json-out", type=Path, default=None)
    args = parser.parse_args(argv)

    report = audit_rights_manifest(args.manifest)
    rendered = json.dumps(report, indent=2)
    if args.json_out:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(rendered + "\n", encoding="utf-8")
    print(rendered)
    return 0 if report["status"] == "PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())
