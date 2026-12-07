#!/usr/bin/env python3
"""Deep Brand guardrails loader and declarative manifest validator.

Decouples `studio/pipeline/` from any single registered Brand while enforcing the
governed Brand contract (`studio/schemas/brand.schema.json`).
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.schema_validator import is_int, is_number, validate_against_schema

BRAND_SCHEMA_VERSION = 1
NEUTRAL_BRAND_IDS = frozenset({"studio-default", "studio", "neutral", "none"})

_SLUG_RE = re.compile(r"^[a-z0-9][a-z0-9_-]*$")

STUDIO_BASE_RULE_TO_FAULT: dict[str, str] = {
    # F_retrieval — missing/wrong asset, rights clearance, or visual/audio coverage
    "missing_audio_stream": "F_retrieval",
    "missing_asset": "F_retrieval",
    "vlm_semantic_mismatch": "F_retrieval",
    "FONT_LICENSE_UNVERIFIED": "F_retrieval",
    "MUSIC_CLEARANCE_MISSING": "F_retrieval",
    "ARCHIVAL_LICENSE_MISSING": "F_retrieval",
    "MAP_ATTRIBUTION_MISSING": "F_retrieval",
    "MAP_BORDERS_UNVERIFIED": "F_retrieval",
    "FACT_CHECK_UNVERIFIED": "F_retrieval",
    "PII_TRADEMARK_UNCLEARED": "F_retrieval",
    # F_script — narrative structure, subtitle reading speed, spoken pacing, prosody
    "mckee_value_shift": "F_script",
    "narrative_nonevent": "F_script",
    "narration_wpm_range": "F_script",
    "tts_breath_plateau": "F_script",
    "uniform_word_timing_interpolation": "F_script",
    "no_trailing_period": "F_script",
    "phrase_word_count": "F_script",
    "words_non_empty": "F_script",
    "subtitle_reading_speed_cps": "F_script",
    "subtitle_max_lines": "F_script",
    "subtitle_max_chars_per_line": "F_script",
    "subtitle_duration_bounds": "F_script",
    # F_layout — collisions, safe zones, contrast, visual defects
    "no_bbox_collision": "F_layout",
    "max_focal_labels_per_beat": "F_layout",
    "no_label_skating": "F_layout",
    "kinetic_entrance_exit": "F_layout",
    "local_text_contrast": "F_layout",
    "vlm_aesthetic_defect": "F_layout",
    "BLACK_FRAME_DEFECT": "F_layout",
    "OUT_OF_GAMUT_CLIPPING": "F_layout",
    "COLOR_METADATA_NON_BT709": "F_layout",
    "PERCEPTUAL_SSIM_REGRESSION": "F_layout",
    "BRAND_FORMAT_RESOLUTION_MISMATCH": "F_layout",
    "luma_mean_avg": "F_layout",
    "sat_mean_avg": "F_layout",
    "vignette_falloff_pct": "F_layout",
    # F_timing — camera jerk, PSE flash hazard, freeze frames, AV sync, loudness, CFR/GOP
    "PSE_LUMINANCE_FLASH_VIOLATION": "F_timing",
    "PSE_SATURATED_RED_FLASH_VIOLATION": "F_timing",
    "FROZEN_FRAME_DEFECT": "F_timing",
    "NON_CFR_TIMESTAMPS": "F_timing",
    "BRAND_FORMAT_FPS_MISMATCH": "F_timing",
    "AUDIO_SAMPLE_RATE_MISMATCH": "F_timing",
    "AUDIO_LOUDNESS_OUT_OF_RANGE": "F_timing",
    "AUDIO_TRUE_PEAK_EXCEEDED": "F_timing",
    "AUDIO_STEM_SUM_MISMATCH": "F_timing",
    "subtitle_min_frame_gap": "F_timing",
    "subtitle_shot_change_crossing": "F_timing",
    "camera_smooth_jerk_hold": "F_timing",
    "camera_always_moving": "F_timing",
    "cam_jerk_hold_median": "F_timing",
    "camera_calm_during_read": "F_timing",
    "av_sync_best_lag_frames": "F_timing",
    "pattern_interrupt_cadence": "F_timing",
    "pattern_interrupt_median_s": "F_timing",
    "integrated_lufs": "F_timing",
    "true_peak_dbfs": "F_timing",
    "stereo_phase_correlation_median": "F_timing",
    "stereo_balance_db_median": "F_timing",
    "ducking_lowmid_delta_db": "F_timing",
    "stem_music_ducking_db": "F_timing",
}


class BrandValidationError(ValueError):
    """Raised when a Brand manifest or loudness profile violates the Studio contract."""


@dataclass(frozen=True)
class BrandFormat:
    aspect_ratio: str
    width: int
    height: int
    fps: int


@dataclass(frozen=True)
class LoudnessSpec:
    name: str
    target_lufs: float
    min_lufs: float
    max_lufs: float
    max_true_peak_db: float


NAMED_LOUDNESS_PROFILES: dict[str, LoudnessSpec] = {
    "netflix": LoudnessSpec("netflix", -27.0, -29.0, -25.0, -2.0),
    "atsc_a85": LoudnessSpec("atsc_a85", -24.0, -26.0, -22.0, -2.0),
    "broadcast_atsc_a85": LoudnessSpec("broadcast_atsc_a85", -24.0, -26.0, -22.0, -2.0),
    "ebu_r128": LoudnessSpec("ebu_r128", -23.0, -23.5, -22.5, -1.0),
    "broadcast_ebu_r128": LoudnessSpec("broadcast_ebu_r128", -23.0, -23.5, -22.5, -1.0),
    "social_youtube": LoudnessSpec("social_youtube", -14.0, -16.0, -12.0, -1.0),
    "social_tiktok_reels": LoudnessSpec("social_tiktok_reels", -14.0, -16.0, -12.0, -1.0),
}


@dataclass(frozen=True)
class EditorialGuardrails:
    audience: str = ""
    voice: str = ""
    anti_slop_rules: tuple[str, ...] = ()


@dataclass(frozen=True)
class ShowPackageConfig:
    kit_crate: str | None = None
    watermark_hint: str | None = None
    bumper_hint: str | None = None
    default_typography_hint: str | None = None


@dataclass(frozen=True)
class VarietyConfig:
    ledger_enabled: bool = False
    ledger_file: str = "visual_ledger.jsonl"
    ledger_path: Path | None = None
    window_episodes: int = 5
    recency_decay: float = 0.75
    min_oklab_delta_e: float = 0.12
    max_window_similarity: float = 0.70
    max_facet_repeats: int = 2
    tracked_facets: tuple[str, ...] | None = None


@dataclass(frozen=True)
class BrandGuardrails:
    brand_id: str
    display_name: str
    status: str = "active"
    tagline: str = ""
    is_neutral_default: bool = False
    format: BrandFormat | None = None
    loudness_profile: str = "social_youtube"
    custom_loudness: LoudnessSpec | None = None
    wpm_range: tuple[float, float] = (130.0, 215.0)
    subtitle_mode: str | None = None
    visual_lead_f: int = -3
    audio_prelap_f: float = -3.5
    editorial: EditorialGuardrails = field(default_factory=EditorialGuardrails)
    show_package: ShowPackageConfig = field(default_factory=ShowPackageConfig)
    variety: VarietyConfig = field(default_factory=VarietyConfig)
    rule_to_fault: dict[str, str] = field(default_factory=lambda: dict(STUDIO_BASE_RULE_TO_FAULT))


def _verify_kit_crate_on_disk(brand_dir: Path, kit_crate: str) -> None:
    kit_manifest = brand_dir / "kit" / "Cargo.toml"
    if not kit_manifest.is_file():
        raise BrandValidationError(
            f"show_package.kit_crate {kit_crate!r} declared, but {kit_manifest} was not found"
        )
    try:
        cargo = tomllib.loads(kit_manifest.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as exc:
        raise BrandValidationError(f"Failed to parse {kit_manifest}: {exc}") from exc
    package = cargo.get("package")
    pkg_name = package.get("name") if isinstance(package, dict) else None
    if pkg_name != kit_crate:
        raise BrandValidationError(
            f"show_package.kit_crate {kit_crate!r} does not match [package].name {pkg_name!r} in {kit_manifest}"
        )


def _hydrate_brand_manifest(
    manifest: object,
    *,
    brand_dir: Path,
    expected_brand_id: str | None = None,
    verify_disk: bool = False,
) -> tuple[dict[str, Any], BrandGuardrails]:
    validate_against_schema(
        manifest,
        "brand.schema.json",
        error_cls=BrandValidationError,
        label="brand manifest",
    )
    assert isinstance(manifest, dict)
    obj: dict[str, Any] = manifest

    brand_id = str(obj["brand_id"])
    if expected_brand_id is not None and brand_id != expected_brand_id:
        raise BrandValidationError(
            f"brand_id {brand_id!r} does not match directory brand slug {expected_brand_id!r}"
        )

    raw_fmt = obj["format"]
    fmt = BrandFormat(
        aspect_ratio=str(raw_fmt["aspect_ratio"]),
        width=int(raw_fmt["width"]),
        height=int(raw_fmt["height"]),
        fps=int(raw_fmt["fps"]),
    )

    raw_audio = obj["audio"]
    raw_custom = raw_audio.get("custom_loudness")
    custom_spec: LoudnessSpec | None = None
    if raw_custom is not None:
        target_lufs = float(raw_custom["target_lufs"])
        min_lufs = float(raw_custom["min_lufs"])
        max_lufs = float(raw_custom["max_lufs"])
        if not (min_lufs <= target_lufs <= max_lufs):
            raise BrandValidationError(
                f"audio.custom_loudness must satisfy min_lufs ({min_lufs}) <= target_lufs ({target_lufs}) <= max_lufs ({max_lufs})"
            )
        custom_spec = LoudnessSpec(
            name=str(raw_custom.get("name", "custom")),
            target_lufs=target_lufs,
            min_lufs=min_lufs,
            max_lufs=max_lufs,
            max_true_peak_db=float(raw_custom["max_true_peak_db"]),
        )
        loudness_profile = "custom"
    else:
        loudness_profile = str(raw_audio["loudness_profile"])

    visual_lead_f = int(raw_audio.get("visual_lead_f", -3))
    audio_prelap_f = float(raw_audio.get("audio_prelap_f", -3.5))

    raw_pacing = obj["pacing"]
    wpm_min, wpm_max = float(raw_pacing["wpm_range"][0]), float(raw_pacing["wpm_range"][1])
    if not (wpm_min < wpm_max):
        raise BrandValidationError(
            f"pacing.wpm_range must satisfy min ({wpm_min}) < max ({wpm_max})"
        )
    subtitle_mode: str | None = raw_pacing.get("subtitle_mode")

    raw_editorial = obj["editorial"]
    editorial = EditorialGuardrails(
        audience=str(raw_editorial.get("audience", "")),
        voice=str(raw_editorial["voice"]),
        anti_slop_rules=tuple(str(item) for item in raw_editorial["anti_slop_rules"]),
    )

    raw_pkg = obj.get("show_package") or {}
    kit_crate: str | None = raw_pkg.get("kit_crate")
    if verify_disk and kit_crate is not None:
        _verify_kit_crate_on_disk(brand_dir, kit_crate)
    show_package = ShowPackageConfig(
        kit_crate=kit_crate,
        watermark_hint=raw_pkg.get("watermark_hint"),
        bumper_hint=raw_pkg.get("bumper_hint"),
        default_typography_hint=raw_pkg.get("default_typography_hint"),
    )

    raw_var = obj.get("variety")
    if raw_var is None:
        variety = VarietyConfig(ledger_enabled=False, ledger_path=None)
    else:
        ledger_enabled = bool(raw_var.get("ledger_enabled", True))
        ledger_file = str(raw_var.get("ledger_file", "visual_ledger.jsonl"))
        raw_facets = raw_var.get("tracked_facets")
        variety = VarietyConfig(
            ledger_enabled=ledger_enabled,
            ledger_file=ledger_file,
            ledger_path=(brand_dir / ledger_file) if ledger_enabled else None,
            window_episodes=int(raw_var.get("window_episodes", 5)),
            recency_decay=float(raw_var.get("recency_decay", 0.75)),
            min_oklab_delta_e=float(raw_var.get("min_oklab_delta_e", 0.12)),
            max_window_similarity=float(raw_var.get("max_window_similarity", 0.70)),
            max_facet_repeats=int(raw_var.get("max_facet_repeats", 2)),
            tracked_facets=tuple(str(f) for f in raw_facets) if raw_facets is not None else None,
        )

    guardrails = BrandGuardrails(
        brand_id=brand_id,
        display_name=str(obj["display_name"]),
        status=str(obj.get("status", "active")),
        tagline=str(obj.get("tagline", "")),
        is_neutral_default=False,
        format=fmt,
        loudness_profile=loudness_profile,
        custom_loudness=custom_spec,
        wpm_range=(wpm_min, wpm_max),
        subtitle_mode=subtitle_mode,
        visual_lead_f=visual_lead_f,
        audio_prelap_f=audio_prelap_f,
        editorial=editorial,
        show_package=show_package,
        variety=variety,
        rule_to_fault=dict(STUDIO_BASE_RULE_TO_FAULT),
    )
    return obj, guardrails


def validate_brand_manifest(manifest: object, *, expected_brand_id: str | None = None) -> dict[str, Any]:
    """Validate a parsed Brand manifest object against `studio/schemas/brand.schema.json`."""
    obj, _ = _hydrate_brand_manifest(
        manifest,
        brand_dir=Path("."),
        expected_brand_id=expected_brand_id,
        verify_disk=False,
    )
    return obj


def load_brand(brand_id: str | None = "studio-default", repo_root: Path = REPO_ROOT) -> BrandGuardrails:
    """Resolve declarative guardrails for a registered Brand or the neutral Studio default."""
    norm = (brand_id or "studio-default").strip().lower()
    if not norm or norm in NEUTRAL_BRAND_IDS:
        return BrandGuardrails(
            brand_id="studio-default",
            display_name="Studio Default",
            tagline="Brand-neutral Studio defaults.",
            is_neutral_default=True,
        )

    if not _SLUG_RE.match(norm):
        raise BrandValidationError(f"Invalid brand_id {brand_id!r}; expected lowercase slug ^[a-z0-9][a-z0-9_-]*$")

    brand_dir = Path(repo_root) / "brands" / norm
    manifest_path = brand_dir / "brand.json"
    if not manifest_path.is_file():
        raise BrandValidationError(f"Brand manifest not found for '{norm}': {manifest_path}")

    try:
        raw = json.loads(manifest_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        raise BrandValidationError(f"Malformed JSON in {manifest_path}: {exc}") from exc

    _, guardrails = _hydrate_brand_manifest(raw, brand_dir=brand_dir, expected_brand_id=norm, verify_disk=True)
    return guardrails


def resolve_brand(
    brand: BrandGuardrails | str | None = None,
    *,
    document: dict[str, Any] | None = None,
    repo_root: Path = REPO_ROOT,
) -> BrandGuardrails:
    """Resolve Brand guardrails using one canonical precedence: explicit override > document['brand'] > studio-default."""
    if isinstance(brand, BrandGuardrails):
        return brand
    chosen: str | None = None
    if isinstance(brand, str) and brand.strip():
        chosen = brand
    elif isinstance(document, dict):
        doc_brand = document.get("brand")
        if isinstance(doc_brand, str) and doc_brand.strip():
            chosen = doc_brand
    return load_brand(chosen, repo_root=repo_root)


def validate_blueprint_format(
    blueprint: dict[str, Any],
    guardrails: BrandGuardrails,
) -> list[dict[str, Any]]:
    """Validate Episode Blueprint canvas resolution and FPS against Brand format guardrails pre-render."""
    if guardrails.is_neutral_default or guardrails.format is None or not isinstance(blueprint, dict):
        return []
    fmt = guardrails.format
    failures: list[dict[str, Any]] = []
    width = blueprint.get("width")
    height = blueprint.get("height")
    if width is not None and height is not None and (
        not is_int(width) or not is_int(height) or width != fmt.width or height != fmt.height
    ):
        failures.append({
            "rule": "BRAND_FORMAT_RESOLUTION_MISMATCH",
            "detail": (
                f"Blueprint resolution {width}x{height} does not match Brand "
                f"'{guardrails.brand_id}' format {fmt.width}x{fmt.height} ({fmt.aspect_ratio})."
            ),
        })
    fps = blueprint.get("fps")
    if fps is not None and (not is_number(fps) or abs(float(fps) - float(fmt.fps)) > 0.05):
        failures.append({
            "rule": "BRAND_FORMAT_FPS_MISMATCH",
            "detail": (
                f"Blueprint FPS {fps} does not match Brand '{guardrails.brand_id}' "
                f"format {fmt.fps} FPS."
            ),
        })
    return failures


def resolve_loudness_spec(
    guardrails: BrandGuardrails | None = None,
    override_profile: str | None = None,
) -> LoudnessSpec:
    """Resolve the active loudness corridor from an explicit override, custom Brand spec, or named preset."""
    if override_profile is not None and override_profile.strip():
        key = override_profile.strip().lower()
        if key not in NAMED_LOUDNESS_PROFILES:
            raise BrandValidationError(
                f"Unknown loudness profile {override_profile!r}; expected one of {sorted(NAMED_LOUDNESS_PROFILES)}"
            )
        return NAMED_LOUDNESS_PROFILES[key]

    if guardrails is None:
        return NAMED_LOUDNESS_PROFILES["social_youtube"]

    if guardrails.custom_loudness is not None:
        return guardrails.custom_loudness

    key = guardrails.loudness_profile.strip().lower()
    if key not in NAMED_LOUDNESS_PROFILES:
        raise BrandValidationError(
            f"Brand {guardrails.brand_id!r} references unknown loudness profile {guardrails.loudness_profile!r}"
        )
    return NAMED_LOUDNESS_PROFILES[key]


def _count_ledger_entries(ledger_path: Path | None) -> int:
    if ledger_path is None or not ledger_path.is_file():
        return 0
    return sum(1 for line in ledger_path.read_text(encoding="utf-8").splitlines() if line.strip())


def list_brands(repo_root: Path = REPO_ROOT) -> list[dict[str, Any]]:
    """Discover and validate every registered Brand under `brands/<brand-id>/brand.json`."""
    brands_dir = Path(repo_root) / "brands"
    if not brands_dir.is_dir():
        return []

    rows: list[dict[str, Any]] = []
    for entry in sorted(brands_dir.iterdir(), key=lambda p: p.name):
        if not entry.is_dir() or not (entry / "brand.json").is_file():
            continue
        guardrails = load_brand(entry.name, repo_root=repo_root)
        loudness = resolve_loudness_spec(guardrails)
        fmt = guardrails.format
        rows.append({
            "brand_id": guardrails.brand_id,
            "display_name": guardrails.display_name,
            "status": guardrails.status,
            "format": f"{fmt.width}x{fmt.height} ({fmt.aspect_ratio}) @ {fmt.fps}fps" if fmt else "unconstrained",
            "loudness": f"{loudness.name} ({loudness.target_lufs:.1f} LUFS)",
            "wpm_range": list(guardrails.wpm_range),
            "ledger_episodes": _count_ledger_entries(guardrails.variety.ledger_path),
            "has_kit": guardrails.show_package.kit_crate is not None,
        })
    return rows


def scaffold_brand(
    brand_id: str,
    *,
    display_name: str | None = None,
    aspect_ratio: str = "9:16",
    width: int = 1080,
    height: int = 1920,
    fps: int = 30,
    loudness_profile: str = "social_youtube",
    repo_root: Path = REPO_ROOT,
) -> Path:
    """Create a schema-valid governed Brand directory (`brand.json`, `DIRECTING.md`, `visual_ledger.jsonl`, `README.md`)."""
    norm = brand_id.strip().lower()
    if not norm or norm in NEUTRAL_BRAND_IDS or not _SLUG_RE.match(norm):
        raise BrandValidationError(
            f"Invalid brand_id {brand_id!r}; expected lowercase slug ^[a-z0-9][a-z0-9_-]*$ (not a neutral alias)"
        )

    brand_dir = Path(repo_root) / "brands" / norm
    if brand_dir.exists():
        raise BrandValidationError(f"Brand directory already exists: {brand_dir}")

    title = (display_name or norm.replace("-", " ").replace("_", " ").title()).strip()
    manifest: dict[str, Any] = {
        "$schema": "../../studio/schemas/brand.schema.json",
        "schema_version": BRAND_SCHEMA_VERSION,
        "brand_id": norm,
        "display_name": title,
        "status": "uncalibrated",
        "tagline": f"{aspect_ratio} Episode-first storytelling channel.",
        "format": {
            "aspect_ratio": aspect_ratio,
            "width": width,
            "height": height,
            "fps": fps,
        },
        "audio": {
            "loudness_profile": loudness_profile,
            "custom_loudness": None,
            "visual_lead_f": -3,
            "audio_prelap_f": -3.5,
        },
        "pacing": {
            "wpm_range": [135.0, 205.0],
            "subtitle_mode": "kinetic_short",
        },
        "editorial": {
            "audience": "Define target audience before activating this Brand.",
            "voice": "Define editorial voice and narrative stance before activating this Brand.",
            "anti_slop_rules": [
                "No unmotivated zoom pulses or generic filler transitions.",
                "Every on-screen label requires a clear visual anchor and readable contrast scrim.",
            ],
        },
        "show_package": {
            "kit_crate": None,
            "watermark_hint": None,
            "bumper_hint": None,
            "default_typography_hint": None,
        },
        "variety": {
            "ledger_enabled": True,
            "ledger_file": "visual_ledger.jsonl",
            "window_episodes": 5,
            "recency_decay": 0.75,
            "min_oklab_delta_e": 0.12,
            "max_window_similarity": 0.70,
            "max_facet_repeats": 2,
        },
    }
    validate_brand_manifest(manifest, expected_brand_id=norm)

    brand_dir.mkdir(parents=True, exist_ok=False)
    (brand_dir / "brand.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    (brand_dir / "visual_ledger.jsonl").write_text("", encoding="utf-8")
    directing_md = (
        f"# {title} — Directing Guide\n\n"
        f"Creative and editorial playbook for **{title}** (`{width}x{height} @ {fps} FPS`). "
        f"Machine-enforced contracts live in [brand.json](brand.json).\n\n"
        f"## Editorial Voice & Audience\n\n"
        f"- **Audience:** Define target audience before activating this Brand.\n"
        f"- **Voice:** Define narrative stance and tone before activating this Brand.\n\n"
        f"## Visual Worlds & Retention Rhythm\n\n"
        f"- Document recurring visual stages, hook cadence, camera motion principles, and closing thesis conventions here.\n"
        f"- Keep single-Episode color scripts and one-off props in each Episode's `docs/episode_blueprint.json` and `src/`.\n\n"
        f"## Anti-Slop Boundaries\n\n"
        f"- No unmotivated zoom pulses or generic filler transitions.\n"
        f"- Every on-screen label requires a clear visual anchor and readable contrast.\n"
    )
    (brand_dir / "DIRECTING.md").write_text(directing_md, encoding="utf-8")
    readme = (
        f"# {title} (`brands/{norm}/`)\n\n"
        f"Governed **Brand** **Show Package** (`{width}x{height} @ {fps} FPS`, `status: \"uncalibrated\"`) "
        f"aligned with [ADR-0002](../../docs/adr/0002-governed-brand-show-package.md).\n\n"
        f"## Files\n\n"
        f"- `brand.json` — machine-enforced delivery, pacing, kit, and **Visual Ledger** contract.\n"
        f"- `DIRECTING.md` — human and agent **Directing Guide** (voice, visual worlds, rhythm, anti-slop rules).\n"
        f"- `visual_ledger.jsonl` — append-only **Visual Ledger** of released **Episodes** (soft pre-production variety check).\n"
        f"- `kit/` *(optional)* — modular Rust **Show Package** crate (`theme`, `typography`, `callouts`, `data`, `stages`), tested by `just studio-test`.\n"
    )
    (brand_dir / "README.md").write_text(readme, encoding="utf-8")
    return brand_dir


def _format_brands_table(rows: list[dict[str, Any]]) -> str:
    if not rows:
        return "No registered Brands found under brands/."
    headers = ("BRAND", "STATUS", "FORMAT", "LOUDNESS", "WPM", "LEDGER")
    table_rows = [
        (
            r["brand_id"],
            r["status"],
            r["format"],
            r["loudness"],
            f"{r['wpm_range'][0]:.0f}-{r['wpm_range'][1]:.0f}",
            str(r["ledger_episodes"]),
        )
        for r in rows
    ]
    widths = [max(len(h), *(len(row[i]) for row in table_rows)) for i, h in enumerate(headers)]
    sep = "  ".join("-" * w for w in widths)
    lines = ["  ".join(h.ljust(widths[i]) for i, h in enumerate(headers)), sep]
    for row in table_rows:
        lines.append("  ".join(row[i].ljust(widths[i]) for i in range(len(headers))))
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="brand.py",
        description="Discover and scaffold governed declarative Brands under brands/<brand-id>/.",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    list_p = sub.add_parser("list", help="List and validate all registered Brands under brands/")
    list_p.add_argument("--json", action="store_true", dest="as_json", help="Emit JSON array instead of a table")
    list_p.add_argument("--repo-root", type=Path, default=REPO_ROOT)

    init_p = sub.add_parser("init", help="Scaffold a new schema-valid governed Brand under brands/<brand-id>/")
    init_p.add_argument("brand_id", help="Lowercase Brand slug (e.g., history-brief)")
    init_p.add_argument("--display-name", default=None)
    init_p.add_argument("--aspect", default="9:16")
    init_p.add_argument("--width", type=int, default=1080)
    init_p.add_argument("--height", type=int, default=1920)
    init_p.add_argument("--fps", type=int, default=30)
    init_p.add_argument("--loudness-profile", default="social_youtube")
    init_p.add_argument("--repo-root", type=Path, default=REPO_ROOT)

    args = parser.parse_args(argv)
    try:
        if args.command == "list":
            rows = list_brands(repo_root=args.repo_root)
            if args.as_json:
                print(json.dumps(rows, indent=2, ensure_ascii=False))
            else:
                print(_format_brands_table(rows))
            return 0
        if args.command == "init":
            created = scaffold_brand(
                args.brand_id,
                display_name=args.display_name,
                aspect_ratio=args.aspect,
                width=args.width,
                height=args.height,
                fps=args.fps,
                loudness_profile=args.loudness_profile,
                repo_root=args.repo_root,
            )
            print(f"Created Brand scaffold at {created}")
            return 0
        raise BrandValidationError(f"Unsupported command: {args.command}")
    except (BrandValidationError, OSError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
