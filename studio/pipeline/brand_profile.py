#!/usr/bin/env python3
"""Brand profile adapter decoupling studio/pipeline/ from any single registered brand.

Resolves either `studio-default` (brand-neutral studio workflow with zero `brands/` dependency)
or any registered brand folder under `brands/<brand_id>/`.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]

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
    # F_timing — camera jerk, PSE flash hazard, freeze frames, AV sync, loudness, CFR/GOP
    "PSE_LUMINANCE_FLASH_VIOLATION": "F_timing",
    "PSE_SATURATED_RED_FLASH_VIOLATION": "F_timing",
    "FROZEN_FRAME_DEFECT": "F_timing",
    "NON_CFR_TIMESTAMPS": "F_timing",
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
    "ducking_lowmid_delta_db": "F_timing",
}

GEOVERUM_EXTRA_RULE_TO_FAULT: dict[str, str] = {
    "top_band_no_dark_void": "F_retrieval",
    "visual_mechanic_diversity": "F_retrieval",
    "cross_episode_uniqueness": "F_script",
    "require_spec_block": "F_script",
    "require_spec_subfield": "F_script",
    "safe_zone_9x16_compliant": "F_layout",
    "NO_BOXED_PILLS": "F_layout",
    "NO_FAKE_TELEMETRY_HUD": "F_layout",
    "NO_DECORATIVE_MONOSPACE": "F_layout",
    "NO_DASHBOARD_SQUARE_GRIDS": "F_layout",
    "NO_GEOMETRIC_CLIPART_CURTAINS": "F_layout",
    "NO_FLOATING_PAPER_CARDS": "F_layout",
    "NO_CARTOON_TEXT_OUTLINE": "F_layout",
    "NO_CENTERED_REVEAL_PREFIX": "F_layout",
    "NO_DARK_SMUDGE_BACKING": "F_layout",
    "NO_ARCHIVAL_TITLE_DIVIDER": "F_layout",
    "luma_mean_avg": "F_layout",
    "sat_mean_avg": "F_layout",
    "vignette_falloff_pct": "F_layout",
    "NO_LINEAR_SPATIAL_EASING": "F_timing",
    "NO_PER_FRAME_RIG_EVAL": "F_timing",
}


@dataclass(frozen=True)
class BrandProfile:
    brand_id: str
    tokens_dir: Path | None
    analysis_dir: Path | None
    loudness_profile: str
    wpm_range: tuple[float, float]
    visual_lead_f: int
    audio_prelap_f: float
    rule_to_fault: dict[str, str] = field(default_factory=dict)


def load_brand_profile(brand_id: str = "studio-default", repo_root: Path = REPO_ROOT) -> BrandProfile:
    """Resolve a brand profile; returns a self-contained neutral profile for `studio-default`."""
    norm = (brand_id or "studio-default").strip().lower()
    if norm in ("studio-default", "studio", "neutral", "none"):
        return BrandProfile(
            brand_id="studio-default",
            tokens_dir=None,
            analysis_dir=None,
            loudness_profile="social_youtube",
            wpm_range=(130.0, 215.0),
            visual_lead_f=-3,
            audio_prelap_f=-3.5,
            rule_to_fault=dict(STUDIO_BASE_RULE_TO_FAULT),
        )

    brand_dir = repo_root / "brands" / norm
    tokens_dir = brand_dir / "tokens" if (brand_dir / "tokens").is_dir() else None
    analysis_dir = brand_dir / "analysis" if (brand_dir / "analysis").is_dir() else None
    rules = dict(STUDIO_BASE_RULE_TO_FAULT)
    if norm == "geoverum":
        rules.update(GEOVERUM_EXTRA_RULE_TO_FAULT)
        return BrandProfile(
            brand_id="geoverum",
            tokens_dir=tokens_dir,
            analysis_dir=analysis_dir,
            loudness_profile="geoverum",
            wpm_range=(179.0, 215.0),
            visual_lead_f=-3,
            audio_prelap_f=-3.5,
            rule_to_fault=rules,
        )

    return BrandProfile(
        brand_id=norm,
        tokens_dir=tokens_dir,
        analysis_dir=analysis_dir,
        loudness_profile="social_youtube",
        wpm_range=(130.0, 215.0),
        visual_lead_f=-3,
        audio_prelap_f=-3.5,
        rule_to_fault=rules,
    )
