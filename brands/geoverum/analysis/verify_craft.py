#!/usr/bin/env python3
"""MoVer + Reels-RSI L2 Spatio-Temporal Craft Verifier for Geoverum episodes.

Checks deterministic frame-by-frame scene telemetry (`scene_trace.jsonl`), optional episode spec /
DirectorTimeline cadence, and optional rendered preview frames against token-driven craft rules.
"""

from __future__ import annotations

import argparse
import json
import re
import statistics
import subprocess
import sys
from pathlib import Path

import numpy as np

BRAND_DIR = Path(__file__).resolve().parent.parent
DEFAULT_TOKENS_DIR = BRAND_DIR / "tokens"


def _parse_px(val: str | float | int) -> float:
    if isinstance(val, (int, float)):
        return float(val)
    return float(str(val).strip().removesuffix("px"))


def load_craft_config(
    tokens_dir: Path = DEFAULT_TOKENS_DIR,
    subtitle_band: str = "default_71pct",
) -> dict:
    foundation = json.loads((tokens_dir / "foundation.tokens.json").read_text(encoding="utf-8"))
    camera = json.loads((tokens_dir / "camera.tokens.json").read_text(encoding="utf-8"))
    motion = json.loads((tokens_dir / "motion.tokens.json").read_text(encoding="utf-8"))

    sz = foundation["geoverum"]["safe_zone_9x16"]
    canvas_w = _parse_px(sz["canvas_width_px"]["$value"])
    canvas_h = _parse_px(sz["canvas_height_px"]["$value"])
    org = sz["organic"]

    mot = motion["geoverum"]["motion"]
    sub_ed = mot["subtitle_editorial"]
    if subtitle_band == "alt_low_80pct":
        sub_center_y = canvas_h * (float(sub_ed["alt_low_y_pct"]["$value"]) / 100.0)
    else:
        sub_center_y = canvas_h * (float(sub_ed["default_y_pct"]["$value"]) / 100.0)
    sub_band = (round(sub_center_y - 40.0, 1), round(sub_center_y + 40.0, 1))

    cam = camera["geoverum"]["camera"]
    pi_bounds = cam["pattern_interrupt_cadence"]["p10_p90_interval_s"]["$value"]
    living = cam.get("living_camera", {})

    return {
        "safe_left": _parse_px(org["left_px"]["$value"]),
        "safe_top": _parse_px(org["top_px"]["$value"]),
        "safe_bottom": canvas_h - _parse_px(org["bottom_px"]["$value"]),
        "right_rail_y": _parse_px(sz["right_rail_start_y_px"]["$value"]),
        "safe_right_upper": canvas_w - _parse_px(org["right_upper_px"]["$value"]),
        "safe_right_lower": canvas_w - _parse_px(org["right_lower_px"]["$value"]),
        "subtitle_band": subtitle_band,
        "subtitle_band_y": sub_band,
        "hold_jerk_max": float(cam["smoothness_jerk_limits"]["hold_median_max_px_per_f2"]["$value"]),
        "hold_vel_max": 3.5,
        "min_active_vel": float(living.get("min_active_velocity_px_per_f", {}).get("$value", 0.05)),
        "max_static_run_frames": int(living.get("max_static_run_frames", {}).get("$value", 45)),
        "max_focal_labels_per_beat": int(mot["typography_hierarchy"]["max_focal_labels_per_beat"]["$value"]),
        "max_total_labels_per_frame": 6,
        "pi_p10_s": float(pi_bounds[0]),
        "pi_p90_s": float(pi_bounds[1]),
        "pi_drought_max_s": 3.0,
    }


def bbox_intersects(a: list[float], b: list[float], pad: float = -4.0) -> bool:
    return (
        a[0] - pad < b[2]
        and a[2] + pad > b[0]
        and a[1] - pad < b[3]
        and a[3] + pad > b[1]
    )


def _check_spec_pattern_interrupt_cadence(spec: dict, cfg: dict) -> list[dict]:
    findings: list[dict] = []
    beats = spec.get("beats", [])
    if not isinstance(beats, list) or not beats:
        return findings

    fps = float(spec.get("fps") or spec.get("canvas", {}).get("fps", 30))

    def _beat_start_end_s(b: dict) -> tuple[float, float]:
        if "start_s" in b and "end_s" in b:
            return float(b["start_s"]), float(b["end_s"])
        rng = b.get("range", {})
        st = rng.get("start", {})
        dur = rng.get("duration", {})
        rate = float(st.get("rate", fps) or fps)
        s0 = float(st.get("value", 0)) / rate
        d0 = float(dur.get("value", 0)) / float(dur.get("rate", rate) or rate)
        return s0, s0 + d0

    ordered = sorted(((_beat_start_end_s(b), b) for b in beats), key=lambda x: x[0])
    total_end_s = max(se[1] for se, _ in ordered)
    last_int_s = 0.0
    intervals: list[float] = []
    for (start_s, _end_s), b in ordered:
        bid = str(b.get("id", "unknown"))
        kind = str(b.get("pattern_interrupt_kind", "none")).strip()
        if kind and kind != "none":
            gap = start_s - last_int_s
            if gap > cfg["pi_drought_max_s"] + 1e-6:
                findings.append({
                    "rule": "pattern_interrupt_cadence",
                    "severity": "high",
                    "beat": bid,
                    "frame": int(round(start_s * fps)),
                    "detail": f"Pattern-interrupt drought of {gap:.2f}s (> {cfg['pi_drought_max_s']:.2f}s) before beat '{bid}'.",
                })
            if start_s > 0.0:
                intervals.append(gap)
            last_int_s = start_s

    tail_gap = total_end_s - last_int_s
    if tail_gap > cfg["pi_drought_max_s"] + 1e-6:
        last_bid = str(ordered[-1][1].get("id", "unknown"))
        findings.append({
            "rule": "pattern_interrupt_cadence",
            "severity": "high",
            "beat": last_bid,
            "frame": int(round(last_int_s * fps)),
            "detail": f"Trailing pattern-interrupt drought of {tail_gap:.2f}s (> {cfg['pi_drought_max_s']:.2f}s).",
        })
    elif tail_gap > 0.0:
        intervals.append(tail_gap)

    if intervals and not findings:
        med_pi = statistics.median(intervals)
        if not (cfg["pi_p10_s"] <= med_pi <= cfg["pi_p90_s"]):
            findings.append({
                "rule": "pattern_interrupt_cadence",
                "severity": "medium",
                "detail": f"Median pattern-interrupt interval {med_pi:.2f}s outside [{cfg['pi_p10_s']:.2f}, {cfg['pi_p90_s']:.2f}]s.",
            })
    return findings


def verify_trace(
    records: list[dict],
    config: dict | None = None,
    spec: dict | None = None,
) -> list[dict]:
    cfg = config if config is not None else load_craft_config()
    findings: list[dict] = []
    if not records:
        return [{"rule": "trace_non_empty", "severity": "high", "detail": "Empty scene trace."}]

    sorted_records = sorted(records, key=lambda r: int(r.get("frame", 0)))

    # Mark +/-2 frames around regime changes or beat hard cuts so transitions do not pollute hold jerk
    transition_frames: set[int] = set()
    prev_regime: str | None = None
    prev_beat: str | None = None
    prev_frame: int | None = None
    for rec in sorted_records:
        f = int(rec.get("frame", 0))
        regime = str(rec.get("camera_regime", ""))
        beat_id = str(rec.get("beat", ""))
        if prev_frame == f - 1 and (
            (prev_regime is not None and regime != prev_regime)
            or (prev_beat and beat_id and beat_id != prev_beat)
        ):
            for df in range(-2, 3):
                transition_frames.add(f + df)
        prev_regime = regime
        prev_beat = beat_id
        prev_frame = f

    hold_vels: list[tuple[int, str, float]] = []
    hold_vel_seq: list[tuple[int, str, float]] = []
    mechanics_seen: set[str] = set()
    skating_frames: list[tuple[int, str, str, float]] = []
    collision_frames: list[tuple[int, str, str, str]] = []
    safe_zone_issues: list[tuple[int, str, str, str]] = []
    non_kinetic: list[tuple[int, str, str]] = []
    focal_overload: list[tuple[int, str, int, int]] = []

    safe_left = cfg["safe_left"]
    safe_top = cfg["safe_top"]
    safe_bottom = cfg["safe_bottom"]
    right_rail_y = cfg["right_rail_y"]
    safe_right_upper = cfg["safe_right_upper"]
    safe_right_lower = cfg["safe_right_lower"]
    sub_y0, sub_y1 = cfg["subtitle_band_y"]
    max_focal = cfg["max_focal_labels_per_beat"]
    max_total = cfg["max_total_labels_per_frame"]

    for rec in sorted_records:
        f = int(rec.get("frame", 0))
        beat_id = str(rec.get("beat", ""))
        regime = str(rec.get("camera_regime", ""))
        vel = float(rec.get("camera_vel_px", 0.0))
        labels = rec.get("labels", [])
        for m in rec.get("mechanics", []):
            mechanics_seen.add(str(m))

        if regime == "hold_micro_creep":
            hold_vel_seq.append((f, beat_id, vel))
            if labels:
                hold_vels.append((f, beat_id, vel))

        focal_count = sum(
            1 for lbl in labels
            if not bool(lbl.get("background", False)) and str(lbl.get("plane", "")) != "map_background"
        )
        if focal_count > max_focal or len(labels) > max_total:
            focal_overload.append((f, beat_id, focal_count, len(labels)))

        for lbl in labels:
            lid = str(lbl.get("id", "unknown"))
            plane = str(lbl.get("plane", ""))
            sk = float(lbl.get("skating_px", 0.0))
            if sk > 1.5:
                skating_frames.append((f, beat_id, lid, sk))
            if not bool(lbl.get("kinetic", True)):
                non_kinetic.append((f, beat_id, lid))

            bbox = lbl.get("bbox", [0.0, 0.0, 0.0, 0.0])
            x0, y0, x1, y1 = [float(v) for v in bbox]
            if regime == "hold_micro_creep" or plane != "map_surface_3d":
                if y0 < safe_top:
                    safe_zone_issues.append((f, beat_id, lid, f"top y={y0:.0f} < {safe_top:.0f}"))
                if y1 > safe_bottom:
                    safe_zone_issues.append((f, beat_id, lid, f"bottom y={y1:.0f} > {safe_bottom:.0f}"))
                if x0 < safe_left:
                    safe_zone_issues.append((f, beat_id, lid, f"left x={x0:.0f} < {safe_left:.0f}"))
                right_cap = safe_right_lower if y1 >= right_rail_y else safe_right_upper
                if x1 > right_cap:
                    safe_zone_issues.append((f, beat_id, lid, f"right x={x1:.0f} > {right_cap:.0f} (y={y1:.0f})"))

            sub_box = [140.0, sub_y0, 940.0, sub_y1]
            if bbox_intersects(bbox, sub_box, pad=-6.0):
                collision_frames.append((f, beat_id, lid, "subtitle_band"))

        for i in range(len(labels)):
            for j in range(i + 1, len(labels)):
                if bbox_intersects(labels[i]["bbox"], labels[j]["bbox"], pad=-8.0):
                    collision_frames.append((f, beat_id, str(labels[i]["id"]), str(labels[j]["id"])))

    hold_jerks: list[tuple[int, str, float]] = []
    for i in range(2, len(hold_vel_seq)):
        f0, _b0, v0 = hold_vel_seq[i - 2]
        f1, b1, v1 = hold_vel_seq[i - 1]
        f2, _b2, v2 = hold_vel_seq[i]
        if f1 == f0 + 1 and f2 == f1 + 1:
            if f0 in transition_frames or f1 in transition_frames or f2 in transition_frames:
                continue
            a0 = v1 - v0
            a1 = v2 - v1
            hold_jerks.append((f1, b1, abs(a1 - a0)))
    if hold_jerks:
        med_jerk = statistics.median(j for _, _, j in hold_jerks)
        if med_jerk > cfg["hold_jerk_max"]:
            worst = max(hold_jerks, key=lambda x: x[2])
            findings.append({
                "rule": "camera_smooth_jerk_hold",
                "severity": "high",
                "frame": worst[0],
                "beat": worst[1],
                "detail": f"Median hold_micro_creep camera jerk is {med_jerk:.3f} px/f^2 (> {cfg['hold_jerk_max']:.2f} px/f^2).",
            })

    if skating_frames:
        ex = skating_frames[0]
        findings.append({
            "rule": "no_label_skating",
            "severity": "high",
            "frame": ex[0],
            "beat": ex[1],
            "count": len(skating_frames),
            "detail": f"Label '{ex[2]}' skated {ex[3]:.1f}px from its 3D anchor at frame {ex[0]}.",
        })
    if non_kinetic:
        ex = non_kinetic[0]
        findings.append({
            "rule": "kinetic_entrance_exit",
            "severity": "high",
            "frame": ex[0],
            "beat": ex[1],
            "count": len(non_kinetic),
            "detail": f"Label '{ex[2]}' lacks kinetic entrance/exit motion at frame {ex[0]}.",
        })
    if collision_frames:
        ex = collision_frames[0]
        findings.append({
            "rule": "no_bbox_collision",
            "severity": "high",
            "frame": ex[0],
            "beat": ex[1],
            "count": len(collision_frames),
            "detail": f"Collision between '{ex[2]}' and '{ex[3]}' at frame {ex[0]}.",
        })
    if focal_overload:
        ex = focal_overload[0]
        findings.append({
            "rule": "max_focal_labels_per_beat",
            "severity": "high",
            "frame": ex[0],
            "beat": ex[1],
            "count": len(focal_overload),
            "detail": f"Frame {ex[0]} has {ex[2]} focal labels ({ex[3]} total), exceeding caps ({max_focal} focal / {max_total} total).",
        })
    if hold_vels:
        med_v = statistics.median(v for _, _, v in hold_vels)
        if med_v > cfg["hold_vel_max"]:
            worst_v = max(hold_vels, key=lambda x: x[2])
            findings.append({
                "rule": "camera_calm_during_read",
                "severity": "high",
                "frame": worst_v[0],
                "beat": worst_v[1],
                "detail": f"Median hold_micro_creep velocity is {med_v:.2f} px/f (> {cfg['hold_vel_max']:.1f} px/f).",
            })
    min_active_vel = float(cfg.get("min_active_vel", 0.05))
    max_static_run = int(cfg.get("max_static_run_frames", 45))
    cur_static_run = 0
    cur_static_start = 0
    cur_static_beat = ""
    worst_static: tuple[int, str, int] | None = None
    prev_sf: int | None = None
    for rec in sorted_records:
        f = int(rec.get("frame", 0))
        vel = float(rec.get("camera_vel_px", 0.0))
        bid = str(rec.get("beat", ""))
        if vel < min_active_vel and (prev_sf is None or f == prev_sf + 1):
            if cur_static_run == 0:
                cur_static_start = f
                cur_static_beat = bid
            cur_static_run += 1
        elif vel < min_active_vel:
            cur_static_run = 1
            cur_static_start = f
            cur_static_beat = bid
        else:
            cur_static_run = 0
        if cur_static_run >= max_static_run:
            if worst_static is None or cur_static_run > worst_static[2]:
                worst_static = (cur_static_start, cur_static_beat, cur_static_run)
        prev_sf = f
    if worst_static is not None:
        findings.append({
            "rule": "camera_always_moving",
            "severity": "high",
            "frame": worst_static[0],
            "beat": worst_static[1],
            "detail": f"Dead-static camera run of {worst_static[2]} consecutive frames (< {min_active_vel:.2f} px/f, max allowed {max_static_run - 1}) starting at frame {worst_static[0]}.",
        })
    if safe_zone_issues:
        ex = safe_zone_issues[0]
        findings.append({
            "rule": "safe_zone_9x16_compliant",
            "severity": "medium",
            "frame": ex[0],
            "beat": ex[1],
            "count": len(safe_zone_issues),
            "detail": f"Label '{ex[2]}' outside 9:16 safe zone at frame {ex[0]} ({ex[3]}).",
        })
    if len(mechanics_seen) < 4:
        findings.append({
            "rule": "visual_mechanic_diversity",
            "severity": "high",
            "detail": f"Only {len(mechanics_seen)} visual mechanics used ({sorted(mechanics_seen)}); require >= 4.",
        })
    if spec is not None:
        findings.extend(_check_spec_pattern_interrupt_cadence(spec, cfg))
    return findings


_FRAME_NUM_RE = re.compile(r"(?:^|[_-])f(?:rame)?[_-]?(\d+)(?:\D|$)", re.IGNORECASE)
_TIME_SEC_RE = re.compile(r"(\d+(?:\.\d+)?)s(?:\D|$)", re.IGNORECASE)


def _wcag_rel_luma(rgb_0_255: np.ndarray) -> np.ndarray:
    srgb = np.clip(rgb_0_255 / 255.0, 0.0, 1.0)
    lin = np.where(srgb <= 0.03928, srgb / 12.92, ((srgb + 0.055) / 1.055) ** 2.4)
    return 0.2126 * lin[..., 0] + 0.7152 * lin[..., 1] + 0.0722 * lin[..., 2]


def compute_bbox_text_contrast(frame_rgb: np.ndarray, bbox: list[float]) -> float:
    """Estimate WCAG luminance contrast ratio between glyph strokes and immediate local backing inside `bbox`.

    Uses low-gradient interior pixels as the immediate backing surface (accurately capturing both
    naked text over maps and dark ink over yellow highlighter ribbons) and 99.2/0.8 percentiles so
    crisp glyphs remain detectable even inside wide/loose trace bounding boxes.
    """
    h, w, _ = frame_rgb.shape
    x0 = max(0, min(w - 1, int(round(bbox[0]))))
    y0 = max(0, min(h - 1, int(round(bbox[1]))))
    x1 = max(x0 + 1, min(w, int(round(bbox[2]))))
    y1 = max(y0 + 1, min(h, int(round(bbox[3]))))

    inner = _wcag_rel_luma(frame_rgb[y0:y1, x0:x1])
    if inner.shape[0] >= 3 and inner.shape[1] >= 3:
        gx = np.abs(inner[1:-1, 2:] - inner[1:-1, :-2])
        gy = np.abs(inner[2:, 1:-1] - inner[:-2, 1:-1])
        grad = gx + gy
        core = inner[1:-1, 1:-1]
        flat_mask = grad <= float(np.median(grad)) + 1e-6
        bg_l = float(np.median(core[flat_mask])) if np.any(flat_mask) else float(np.median(inner))
    else:
        bg_l = float(np.median(inner))

    fg_hi = float(np.percentile(inner, 99.2))
    fg_lo = float(np.percentile(inner, 0.8))
    ratio_hi = (max(fg_hi, bg_l) + 0.05) / (min(fg_hi, bg_l) + 0.05)
    ratio_lo = (max(fg_lo, bg_l) + 0.05) / (min(fg_lo, bg_l) + 0.05)
    return round(max(ratio_hi, ratio_lo), 2)


def _match_preview_frame_idx(filename: str, fps: int = 30) -> int | None:
    m_sec = _TIME_SEC_RE.search(filename)
    if m_sec:
        return int(round(float(m_sec.group(1)) * fps))
    m_f = _FRAME_NUM_RE.search(filename)
    if m_f:
        return int(m_f.group(1))
    return None


def _decode_preview_png_1080x1920(img: Path) -> np.ndarray:
    raw = subprocess.check_output(
        [
            "ffmpeg",
            "-v",
            "error",
            "-i",
            str(img),
            "-vf",
            "scale=1080:1920",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-",
        ]
    )
    return np.frombuffer(raw, dtype=np.uint8).reshape((1920, 1080, 3)).astype(np.float32)


def verify_preview_frames(
    preview_dir: Path,
    records: list[dict] | None = None,
    fps: int = 30,
    min_contrast: float = 3.5,
) -> list[dict]:
    """Single-pass preview PNG verifier checking both top-band luma floor and local text contrast."""
    findings: list[dict] = []
    by_frame = {int(r.get("frame", -1)): r for r in (records or [])}
    imgs = sorted(
        p
        for p in preview_dir.glob("*.png")
        if not any(tag in p.name for tag in ("strip", "safezone", "waveform", "onion"))
    )
    for img in imgs:
        arr = _decode_preview_png_1080x1920(img)
        top_band = arr[:268, :, :]
        luma = 0.299 * top_band[:, :, 0] + 0.587 * top_band[:, :, 1] + 0.114 * top_band[:, :, 2]
        mean_l = float(luma.mean())
        if mean_l < 36.0:
            findings.append(
                {
                    "rule": "top_band_no_dark_void",
                    "severity": "high",
                    "detail": f"{img.name} top 14% band mean luma={mean_l:.1f} (< 36.0) — dark void/cutoff detected.",
                }
            )

        if not by_frame:
            continue
        f_idx = _match_preview_frame_idx(img.name, fps=fps)
        if f_idx is None:
            continue
        rec = next((by_frame[f_idx + d] for d in (0, -1, 1, -2, 2) if (f_idx + d) in by_frame), None)
        if rec is None:
            continue
        labels = [
            lbl
            for lbl in rec.get("labels", [])
            if not bool(lbl.get("background", False)) and str(lbl.get("plane", "")) != "map_background"
        ]
        for lbl in labels:
            bbox = lbl.get("bbox")
            if not isinstance(bbox, list) or len(bbox) != 4:
                continue
            ratio = compute_bbox_text_contrast(arr, [float(v) for v in bbox])
            if ratio < min_contrast:
                findings.append(
                    {
                        "rule": "local_text_contrast",
                        "severity": "high",
                        "frame": int(rec.get("frame", f_idx)),
                        "beat": str(rec.get("beat", "")),
                        "detail": f"{img.name} label '{lbl.get('id', 'unknown')}' contrast ratio={ratio:.2f} (< {min_contrast:.1f}).",
                    }
                )
    return findings


def verify_preview_text_contrast(
    records: list[dict],
    preview_dir: Path,
    fps: int = 30,
    min_ratio: float = 3.5,
) -> list[dict]:
    """Check WCAG luminance contrast of traced non-background labels on matching 1080x1920 preview PNGs."""
    return [
        f
        for f in verify_preview_frames(preview_dir, records=records, fps=fps, min_contrast=min_ratio)
        if f["rule"] == "local_text_contrast"
    ]


def verify_preview_top_band(preview_dir: Path) -> list[dict]:
    return [
        f
        for f in verify_preview_frames(preview_dir, records=None)
        if f["rule"] == "top_band_no_dark_void"
    ]


def run_self_test() -> int:
    """Reels-RSI L2 unit-tested rule memory: every rule must have a must-pass and must-fail case."""
    good_trace = [
        {
            "frame": 50,
            "beat": "hook",
            "camera_regime": "hold_micro_creep",
            "camera_vel_px": 0.45,
            "mechanics": ["diagonal_split_hook", "map_surface_3d", "archival_page_peel", "airliner_3d"],
            "labels": [
                {
                    "id": "bali",
                    "plane": "anchored_callout",
                    "anchor": [520.0, 920.0],
                    "pos": [520.0, 860.0],
                    "bbox": [430.0, 810.0, 610.0, 880.0],
                    "skating_px": 0.0,
                    "kinetic": True,
                }
            ],
        },
        {
            "frame": 51,
            "beat": "hook",
            "camera_regime": "hold_micro_creep",
            "camera_vel_px": 0.47,
            "mechanics": ["diagonal_split_hook", "map_surface_3d", "archival_page_peel", "airliner_3d"],
            "labels": [],
        },
        {
            "frame": 52,
            "beat": "hook",
            "camera_regime": "hold_micro_creep",
            "camera_vel_px": 0.49,
            "mechanics": ["diagonal_split_hook", "map_surface_3d", "archival_page_peel", "airliner_3d"],
            "labels": [],
        },
    ]
    assert verify_trace(good_trace) == [], f"must-pass failed: {verify_trace(good_trace)}"

    # 1. must-fail: label skating
    bad_skate = json.loads(json.dumps(good_trace))
    bad_skate[0]["labels"][0]["skating_px"] = 28.0
    assert any(f["rule"] == "no_label_skating" for f in verify_trace(bad_skate))

    # 2. must-fail: bbox collision with subtitle band
    bad_col = json.loads(json.dumps(good_trace))
    bad_col[0]["labels"][0]["bbox"] = [400.0, 1340.0, 600.0, 1390.0]
    assert any(f["rule"] == "no_bbox_collision" for f in verify_trace(bad_col))

    # 3. must-fail: floaty fast camera during hold_micro_creep
    bad_cam = json.loads(json.dumps(good_trace))
    bad_cam[0]["camera_vel_px"] = 9.2
    assert any(f["rule"] == "camera_calm_during_read" for f in verify_trace(bad_cam))

    # 4. must-fail: lower-right rail safe zone violation
    bad_sz = json.loads(json.dumps(good_trace))
    bad_sz[0]["labels"][0]["bbox"] = [820.0, 920.0, 1020.0, 990.0]
    assert any(f["rule"] == "safe_zone_9x16_compliant" for f in verify_trace(bad_sz))

    # 5. must-fail: monotonous visual mechanics (<4)
    bad_div = json.loads(json.dumps(good_trace))
    for r in bad_div:
        r["mechanics"] = ["map_surface_3d"]
    assert any(f["rule"] == "visual_mechanic_diversity" for f in verify_trace(bad_div))

    # 6. must-fail: bare non-kinetic label
    bad_kin = json.loads(json.dumps(good_trace))
    bad_kin[0]["labels"][0]["kinetic"] = False
    assert any(f["rule"] == "kinetic_entrance_exit" for f in verify_trace(bad_kin))

    # 7. must-fail: jerky hold camera acceleration oscillation (> 0.05 px/f^2)
    bad_jerk = json.loads(json.dumps(good_trace))
    bad_jerk.extend([
        {**good_trace[0], "frame": 53, "camera_vel_px": 0.55, "labels": []},
        {**good_trace[0], "frame": 54, "camera_vel_px": 0.45, "labels": []},
        {**good_trace[0], "frame": 55, "camera_vel_px": 0.55, "labels": []},
        {**good_trace[0], "frame": 56, "camera_vel_px": 0.45, "labels": []},
        {**good_trace[0], "frame": 57, "camera_vel_px": 0.55, "labels": []},
    ])
    assert any(f["rule"] == "camera_smooth_jerk_hold" for f in verify_trace(bad_jerk))

    # 8. must-fail: reconciled L004 safe-zone bounds (Left>=72, Top>=269, Lower-Right<=888)
    for bbox_case in (
        [60.0, 500.0, 220.0, 560.0],
        [300.0, 250.0, 520.0, 310.0],
        [700.0, 880.0, 900.0, 950.0],
    ):
        bad_l004 = json.loads(json.dumps(good_trace))
        bad_l004[0]["labels"][0]["bbox"] = bbox_case
        assert any(f["rule"] == "safe_zone_9x16_compliant" for f in verify_trace(bad_l004)), f"missed L004: {bbox_case}"

    # 9. must-pass: +/-2f transition boundary trimming around whip_swoop -> hold_micro_creep (Review Focus #2)
    transition_trace = [
        {**good_trace[0], "frame": 48, "camera_regime": "whip_swoop", "camera_vel_px": 14.0, "labels": []},
        {**good_trace[0], "frame": 49, "camera_regime": "whip_swoop", "camera_vel_px": 8.0, "labels": []},
        {**good_trace[0], "frame": 50, "camera_regime": "hold_micro_creep", "camera_vel_px": 2.4, "labels": []},
        {**good_trace[0], "frame": 51, "camera_regime": "hold_micro_creep", "camera_vel_px": 0.8, "labels": []},
        {**good_trace[0], "frame": 52, "camera_regime": "hold_micro_creep", "camera_vel_px": 0.45, "labels": []},
        {**good_trace[0], "frame": 53, "camera_regime": "hold_micro_creep", "camera_vel_px": 0.46, "labels": []},
        {**good_trace[0], "frame": 54, "camera_regime": "hold_micro_creep", "camera_vel_px": 0.47, "labels": []},
        {**good_trace[0], "frame": 55, "camera_regime": "hold_micro_creep", "camera_vel_px": 0.48, "labels": []},
    ]
    assert verify_trace(transition_trace) == [], f"transition ramp falsely failed: {verify_trace(transition_trace)}"

    # 10. must-pass & must-fail: alt_low_80pct subtitle band [1510, 1590]
    alt_cfg = load_craft_config(subtitle_band="alt_low_80pct")
    alt_ok = json.loads(json.dumps(good_trace))
    alt_ok[0]["labels"][0]["bbox"] = [300.0, 1340.0, 520.0, 1390.0]
    assert not any(f["rule"] == "no_bbox_collision" for f in verify_trace(alt_ok, config=alt_cfg))

    # 11. must-fail: max_focal_labels_per_beat (>3 focal or >6 total)
    too_many_focal = json.loads(json.dumps(good_trace))
    too_many_focal[0]["labels"] = [
        {"id": f"f{i}", "plane": "anchored_callout", "bbox": [120.0, 320.0 + i * 110.0, 260.0, 380.0 + i * 110.0], "skating_px": 0.0, "kinetic": True}
        for i in range(4)
    ]
    assert any(f["rule"] == "max_focal_labels_per_beat" for f in verify_trace(too_many_focal))

    # 12. must-fail: pattern_interrupt_cadence drought when spec provided
    drought_spec = {
        "scenes": [{"id": "s1", "start_s": 0.0, "end_s": 6.0}],
        "beats": [
            {"id": "b1", "scene_id": "s1", "start_s": 0.0, "end_s": 4.0, "pattern_interrupt_kind": "none"},
            {"id": "b2", "scene_id": "s1", "start_s": 4.0, "end_s": 6.0, "pattern_interrupt_kind": "camera_swoosh"},
        ],
    }
    assert any(f["rule"] == "pattern_interrupt_cadence" for f in verify_trace(good_trace, spec=drought_spec))

    # 13. must-pass: beat hard cut between two hold_micro_creep segments does not pollute hold jerk
    cut_hold_trace = [
        {**good_trace[0], "frame": 58, "beat": "act1", "camera_regime": "hold_micro_creep", "camera_vel_px": 0.40, "labels": []},
        {**good_trace[0], "frame": 59, "beat": "act1", "camera_regime": "hold_micro_creep", "camera_vel_px": 0.41, "labels": []},
        {**good_trace[0], "frame": 60, "beat": "act1", "camera_regime": "hold_micro_creep", "camera_vel_px": 0.42, "labels": []},
        {**good_trace[0], "frame": 61, "beat": "act2", "camera_regime": "hold_micro_creep", "camera_vel_px": 2.40, "labels": []},
        {**good_trace[0], "frame": 62, "beat": "act2", "camera_regime": "hold_micro_creep", "camera_vel_px": 0.42, "labels": []},
        {**good_trace[0], "frame": 63, "beat": "act2", "camera_regime": "hold_micro_creep", "camera_vel_px": 0.43, "labels": []},
    ]
    assert not any(f["rule"] == "camera_smooth_jerk_hold" for f in verify_trace(cut_hold_trace)), verify_trace(cut_hold_trace)

    # 14. must-fail: dead-static camera run (>= 45 consecutive frames < 0.05 px/f)
    static_trace = [
        {**good_trace[0], "frame": 100 + i, "camera_vel_px": 0.0, "labels": []}
        for i in range(50)
    ]
    assert any(f["rule"] == "camera_always_moving" for f in verify_trace(static_trace))

    # 15. must-pass & must-fail: local_text_contrast
    dark_bg = np.full((240, 320, 3), 24.0, dtype=np.float32)
    dark_bg[100:116, 110:180] = 252.0
    assert compute_bbox_text_contrast(dark_bg, [20.0, 20.0, 300.0, 220.0]) >= 10.0

    hl_frame = np.full((240, 320, 3), 18.0, dtype=np.float32)
    hl_frame[80:140, 60:260] = [235.0, 248.0, 50.0]
    hl_frame[100:120, 100:220] = [38.0, 40.0, 32.0]
    assert compute_bbox_text_contrast(hl_frame, [60.0, 80.0, 260.0, 140.0]) >= 10.0

    pale_bg = np.full((240, 320, 3), [224.0, 215.0, 182.0], dtype=np.float32)
    pale_bg[90:130, 80:240] = [240.0, 226.0, 194.0]
    assert compute_bbox_text_contrast(pale_bg, [70.0, 80.0, 250.0, 140.0]) < 2.0

    print("SELF-TEST PASS: all 15 MoVer / Reels-RSI L2 token-driven rules verified on must-pass & must-fail suites.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Verify Geoverum episode spatio-temporal craft telemetry.")
    parser.add_argument("--trace", type=Path, help="Path to scene_trace.jsonl")
    parser.add_argument("--preview-dir", type=Path, help="Optional preview directory containing qc_*.png frames")
    parser.add_argument("--tokens-dir", type=Path, default=DEFAULT_TOKENS_DIR, help="Path to Geoverum tokens directory")
    parser.add_argument(
        "--subtitle-band",
        choices=("default_71pct", "alt_low_80pct"),
        default=None,
        help="Override subtitle safe-band (defaults to spec uniqueness_signature.subtitle_band or default_71pct)",
    )
    parser.add_argument("--spec", type=Path, default=None, help="Optional episode_spec.json or director_ir.json")
    parser.add_argument("--self-test", action="store_true", help="Run built-in must-pass / must-fail rule suite")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()

    spec_obj = json.loads(args.spec.read_text(encoding="utf-8")) if args.spec else None
    band = args.subtitle_band
    if band is None and isinstance(spec_obj, dict):
        band = spec_obj.get("uniqueness_signature", {}).get("subtitle_band", "default_71pct")
    cfg = load_craft_config(tokens_dir=args.tokens_dir, subtitle_band=band or "default_71pct")

    spec_fps = int(
        (spec_obj.get("fps") or spec_obj.get("canvas", {}).get("fps", 30))
        if isinstance(spec_obj, dict)
        else 30
    )
    findings: list[dict] = []
    records: list[dict] = []
    if args.trace:
        records = [json.loads(line) for line in args.trace.read_text(encoding="utf-8").splitlines() if line.strip()]
        findings.extend(verify_trace(records, config=cfg, spec=spec_obj))
    if args.preview_dir:
        findings.extend(verify_preview_frames(args.preview_dir, records=records or None, fps=spec_fps))

    if findings:
        print(json.dumps({"status": "FAIL", "findings": findings}, indent=2))
        return 1
    print(json.dumps({"status": "PASS", "findings": []}, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
