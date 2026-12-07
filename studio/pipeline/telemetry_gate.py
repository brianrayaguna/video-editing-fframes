#!/usr/bin/env python3
"""Brand-neutral post-render motion, rhythm, and audio telemetry gate.

Shared by `studio/tools/telemetry/analyze_samples.py --gate-mp4` and `studio/pipeline/orchestrator.py`.
Reads declarative loudness, AV prelap, and motion/rhythm corridors directly from `BrandGuardrails`
(`brands/<brand-id>/brand.json`) with optional sparse overrides.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path
from typing import Any

try:
    import numpy as _np
except ImportError:  # pragma: no cover - stdlib fallback
    _np = None

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.brand import BrandGuardrails, resolve_brand, resolve_loudness_spec


def parse_range_pair(raw: object) -> tuple[float, float] | None:
    if isinstance(raw, (list, tuple)) and len(raw) == 2:
        try:
            lo, hi = float(raw[0]), float(raw[1])
            return (lo, hi) if lo <= hi else (hi, lo)
        except (TypeError, ValueError):
            return None
    return None


def measure_motion_energy(
    video_path: Path,
    *,
    sample_fps: int = 4,
    width: int = 64,
    height: int = 36,
    static_mad_thresh: float = 0.8,
    low_motion_mad_thresh: float = 2.0,
    static_run_mad_thresh: float = 1.5,
) -> dict[str, float | int]:
    """Measure frame-to-frame pixel motion energy (MAD) and longest static hold via 4 FPS grayscale sampling."""
    frame_size = width * height
    cmd = [
        "ffmpeg",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        str(video_path),
        "-an",
        "-sn",
        "-dn",
        "-vf",
        f"fps={sample_fps},scale={width}:{height}:flags=fast_bilinear,format=gray",
        "-f",
        "rawvideo",
        "-",
    ]
    res = subprocess.run(cmd, capture_output=True, check=True)
    raw = res.stdout
    n_frames = len(raw) // frame_size
    if n_frames < 2:
        return {
            "sampled_pairs": 0,
            "motion_mad_mean": 0.0,
            "motion_mad_median": 0.0,
            "motion_mad_p90": 0.0,
            "static_pct": 100.0,
            "low_motion_pct": 100.0,
            "max_static_run_s": 0.0,
        }

    if _np is not None:
        frames = _np.frombuffer(raw[: n_frames * frame_size], dtype=_np.uint8).reshape((n_frames, frame_size))
        diffs = _np.abs(_np.diff(frames.astype(_np.int16), axis=0)).mean(axis=1).tolist()
    else:
        diffs = [
            sum(
                abs(x - y)
                for x, y in zip(
                    raw[(i - 1) * frame_size : i * frame_size],
                    raw[i * frame_size : (i + 1) * frame_size],
                )
            )
            / frame_size
            for i in range(1, n_frames)
        ]

    cur_static_run = 0
    max_static_run = 0
    for mad in diffs:
        if mad < static_run_mad_thresh:
            cur_static_run += 1
            if cur_static_run > max_static_run:
                max_static_run = cur_static_run
        else:
            cur_static_run = 0

    diffs_sorted = sorted(diffs)
    n = len(diffs)
    return {
        "sampled_pairs": n,
        "motion_mad_mean": round(sum(diffs) / n, 2),
        "motion_mad_median": round(diffs_sorted[n // 2], 2),
        "motion_mad_p90": round(diffs_sorted[min(n - 1, int(n * 0.9))], 2),
        "static_pct": round(sum(1 for d in diffs if d < static_mad_thresh) / n * 100.0, 1),
        "low_motion_pct": round(sum(1 for d in diffs if d < low_motion_mad_thresh) / n * 100.0, 1),
        "max_static_run_s": round(max_static_run / float(sample_fps), 2),
    }


def telemetry_guardrails_from_brand(
    brand: BrandGuardrails | str | None,
    *,
    repo_root: Path = REPO_ROOT,
    overrides: dict[str, Any] | None = None,
) -> tuple[BrandGuardrails, dict[str, Any]]:
    """Derive declarative audio, AV, and visual-motion telemetry guardrails from a registered Brand."""
    resolved = resolve_brand(brand, repo_root=repo_root)
    merged: dict[str, Any] = {}
    if not resolved.is_neutral_default:
        loudness = resolve_loudness_spec(resolved)
        merged["lufs_target"] = loudness.target_lufs
        merged["lufs_hard_range"] = [loudness.min_lufs, loudness.max_lufs]
        merged["true_peak_hard_ceiling_dbfs"] = loudness.max_true_peak_db
        merged["true_peak_ceiling_dbfs"] = loudness.max_true_peak_db
        merged["av_prelap_frames"] = resolved.audio_prelap_f

        tel = resolved.telemetry
        for field_name in (
            "hold_jerk_max_px_per_f2",
            "min_motion_mad_mean",
            "min_motion_mad_median",
            "max_low_motion_pct",
            "max_static_run_s",
            "max_hard_cuts",
        ):
            val = getattr(tel, field_name)
            if val is not None:
                merged[field_name] = val
        if tel.pattern_interrupt_range_s is not None:
            merged["pattern_interrupt_range_s"] = list(tel.pattern_interrupt_range_s)

    if isinstance(overrides, dict):
        merged.update(overrides)
    return resolved, merged


def evaluate_telemetry_gate(
    visual_summary: dict[str, Any],
    audio_summary: dict[str, Any] | None,
    guardrails: dict[str, Any] | None = None,
    allow_no_audio: bool = False,
    *,
    brand: BrandGuardrails | str | None = None,
    repo_root: Path = REPO_ROOT,
) -> dict[str, Any]:
    """Evaluate visual motion, camera stability, rhythm, and audio mastering metrics against Brand guardrails."""
    resolved_brand, cfg = telemetry_guardrails_from_brand(
        brand,
        repo_root=repo_root,
        overrides=guardrails if isinstance(guardrails, dict) else None,
    )

    hold_jerk_max = float(cfg.get("hold_jerk_max_px_per_f2", 0.05))
    pi_bounds = parse_range_pair(cfg.get("pattern_interrupt_range_s"))
    luma_bounds = parse_range_pair(cfg.get("luma_mean_range"))
    sat_bounds = parse_range_pair(cfg.get("sat_mean_range"))
    vig_bounds = parse_range_pair(cfg.get("vignette_falloff_range_pct"))

    min_mad_mean = float(cfg["min_motion_mad_mean"]) if cfg.get("min_motion_mad_mean") is not None else None
    min_mad_median = float(cfg["min_motion_mad_median"]) if cfg.get("min_motion_mad_median") is not None else None
    max_low_motion = float(cfg["max_low_motion_pct"]) if cfg.get("max_low_motion_pct") is not None else None
    max_static_run = float(cfg["max_static_run_s"]) if cfg.get("max_static_run_s") is not None else None
    max_hard_cuts = int(cfg["max_hard_cuts"]) if cfg.get("max_hard_cuts") is not None else None

    lufs_target = float(cfg["lufs_target"]) if cfg.get("lufs_target") is not None else None
    lufs_hard_override = parse_range_pair(cfg.get("lufs_hard_range"))
    tp_hard = float(cfg["true_peak_hard_ceiling_dbfs"]) if cfg.get("true_peak_hard_ceiling_dbfs") is not None else -1.0
    tp_target = float(cfg["true_peak_ceiling_dbfs"]) if cfg.get("true_peak_ceiling_dbfs") is not None else tp_hard
    duck_target = float(cfg["ducking_lowmid_target_db"]) if cfg.get("ducking_lowmid_target_db") is not None else None
    stem_duck_bounds = parse_range_pair(cfg.get("stem_ducking_range_db"))
    av_prelap_target = float(cfg["av_prelap_frames"]) if cfg.get("av_prelap_frames") is not None else None

    hard_failures: list[dict[str, Any]] = []
    advisories: list[dict[str, Any]] = []
    metrics: dict[str, Any] = {}

    def check_hard(metric: str, actual: float | int | None, ok: bool, expected: str) -> None:
        metrics[metric] = actual
        if not ok:
            hard_failures.append({
                "rule": metric,
                "metric": metric,
                "actual": actual,
                "expected": expected,
                "detail": f"{metric}={actual} outside expected {expected}",
                "severity": "hard",
            })

    def check_warn(metric: str, actual: float | int | None, ok: bool, expected: str) -> None:
        metrics[metric] = actual
        if not ok:
            advisories.append({
                "rule": metric,
                "metric": metric,
                "actual": actual,
                "expected": expected,
                "detail": f"{metric}={actual} outside target {expected}",
                "severity": "warn",
            })

    # Visual camera stability, energy, and rhythm checks
    jerk_hold = visual_summary.get("cam_jerk_hold_median")
    if jerk_hold is not None:
        check_hard("cam_jerk_hold_median", float(jerk_hold), float(jerk_hold) <= hold_jerk_max, f"<= {hold_jerk_max:.2f}")

    mad_mean = visual_summary.get("motion_mad_mean")
    if mad_mean is not None:
        mv = float(mad_mean)
        if min_mad_mean is not None:
            check_hard("motion_mad_mean", mv, mv >= min_mad_mean, f">= {min_mad_mean:.2f} (kinetic motion floor)")
        else:
            metrics["motion_mad_mean"] = mv

    mad_med = visual_summary.get("motion_mad_median")
    if mad_med is not None:
        mv = float(mad_med)
        if min_mad_median is not None:
            check_hard("motion_mad_median", mv, mv >= min_mad_median, f">= {min_mad_median:.2f} (continuous motion floor)")
        else:
            metrics["motion_mad_median"] = mv

    low_mot = visual_summary.get("low_motion_pct")
    if low_mot is not None:
        lv = float(low_mot)
        if max_low_motion is not None:
            check_hard("low_motion_pct", lv, lv <= max_low_motion, f"<= {max_low_motion:.1f}% (anti-slideshow cap)")
        else:
            metrics["low_motion_pct"] = lv

    static_run = visual_summary.get("max_static_run_s")
    if static_run is not None:
        sv = float(static_run)
        if max_static_run is not None:
            check_hard("max_static_run_s", sv, sv <= max_static_run, f"<= {max_static_run:.2f}s (no frozen holds)")
        else:
            metrics["max_static_run_s"] = sv

    hard_cuts = visual_summary.get("hard_cuts_count")
    if hard_cuts is not None:
        hc = int(hard_cuts)
        if max_hard_cuts is not None:
            check_warn("hard_cuts_count", hc, hc <= max_hard_cuts, f"<= {max_hard_cuts}")
        else:
            metrics["hard_cuts_count"] = hc

    for key, bounds, fmt in (
        ("luma_mean_avg", luma_bounds, ".1f"),
        ("sat_mean_avg", sat_bounds, ".3f"),
        ("vignette_falloff_pct", vig_bounds, ".1f"),
        ("pattern_interrupt_median_s", pi_bounds, ".2f"),
    ):
        val = visual_summary.get(key)
        if val is not None:
            fv = float(val)
            if bounds is not None:
                check_warn(key, fv, bounds[0] <= fv <= bounds[1], f"[{bounds[0]:{fmt}}, {bounds[1]:{fmt}}]")
            else:
                metrics[key] = fv

    # Audio & AV-sync checks
    if audio_summary is None:
        if not allow_no_audio:
            hard_failures.append({
                "rule": "missing_audio_stream",
                "metric": "missing_audio_stream",
                "actual": None,
                "expected": "audio stream present (or pass --allow-no-audio)",
                "detail": "missing_audio_stream: audio stream present (or pass --allow-no-audio)",
                "severity": "hard",
            })
    else:
        if lufs_hard_override is not None:
            lufs_hard_lo, lufs_hard_hi = lufs_hard_override
        elif lufs_target is not None:
            lufs_hard_lo, lufs_hard_hi = round(lufs_target - 2.0, 2), round(lufs_target + 2.0, 2)
        else:
            lufs_hard_lo, lufs_hard_hi = -26.0, -11.0

        lufs = audio_summary.get("integrated_lufs")
        if lufs is None:
            check_hard("integrated_lufs", None, False, f"[{lufs_hard_lo:.1f}, {lufs_hard_hi:.1f}] (non-silent audio stream)")
        else:
            lv = float(lufs)
            check_hard("integrated_lufs", lv, lufs_hard_lo <= lv <= lufs_hard_hi, f"[{lufs_hard_lo:.1f}, {lufs_hard_hi:.1f}] (hard)")
            if lufs_target is not None and lufs_hard_lo <= lv <= lufs_hard_hi:
                lo, hi = round(lufs_target - 0.6, 2), round(lufs_target + 0.6, 2)
                check_warn("integrated_lufs", lv, lo <= lv <= hi, f"[{lo:.1f}, {hi:.1f}]")

        tp = audio_summary.get("true_peak_dbfs")
        if tp is not None:
            tv = float(tp)
            check_hard("true_peak_dbfs", tv, tv <= tp_hard, f"<= {tp_hard:.1f} dBFS (hard)")
            if tv <= tp_hard and tp_target < tp_hard:
                check_warn("true_peak_dbfs", tv, tv <= tp_target, f"<= {tp_target:.1f} dBFS")

        stem_duck = audio_summary.get("stem_music_ducking_db")
        if stem_duck is not None:
            sdv = float(stem_duck)
            if stem_duck_bounds is not None:
                check_warn("stem_music_ducking_db", sdv, stem_duck_bounds[0] <= sdv <= stem_duck_bounds[1], f"[{stem_duck_bounds[0]:.1f}, {stem_duck_bounds[1]:.1f}] dB")
            else:
                metrics["stem_music_ducking_db"] = sdv
        else:
            duck = audio_summary.get("ducking_lowmid_delta_db")
            if duck is not None:
                dv = float(duck)
                if duck_target is not None:
                    d_lo, d_hi = duck_target - 6.0, duck_target + 5.0
                    check_warn("ducking_lowmid_delta_db", dv, d_lo <= dv <= d_hi, f"[{d_lo:.1f}, {d_hi:.1f}] dB")
                else:
                    metrics["ducking_lowmid_delta_db"] = dv

        lag = audio_summary.get("av_sync_best_lag_frames")
        if lag is not None:
            lag_v = float(lag)
            check_hard("av_sync_best_lag_frames", lag_v, abs(lag_v) <= 6.0, "abs(lag) <= 6f (hard)")
            if av_prelap_target is not None and abs(lag_v) <= 6.0:
                lag_lo, lag_hi = av_prelap_target - 1.5, av_prelap_target + 1.5
                check_warn("av_sync_best_lag_frames", lag_v, lag_lo <= lag_v <= lag_hi, f"[{lag_lo:.1f}, {lag_hi:.1f}]f")

        corr_hard_min = float(cfg.get("stereo_phase_correlation_hard_min", -0.2))
        corr_warn_min = float(cfg.get("stereo_phase_correlation_target_min", 0.2))
        bal_max = float(cfg.get("stereo_balance_max_abs_db", 2.5))

        st_corr = audio_summary.get("stereo_phase_correlation_median")
        if st_corr is not None:
            cv = float(st_corr)
            check_hard("stereo_phase_correlation_median", cv, cv >= corr_hard_min, f">= {corr_hard_min:.2f} (hard)")
            if cv >= corr_hard_min:
                check_warn("stereo_phase_correlation_median", cv, cv >= corr_warn_min, f">= {corr_warn_min:.2f}")

        st_bal = audio_summary.get("stereo_balance_db_median")
        if st_bal is not None:
            bv = float(st_bal)
            check_warn("stereo_balance_db_median", bv, abs(bv) <= bal_max, f"abs(balance) <= {bal_max:.1f} dB")

    status = "FAIL" if hard_failures else ("WARN" if advisories else "PASS")
    return {
        "brand": resolved_brand.brand_id,
        "status": status,
        "hard_failures": hard_failures,
        "advisories": advisories,
        "metrics": metrics,
    }


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Run fast post-render motion telemetry gate against a Brand contract.")
    ap.add_argument("video", type=Path, help="Rendered .mp4 file to evaluate")
    ap.add_argument("--brand", type=str, default="studio-default")
    ap.add_argument("--repo-root", type=Path, default=REPO_ROOT)
    ap.add_argument("--guardrails", type=Path, default=None, help="Optional JSON overrides")
    ap.add_argument("--allow-no-audio", action="store_true", default=True)
    ap.add_argument("--strict", action="store_true")
    ap.add_argument("--json-out", type=Path, default=None)
    args = ap.parse_args(argv)

    overrides = json.loads(args.guardrails.read_text(encoding="utf-8")) if args.guardrails else None
    motion = measure_motion_energy(args.video)
    report = evaluate_telemetry_gate(
        motion,
        None,
        guardrails=overrides,
        allow_no_audio=args.allow_no_audio,
        brand=args.brand,
        repo_root=args.repo_root,
    )
    report["video"] = str(args.video)
    rendered = json.dumps(report, indent=2, ensure_ascii=False)
    if args.json_out:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(rendered + "\n", encoding="utf-8")
    print(rendered)
    should_fail = report["status"] == "FAIL" or (args.strict and report["status"] == "WARN")
    return 1 if should_fail else 0


if __name__ == "__main__":
    raise SystemExit(main())
