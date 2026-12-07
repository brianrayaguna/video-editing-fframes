#!/usr/bin/env python3
"""Per-Brand Visual Ledger: soft pre-production variety checker and append-only ledger recorder.

Computes perceptual Oklab color distance (Delta E_OK, Ottosson 2020 / W3C CSS Color 4) and
recency-weighted Gower mixed similarity over a Brand's configured rolling window using Python
standard library only.
"""

from __future__ import annotations

import argparse
import json
import math
import os
import re
import sys
import tempfile
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.brand import BrandGuardrails, BrandValidationError, load_brand, resolve_brand
from studio.pipeline.schema_validator import validate_against_schema

_HEX_RE = re.compile(r"^#([0-9A-Fa-f]{6})$")


class VisualLedgerError(ValueError):
    """Raised when Visual Ledger inputs, entries, or ledger files are malformed."""


def _srgb_channel_to_linear(channel: float) -> float:
    if channel <= 0.04045:
        return channel / 12.92
    return ((channel + 0.055) / 1.055) ** 2.4


def _cbrt(value: float) -> float:
    return math.copysign(abs(value) ** (1.0 / 3.0), value)


def hex_to_oklab(hex_color: str) -> tuple[float, float, float]:
    """Convert an sRGB hex color (#RRGGBB) to Oklab (L, a, b) per Ottosson (2020)."""
    if not isinstance(hex_color, str):
        raise VisualLedgerError(f"Expected #RRGGBB hex string, got {type(hex_color).__name__}")
    match = _HEX_RE.match(hex_color)
    if not match:
        raise VisualLedgerError(f"Invalid hex color {hex_color!r}; expected #RRGGBB")

    digits = match.group(1)
    r = _srgb_channel_to_linear(int(digits[0:2], 16) / 255.0)
    g = _srgb_channel_to_linear(int(digits[2:4], 16) / 255.0)
    b = _srgb_channel_to_linear(int(digits[4:6], 16) / 255.0)

    l_lms = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b
    m_lms = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b
    s_lms = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b

    l_cr = _cbrt(l_lms)
    m_cr = _cbrt(m_lms)
    s_cr = _cbrt(s_lms)

    lightness = 0.2104542553 * l_cr + 0.7936177850 * m_cr - 0.0040720468 * s_cr
    a_axis = 1.9779984951 * l_cr - 2.4285922050 * m_cr + 0.4505937099 * s_cr
    b_axis = 0.0259040371 * l_cr + 0.7827717662 * m_cr - 0.8086757660 * s_cr
    return (lightness, a_axis, b_axis)


def oklab_distance(hex_a: str, hex_b: str) -> float:
    """Return Euclidean perceptual color distance (Delta E_OK) between two #RRGGBB colors."""
    return math.dist(hex_to_oklab(hex_a), hex_to_oklab(hex_b))


def validate_ledger_entry(entry: object) -> dict[str, Any]:
    """Validate one Visual Ledger entry against `studio/schemas/visual_ledger_entry.schema.json`."""
    validate_against_schema(
        entry,
        "visual_ledger_entry.schema.json",
        error_cls=VisualLedgerError,
        label="Visual Ledger entry",
    )
    assert isinstance(entry, dict)
    validated: dict[str, Any] = {
        "episode_id": str(entry["episode_id"]),
        "released_at": str(entry["released_at"]),
        "dominant_hex": str(entry["dominant_hex"]),
        "accent_hex": str(entry["accent_hex"]),
        "palette_family": str(entry["palette_family"]),
        "visual_treatment": str(entry["visual_treatment"]),
        "hook_mechanic": str(entry["hook_mechanic"]),
        "pacing_archetype": str(entry["pacing_archetype"]),
        "structural_motif": str(entry["structural_motif"]),
    }
    if "repetition_note" in entry:
        validated["repetition_note"] = entry["repetition_note"]
    return validated


def _read_ledger_entries(ledger_path: Path) -> tuple[list[dict[str, Any]], str]:
    if not ledger_path.is_file():
        return [], ""
    raw_text = ledger_path.read_text(encoding="utf-8")
    entries: list[dict[str, Any]] = []
    for line_no, line in enumerate(raw_text.splitlines(), start=1):
        stripped = line.strip()
        if not stripped:
            continue
        try:
            parsed = json.loads(stripped)
        except json.JSONDecodeError as exc:
            raise VisualLedgerError(f"Malformed JSON on line {line_no} of {ledger_path}: {exc}") from exc
        entries.append(validate_ledger_entry(parsed))
    return entries, raw_text


def record_episode(ledger_path: Path, entry: dict[str, Any]) -> dict[str, Any]:
    """Validate one released Episode entry, reject duplicate episode_id, and append compact JSONL atomically."""
    validated = validate_ledger_entry(entry)
    path = Path(ledger_path)
    existing_entries, existing_text = _read_ledger_entries(path)

    existing_ids = {item["episode_id"] for item in existing_entries}
    if validated["episode_id"] in existing_ids:
        raise VisualLedgerError(
            f"Duplicate episode_id {validated['episode_id']!r} already exists in Visual Ledger {path}"
        )

    compact_line = json.dumps(validated, separators=(",", ":"), ensure_ascii=False)
    if existing_text and not existing_text.endswith("\n"):
        new_content = f"{existing_text}\n{compact_line}\n"
    else:
        new_content = f"{existing_text}{compact_line}\n"

    path.parent.mkdir(parents=True, exist_ok=True)
    tmp_path: Path | None = None
    try:
        with tempfile.NamedTemporaryFile(
            mode="w",
            encoding="utf-8",
            dir=path.parent,
            prefix=f".{path.name}.",
            suffix=".tmp",
            delete=False,
        ) as tf:
            tmp_path = Path(tf.name)
            tf.write(new_content)
            tf.flush()
            os.fsync(tf.fileno())
        os.replace(tmp_path, path)
        tmp_path = None
    finally:
        if tmp_path is not None and tmp_path.exists():
            tmp_path.unlink(missing_ok=True)

    return validated


_COLOR_SIMILARITY_TAU = 0.25
_CATEGORICAL_WEIGHTS: tuple[tuple[str, float], ...] = (
    ("visual_treatment", 0.25),
    ("hook_mechanic", 0.20),
    ("pacing_archetype", 0.10),
    ("structural_motif", 0.15),
)
_SATURATION_FACETS: tuple[str, ...] = (
    "visual_treatment",
    "hook_mechanic",
    "structural_motif",
)


def _norm_token(value: str) -> str:
    return value.strip().lower()


def _validate_visual_signature(signature: object) -> dict[str, str]:
    if not isinstance(signature, dict):
        raise VisualLedgerError("blueprint.visual_signature must be a JSON object or null")
    validate_against_schema(
        signature,
        "episode_blueprint.schema.json",
        pointer="/properties/visual_signature",
        error_cls=VisualLedgerError,
        label="blueprint.visual_signature",
    )
    return {
        "dominant_hex": str(signature["dominant_hex"]),
        "accent_hex": str(signature["accent_hex"]),
        "palette_family": str(signature["palette_family"]),
        "visual_treatment": str(signature["visual_treatment"]),
        "hook_mechanic": str(signature["hook_mechanic"]),
        "pacing_archetype": str(signature["pacing_archetype"]),
        "structural_motif": str(signature["structural_motif"]),
    }


def _palette_similarity(
    sig_a: dict[str, Any],
    sig_b: dict[str, Any],
    *,
    tracked: set[str] | None = None,
) -> tuple[float, float, float, float]:
    dom_de = oklab_distance(sig_a["dominant_hex"], sig_b["dominant_hex"])
    acc_de = oklab_distance(sig_a["accent_hex"], sig_b["accent_hex"])
    dom_sim = max(0.0, 1.0 - dom_de / _COLOR_SIMILARITY_TAU)
    acc_sim = max(0.0, 1.0 - acc_de / _COLOR_SIMILARITY_TAU)
    track_dom = tracked is None or "dominant_hex" in tracked
    track_acc = tracked is None or "accent_hex" in tracked
    if track_dom and track_acc:
        return 0.65 * dom_sim + 0.35 * acc_sim, dom_de, acc_de, 0.30
    if track_dom:
        return dom_sim, dom_de, acc_de, 0.30
    if track_acc:
        return acc_sim, dom_de, acc_de, 0.30
    return 0.0, dom_de, acc_de, 0.0


def _gower_similarity(
    sig_a: dict[str, Any],
    sig_b: dict[str, Any],
    *,
    tracked: set[str] | None = None,
) -> tuple[float, float, float, dict[str, Any]]:
    color_sim, dom_de, acc_de, color_weight = _palette_similarity(sig_a, sig_b, tracked=tracked)
    weighted_sum = color_weight * color_sim
    total_weight = color_weight
    matching_facets: list[str] = []
    for facet, weight in _CATEGORICAL_WEIGHTS:
        if tracked is not None and facet not in tracked:
            continue
        total_weight += weight
        if _norm_token(sig_a[facet]) == _norm_token(sig_b[facet]):
            weighted_sum += weight
            matching_facets.append(facet)
    score = (weighted_sum / total_weight) if total_weight > 0.0 else 0.0
    return score, dom_de, acc_de, {
        "dominant_delta_e_ok": round(dom_de, 4),
        "accent_delta_e_ok": round(acc_de, 4),
        "color_similarity": round(color_sim, 4),
        "gower_similarity": round(score, 4),
        "matching_facets": matching_facets,
    }


def _is_neutral_brand(brand: BrandGuardrails) -> bool:
    return brand.is_neutral_default or brand.brand_id == "studio-default"


def _resolve_ledger_path(brand: BrandGuardrails, repo_root: Path) -> Path | None:
    if _is_neutral_brand(brand) or not brand.variety.ledger_enabled:
        return None
    if brand.variety.ledger_path is not None:
        return Path(brand.variety.ledger_path)
    return Path(repo_root) / "brands" / brand.brand_id / brand.variety.ledger_file


def _base_report(
    *,
    episode_id: str | None,
    brand_id: str,
    ledger_path: Path | None,
    status: str,
    skip_reason: str | None = None,
    window_evaluated: int = 0,
    comparisons: list[dict[str, Any]] | None = None,
    advisories: list[dict[str, Any]] | None = None,
    rationale: str | None = None,
    tracked_facets: tuple[str, ...] | None = None,
) -> dict[str, Any]:
    report: dict[str, Any] = {
        "status": status,
        "episode_id": episode_id,
        "brand_id": brand_id,
        "ledger_path": str(ledger_path) if ledger_path is not None else None,
        "window_evaluated": window_evaluated,
        "advisories": advisories or [],
        "comparisons": comparisons or [],
        "rationale": rationale,
    }
    if tracked_facets is not None:
        report["tracked_facets"] = list(tracked_facets)
    if skip_reason is not None:
        report["skip_reason"] = skip_reason
    return report


def check_variety(
    blueprint: dict[str, Any],
    brand: BrandGuardrails,
    *,
    repo_root: Path = REPO_ROOT,
) -> dict[str, Any]:
    """Run a soft, non-blocking pre-production variety check against a Brand's Visual Ledger."""
    if not isinstance(blueprint, dict):
        raise VisualLedgerError("Episode Blueprint must be a JSON object")

    episode_id = blueprint.get("episode_id") if isinstance(blueprint.get("episode_id"), str) else None
    ledger_path = _resolve_ledger_path(brand, Path(repo_root))
    if ledger_path is None:
        reason = "unbranded_studio_default" if _is_neutral_brand(brand) else "ledger_disabled"
        return _base_report(
            episode_id=episode_id,
            brand_id=brand.brand_id,
            ledger_path=None,
            status="PASS",
            skip_reason=reason,
        )

    raw_signature = blueprint.get("visual_signature")
    if raw_signature is None:
        return _base_report(
            episode_id=episode_id,
            brand_id=brand.brand_id,
            ledger_path=ledger_path,
            status="PASS",
            skip_reason="missing_visual_signature",
        )
    candidate = _validate_visual_signature(raw_signature)
    variety = brand.variety

    vocab_advisories: list[dict[str, Any]] = []
    for facet, allowed in variety.tracked_facet_vocab.items():
        if facet in candidate and _norm_token(candidate[facet]) not in {t.lower() for t in allowed}:
            vocab_advisories.append({
                "code": "LEDGER_UNKNOWN_FACET_TOKEN",
                "severity": "advisory",
                "facet": facet,
                "value": candidate[facet],
                "allowed_values": list(allowed),
                "overlapping_episodes": [],
                "message": (
                    f"Facet '{facet}' value '{candidate[facet]}' is outside Brand '{brand.brand_id}' "
                    f"canonical vocabulary ({', '.join(allowed)}). Use a canonical token so variety "
                    f"tracking stays accurate."
                ),
            })

    entries, _ = _read_ledger_entries(ledger_path)
    if not entries:
        reason = "ledger_missing" if not ledger_path.is_file() else "ledger_empty"
        return _base_report(
            episode_id=episode_id,
            brand_id=brand.brand_id,
            ledger_path=ledger_path,
            status="ADVISORY" if vocab_advisories else "PASS",
            skip_reason=reason if not vocab_advisories else None,
            advisories=vocab_advisories,
            tracked_facets=variety.tracked_facets,
        )

    tracked = set(variety.tracked_facets) if variety.tracked_facets is not None else None
    window = list(reversed(entries[-variety.window_episodes :]))
    comparisons: list[dict[str, Any]] = []
    raw_metrics: list[tuple[dict[str, Any], float, float, float]] = []
    for rank, entry in enumerate(window, start=1):
        recency_weight = variety.recency_decay ** (rank - 1)
        gower_sim, raw_dom_de, raw_acc_de, metrics = _gower_similarity(candidate, entry, tracked=tracked)
        weighted_sim = recency_weight * gower_sim
        raw_metrics.append((entry, raw_dom_de, raw_acc_de, weighted_sim))
        comparisons.append({
            "episode_id": entry["episode_id"],
            "released_at": entry["released_at"],
            "recency_rank": rank,
            "recency_weight": round(recency_weight, 4),
            **metrics,
            "weighted_similarity": round(weighted_sim, 4),
        })

    advisories: list[dict[str, Any]] = list(vocab_advisories)
    latest_entry, latest_dom_de, latest_acc_de, _ = raw_metrics[0]

    # Trigger 1: Back-to-back palette echo (dominant_hex when tracked, else accent_hex for Show Package Brands)
    palette_check: tuple[str, float, str] | None = None
    if tracked is None or "dominant_hex" in tracked:
        palette_check = (
            "dominant_delta_e_ok",
            latest_dom_de,
            (
                f"Dominant color {candidate['dominant_hex']} ({candidate['palette_family']}) echoes the "
                f"previous episode '{latest_entry['episode_id']}' ({latest_entry['dominant_hex']}, "
                f"{latest_entry['palette_family']}; Delta E_OK = {latest_dom_de:.3f} < "
                f"{variety.min_oklab_delta_e:.2f}). Consider shifting canvas lightness or hue family "
                f"for fresh visual contrast."
            ),
        )
    elif "accent_hex" in tracked:
        palette_check = (
            "accent_delta_e_ok",
            latest_acc_de,
            (
                f"Accent color {candidate['accent_hex']} echoes the previous episode "
                f"'{latest_entry['episode_id']}' ({latest_entry['accent_hex']}; Delta E_OK = "
                f"{latest_acc_de:.3f} < {variety.min_oklab_delta_e:.2f}). Consider rotating the "
                f"Episode accent palette."
            ),
        )
    if palette_check is not None and palette_check[1] < variety.min_oklab_delta_e:
        metric_key, delta_e, message = palette_check
        advisories.append({
            "code": "LEDGER_BACK_TO_BACK_PALETTE",
            "severity": "advisory",
            "overlapping_episodes": [latest_entry["episode_id"]],
            metric_key: round(delta_e, 4),
            "threshold": variety.min_oklab_delta_e,
            "message": message,
        })

    # Trigger 2: Back-to-back visual treatment and hook mechanic repeat
    if (tracked is None or ("visual_treatment" in tracked and "hook_mechanic" in tracked)) and (
        _norm_token(candidate["visual_treatment"]) == _norm_token(latest_entry["visual_treatment"])
        and _norm_token(candidate["hook_mechanic"]) == _norm_token(latest_entry["hook_mechanic"])
    ):
        advisories.append({
            "code": "LEDGER_BACK_TO_BACK_TREATMENT_HOOK",
            "severity": "advisory",
            "overlapping_episodes": [latest_entry["episode_id"]],
            "visual_treatment": candidate["visual_treatment"],
            "hook_mechanic": candidate["hook_mechanic"],
            "message": (
                f"Candidate repeats both visual_treatment '{candidate['visual_treatment']}' and "
                f"hook_mechanic '{candidate['hook_mechanic']}' from the immediately preceding episode "
                f"'{latest_entry['episode_id']}'. Consider changing either the rendering medium or "
                f"opening 0-3 s hook."
            ),
        })

    # Trigger 3: High weighted rolling-window similarity
    high_sim_matches = [
        (entry, w_sim)
        for entry, _, _, w_sim in raw_metrics
        if w_sim >= variety.max_window_similarity
    ]
    if high_sim_matches:
        high_sim_matches.sort(key=lambda item: item[1], reverse=True)
        top_entry, top_sim = high_sim_matches[0]
        overlap_ids = [entry["episode_id"] for entry, _ in high_sim_matches]
        overlap_label = ", ".join(f"'{ep}'" for ep in overlap_ids)
        advisories.append({
            "code": "LEDGER_HIGH_RECENT_SIMILARITY",
            "severity": "advisory",
            "overlapping_episodes": overlap_ids,
            "max_weighted_similarity": round(top_sim, 4),
            "threshold": variety.max_window_similarity,
            "message": (
                f"High recency-weighted visual similarity ({top_sim:.2f} >= "
                f"{variety.max_window_similarity:.2f}) against recent episode(s) {overlap_label} "
                f"(closest: '{top_entry['episode_id']}'). Consider differentiating palette, treatment, "
                f"or structural motif."
            ),
        })

    # Trigger 4: Facet saturation over rolling window
    saturation_facets = (
        _SATURATION_FACETS
        if tracked is None
        else tuple(f for f, _ in _CATEGORICAL_WEIGHTS if f in tracked)
    )
    for facet in saturation_facets:
        target_val = _norm_token(candidate[facet])
        matching_ids = [
            entry["episode_id"]
            for entry in window
            if _norm_token(entry[facet]) == target_val
        ]
        if len(matching_ids) >= variety.max_facet_repeats:
            total_with_candidate = len(matching_ids) + 1
            ids_label = ", ".join(f"'{ep}'" for ep in matching_ids)
            advisories.append({
                "code": "LEDGER_FACET_SATURATION",
                "severity": "advisory",
                "facet": facet,
                "value": candidate[facet],
                "overlapping_episodes": matching_ids,
                "recent_count": len(matching_ids),
                "max_facet_repeats": variety.max_facet_repeats,
                "message": (
                    f"Facet '{facet}' value '{candidate[facet]}' would appear {total_with_candidate} "
                    f"times across the last {len(window) + 1} episodes (limit: "
                    f"{variety.max_facet_repeats}; already used in {ids_label}). Consider rotating to "
                    f"a distinct {facet.replace('_', ' ')}."
                ),
            })

    raw_rationale = blueprint.get("visual_variety_rationale")
    if raw_rationale is not None and not isinstance(raw_rationale, str):
        raise VisualLedgerError("blueprint.visual_variety_rationale must be a string or null")
    rationale = raw_rationale.strip() if isinstance(raw_rationale, str) and raw_rationale.strip() else None

    if not advisories:
        status = "PASS"
    elif rationale is not None:
        status = "ACKNOWLEDGED"
    else:
        status = "ADVISORY"

    return _base_report(
        episode_id=episode_id,
        brand_id=brand.brand_id,
        ledger_path=ledger_path,
        status=status,
        window_evaluated=len(window),
        comparisons=comparisons,
        advisories=advisories,
        rationale=rationale,
        tracked_facets=variety.tracked_facets,
    )


def _load_json_file(path: Path, label: str) -> Any:
    if not path.is_file():
        raise VisualLedgerError(f"{label} file not found: {path}")
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        raise VisualLedgerError(f"Malformed JSON in {label} {path}: {exc}") from exc


def _build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="visual_ledger.py",
        description="Per-Brand Visual Ledger soft pre-production variety checker and append-only recorder.",
    )
    subparsers = parser.add_subparsers(dest="command", required=True)

    check_parser = subparsers.add_parser(
        "check",
        help="Check a candidate Episode Blueprint against a Brand's Visual Ledger (always exits 0 on valid inputs).",
    )
    check_parser.add_argument("--blueprint", required=True, type=Path, help="Path to episode_blueprint.json")
    check_parser.add_argument("--brand", default=None, help="Brand ID (defaults to blueprint.brand or studio-default)")
    check_parser.add_argument("--repo-root", default=REPO_ROOT, type=Path, help="Repository root containing brands/")
    check_parser.add_argument("--out", default=None, type=Path, help="Optional output path for JSON report")

    record_parser = subparsers.add_parser(
        "record",
        help="Validate and append a released Episode entry to a Visual Ledger.",
    )
    target_group = record_parser.add_mutually_exclusive_group(required=True)
    target_group.add_argument("--brand", default=None, help="Registered Brand ID whose Visual Ledger receives the entry")
    target_group.add_argument("--ledger", default=None, type=Path, help="Explicit path to visual_ledger.jsonl")
    record_parser.add_argument("--entry-json", required=True, type=Path, help="Path to JSON file with one ledger entry")
    record_parser.add_argument("--repo-root", default=REPO_ROOT, type=Path, help="Repository root containing brands/")

    return parser


def main(argv: list[str] | None = None) -> int:
    parser = _build_parser()
    args = parser.parse_args(argv)

    try:
        if args.command == "check":
            blueprint = _load_json_file(args.blueprint, "blueprint")
            if not isinstance(blueprint, dict):
                raise VisualLedgerError("Episode Blueprint root must be a JSON object")
            brand = resolve_brand(args.brand, document=blueprint, repo_root=args.repo_root)
            report = check_variety(blueprint, brand, repo_root=args.repo_root)
            rendered = json.dumps(report, indent=2, ensure_ascii=False)
            if args.out is not None:
                args.out.parent.mkdir(parents=True, exist_ok=True)
                args.out.write_text(f"{rendered}\n", encoding="utf-8")
            print(rendered)
            return 0

        if args.command == "record":
            entry = _load_json_file(args.entry_json, "ledger entry")
            if args.ledger is not None:
                ledger_path = args.ledger
            else:
                brand = load_brand(args.brand, repo_root=args.repo_root)
                ledger_path = _resolve_ledger_path(brand, args.repo_root)
                if ledger_path is None:
                    raise VisualLedgerError(
                        f"Brand {brand.brand_id!r} does not have a Visual Ledger enabled; "
                        f"specify a Brand with variety.ledger_enabled=true or pass --ledger."
                    )
            recorded = record_episode(ledger_path, entry)
            print(json.dumps(recorded, indent=2, ensure_ascii=False))
            return 0

        raise VisualLedgerError(f"Unsupported command: {args.command}")
    except (VisualLedgerError, BrandValidationError, OSError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
