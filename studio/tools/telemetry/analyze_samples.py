#!/usr/bin/env python3
"""
Incremental 30 FPS FFmpeg Full-Frame Extractor & Quantitative Video/Audio/Kinematics Analyzer
for the brand-neutral Studio telemetry domain tool.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np

def discover_repo_root(start: Path) -> Path:
    resolved = start.resolve()
    for candidate in (resolved, *resolved.parents):
        if (candidate / "studio" / "pipeline").is_dir():
            return candidate
    raise RuntimeError(f"Could not locate repository root containing studio/pipeline from {resolved}")


REPO_ROOT = discover_repo_root(Path(__file__).parent)
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.brand import (
    BRAND_SCHEMA_VERSION,
    NAMED_LOUDNESS_PROFILES,
    BrandGuardrails,
    resolve_brand,
    resolve_loudness_spec,
    validate_brand_manifest,
)
from studio.pipeline.visual_ledger import oklab_distance
from studio.pipeline.voice_align import parse_subtitle_file, parse_subtitle_with_cues

TELEMETRY_VERSION = "1.0"


def slugify_video(filename: str) -> str:
    stem = Path(filename).stem
    m = re.search(r"\[([A-Za-z0-9_-]{6,})\]", stem)
    vid_id = m.group(1) if m else ""
    clean = re.sub(r"\[[^\]]+\]", "", stem)
    clean = re.sub(r"[^A-Za-z0-9]+", "_", clean).strip("_").lower()
    words = [w for w in clean.split("_") if w][:5]
    slug = "_".join(words)
    return f"{slug}_{vid_id}" if vid_id else slug


def file_fingerprint(path: Path) -> str:
    h = hashlib.sha256()
    st = path.stat()
    h.update(f"{path.name}:{st.st_size}:{int(st.st_mtime)}".encode())
    with path.open("rb") as f:
        h.update(f.read(65536))
    return h.hexdigest()[:16]


def ffprobe_meta(path: Path) -> dict:
    raw = subprocess.check_output([
        "ffprobe", "-v", "quiet", "-print_format", "json",
        "-show_format", "-show_streams", str(path),
    ])
    info = json.loads(raw)
    v = next((s for s in info["streams"] if s["codec_type"] == "video"), {})
    a = next((s for s in info["streams"] if s["codec_type"] == "audio"), {})
    dur = float(info["format"]["duration"])
    num, den = (v.get("r_frame_rate", "30/1").split("/") + ["1"])[:2]
    fps = float(num) / max(float(den), 1.0)
    return {
        "file": path.name,
        "path": str(path),
        "duration_s": round(dur, 4),
        "width": int(v.get("width", 1080)),
        "height": int(v.get("height", 1920)),
        "fps": round(fps, 4),
        "nb_frames": int(v.get("nb_frames", round(dur * 30))),
        "v_codec": v.get("codec_name"),
        "pix_fmt": v.get("pix_fmt"),
        "v_bitrate": int(v.get("bit_rate", 0) or 0),
        "a_codec": a.get("codec_name"),
        "a_sample_rate": int(a.get("sample_rate", 44100) or 44100),
        "a_channels": int(a.get("channels", 2) or 2),
        "size_mb": round(int(info["format"]["size"]) / (1024 * 1024), 2),
    }


def extract_all_frames_30fps(video_path: Path, frames_dir: Path) -> int:
    frames_dir.mkdir(parents=True, exist_ok=True)
    existing = list(frames_dir.glob("f_*.jpg"))
    if existing:
        return len(existing)
    subprocess.run([
        "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
        "-i", str(video_path),
        "-vf", "fps=30",
        "-q:v", "3",
        str(frames_dir / "f_%05d.jpg"),
    ], check=True)
    return len(list(frames_dir.glob("f_*.jpg")))


def generate_contact_sheets(video_path: Path, sheets_dir: Path, duration_s: float) -> None:
    sheets_dir.mkdir(parents=True, exist_ok=True)
    overview = sheets_dir / "overview_1fps.jpg"
    if not overview.exists():
        n_frames = max(1, int(math.ceil(duration_s)))
        cols = 10
        rows = max(1, int(math.ceil(n_frames / cols)))
        vf = (
            f"fps=1,scale=216:384,"
            f"drawtext=text='%{{pts\\:hms}} (f=%{{eif\\:t*30\\:d}})':x=6:y=6:fontsize=16:"
            f"fontcolor=white:box=1:boxcolor=black@0.75,"
            f"tile={cols}x{rows}"
        )
        subprocess.run([
            "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
            "-i", str(video_path), "-vf", vf, "-frames:v", "1", "-q:v", "3",
            str(overview),
        ], check=True)

    hook_sheet = sheets_dir / "hook_0_5s_30fps.jpg"
    if not hook_sheet.exists():
        vf = (
            "fps=30,trim=start=0:end=5.0,setpts=PTS-STARTPTS,"
            "scale=180:320,"
            "drawtext=text='f%{eif\\:n\\:d\\:3}':x=4:y=4:fontsize=15:fontcolor=yellow:box=1:boxcolor=black@0.75,"
            "tile=15x10"
        )
        subprocess.run([
            "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
            "-i", str(video_path), "-vf", vf, "-frames:v", "1", "-q:v", "3",
            str(hook_sheet),
        ], check=True)


def phase_corr_shift(prev_gray: np.ndarray, curr_gray: np.ndarray) -> tuple[float, float, float]:
    """2D FFT phase correlation for sub-pixel camera translation (dx, dy) + peak confidence."""
    h, w = prev_gray.shape
    wy = np.hanning(h)[:, None]
    wx = np.hanning(w)[None, :]
    win = wy * wx
    a = (prev_gray - prev_gray.mean()) * win
    b = (curr_gray - curr_gray.mean()) * win
    fa = np.fft.rfft2(a)
    fb = np.fft.rfft2(b)
    cross = fa * np.conj(fb)
    mag = np.abs(cross)
    cross /= np.maximum(mag, 1e-8)
    corr = np.fft.irfft2(cross, s=(h, w))
    idx = np.unravel_index(np.argmax(corr), corr.shape)
    peak = float(corr[idx])
    dy, dx = int(idx[0]), int(idx[1])

    def refine(arr: np.ndarray, i: int, size: int) -> float:
        im1 = (i - 1) % size
        ip1 = (i + 1) % size
        v0, v1, v2 = float(arr[im1]), float(arr[i]), float(arr[ip1])
        denom = v0 - 2.0 * v1 + v2
        if abs(denom) < 1e-9:
            return 0.0
        return max(-0.5, min(0.5, 0.5 * (v0 - v2) / denom))

    sub_y = refine(corr[:, dx], dy, h)
    sub_x = refine(corr[dy, :], dx, w)
    if dy > h // 2:
        dy -= h
    if dx > w // 2:
        dx -= w
    return float(dx + sub_x), float(dy + sub_y), peak


def rgb_to_oklab(rgb_0_255: np.ndarray) -> np.ndarray:
    """Convert sRGB array (..., 3) in [0, 255] to perceptual OKLab (..., 3)."""
    srgb = np.clip(rgb_0_255 / 255.0, 0.0, 1.0)
    lin = np.where(srgb <= 0.04045, srgb / 12.92, ((srgb + 0.055) / 1.055) ** 2.4)
    r, g, b = lin[..., 0], lin[..., 1], lin[..., 2]
    l = np.cbrt(np.maximum(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b, 0.0))
    m = np.cbrt(np.maximum(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b, 0.0))
    s = np.cbrt(np.maximum(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b, 0.0))
    L = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s
    a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s
    b_ch = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s
    return np.stack([L, a, b_ch], axis=-1)


def laplacian_sharpness(gray: np.ndarray) -> float:
    """Variance of 4-neighbor 2D Laplacian as a deterministic sharpness/motion-blur proxy."""
    lap = (
        gray[:-2, 1:-1]
        + gray[2:, 1:-1]
        + gray[1:-1, :-2]
        + gray[1:-1, 2:]
        - 4.0 * gray[1:-1, 1:-1]
    )
    return float(np.var(lap))


def estimate_camera_motion_4dof(
    prev_gray: np.ndarray,
    curr_gray: np.ndarray,
    exclude_boxes_norm: list[tuple[float, float, float, float]] | None = None,
) -> tuple[float, float, float, float, float, float]:
    """Coarse-to-fine 3x3 patch-voting 4-DOF similarity fit `(tx, ty, zoom_pct, roll_deg, conf, inlier_ratio)`.

    Tracks fast whip-swoops up to ~240 px/f (at 1080p) without FFT patch wrap-around via a 2x coarse
    pyramid pass, then fits a robust IRLS 4-DOF `(tx, ty, zoom, roll)` model over 9 patches so both
    foreground UI overlays and radial zoom/roll motion are handled cleanly.
    """
    h, w = prev_gray.shape
    cx, cy = w * 0.5, h * 0.5

    prev_ds = 0.25 * (prev_gray[0::2, 0::2] + prev_gray[1::2, 0::2] + prev_gray[0::2, 1::2] + prev_gray[1::2, 1::2])
    curr_ds = 0.25 * (curr_gray[0::2, 0::2] + curr_gray[1::2, 0::2] + curr_gray[0::2, 1::2] + curr_gray[1::2, 1::2])
    cdx, cdy, c_conf = phase_corr_shift(prev_ds[16:144, 8:82], curr_ds[16:144, 8:82])
    px_shift_x = int(round(-2.0 * cdx)) if c_conf > 0.08 else 0
    px_shift_y = int(round(-2.0 * cdy)) if c_conf > 0.08 else 0

    ys = [(32, 117), (117, 202), (202, 288)]
    xs = [(12, 64), (64, 116), (116, 168)]
    obs: list[tuple[float, float, float, float, float]] = []

    for y0, y1 in ys:
        for x0, x1 in xs:
            if exclude_boxes_norm:
                px0, py0, px1, py1 = x0 / w, y0 / h, x1 / w, y1 / h
                if any(
                    px0 < bx1 and px1 > bx0 and py0 < by1 and py1 > by0
                    for bx0, by0, bx1, by1 in exclude_boxes_norm
                ):
                    continue
            ph, pw = y1 - y0, x1 - x0
            sx = max(-x0, min(w - x1, px_shift_x))
            sy = max(-y0, min(h - y1, px_shift_y))
            r_dx, r_dy, conf = phase_corr_shift(
                prev_gray[y0:y1, x0:x1],
                curr_gray[y0 + sy : y0 + sy + ph, x0 + sx : x0 + sx + pw],
            )
            if conf > 0.06:
                u = float(-sx) + r_dx
                v = float(-sy) + r_dy
                obs.append((0.5 * (x0 + x1) - cx, 0.5 * (y0 + y1) - cy, u, v, conf))

    if len(obs) < 3:
        if c_conf > 0.08:
            return float(2.0 * cdx), float(2.0 * cdy), 0.0, 0.0, float(c_conf), 1.0
        dx, dy, conf = phase_corr_shift(prev_gray[40:260, 15:165], curr_gray[40:260, 15:165])
        return dx, dy, 0.0, 0.0, conf, 1.0 if conf > 0.08 else 0.0

    n = len(obs)
    A = np.zeros((2 * n, 4), dtype=np.float64)
    b = np.zeros(2 * n, dtype=np.float64)
    base_w = np.zeros(n, dtype=np.float64)
    for i, (px, py, u, v, conf) in enumerate(obs):
        A[2 * i] = [1.0, 0.0, px, -py]
        A[2 * i + 1] = [0.0, 1.0, py, px]
        b[2 * i] = u
        b[2 * i + 1] = v
        base_w[i] = max(conf, 0.05)

    us = np.array([o[2] for o in obs], dtype=np.float64)
    vs = np.array([o[3] for o in obs], dtype=np.float64)
    theta = np.array([float(np.median(us)), float(np.median(vs)), 0.0, 0.0], dtype=np.float64)
    weights = base_w.copy()

    for _ in range(4):
        pred = A @ theta
        res_u = b[0::2] - pred[0::2]
        res_v = b[1::2] - pred[1::2]
        err = np.hypot(res_u, res_v)
        huber = np.where(err <= 1.5, 1.0, 1.5 / np.maximum(err, 1e-6))
        weights = base_w * np.where(err > 4.0, 0.02, huber)
        w2 = np.repeat(weights, 2)
        Aw = A * w2[:, None]
        bw = b * w2
        lhs = Aw.T @ A + np.diag([1e-8, 1e-8, 1e-6, 1e-6])
        rhs = Aw.T @ b
        try:
            theta = np.linalg.solve(lhs, rhs)
        except np.linalg.LinAlgError:
            break

    pred = A @ theta
    err = np.hypot(b[0::2] - pred[0::2], b[1::2] - pred[1::2])
    inlier_thresh = max(2.0, 0.12 * float(math.hypot(theta[0], theta[1])))
    inliers = err <= inlier_thresh
    inlier_ratio = float(np.mean(inliers))
    med_conf = float(np.median([obs[i][4] for i in range(n) if inliers[i]])) if np.any(inliers) else float(np.median([o[4] for o in obs]))

    tx, ty, z_fac, r_rad = float(theta[0]), float(theta[1]), float(theta[2]), float(theta[3])
    return tx, ty, z_fac * 100.0, math.degrees(r_rad), med_conf, inlier_ratio


def estimate_camera_motion_patch_vote(
    prev_gray: np.ndarray,
    curr_gray: np.ndarray,
    exclude_boxes_norm: list[tuple[float, float, float, float]] | None = None,
) -> tuple[float, float, float, float]:
    """Compatibility wrapper returning `(dx, dy, median_conf, inlier_ratio)` from the 4-DOF estimator."""
    tx, ty, _zp, _rd, conf, inlier_r = estimate_camera_motion_4dof(
        prev_gray, curr_gray, exclude_boxes_norm=exclude_boxes_norm
    )
    return tx, ty, conf, inlier_r


def estimate_quadrant_zoom_roll(prev_gray: np.ndarray, curr_gray: np.ndarray) -> tuple[float, float, float]:
    """Quadrant divergence zoom (%/frame) and rotational curl roll (deg/frame)."""
    dx_tl, dy_tl, c_tl = phase_corr_shift(prev_gray[40:150, 15:90], curr_gray[40:150, 15:90])
    dx_tr, dy_tr, c_tr = phase_corr_shift(prev_gray[40:150, 90:165], curr_gray[40:150, 90:165])
    dx_bl, dy_bl, c_bl = phase_corr_shift(prev_gray[150:260, 15:90], curr_gray[150:260, 15:90])
    dx_br, dy_br, c_br = phase_corr_shift(prev_gray[150:260, 90:165], curr_gray[150:260, 90:165])

    min_c = min(c_tl, c_tr, c_bl, c_br)
    if min_c < 0.05:
        return 0.0, 0.0, min_c

    div_x = (0.5 * (dx_tr + dx_br) - 0.5 * (dx_tl + dx_bl)) / 75.0
    div_y = (0.5 * (dy_bl + dy_br) - 0.5 * (dy_tl + dy_tr)) / 110.0
    zoom_pct = 0.5 * (div_x + div_y) * 100.0

    d_dy_dx = (0.5 * (dy_tr + dy_br) - 0.5 * (dy_tl + dy_bl)) / 75.0
    d_dx_dy = (0.5 * (dx_bl + dx_br) - 0.5 * (dx_tl + dx_tr)) / 110.0
    roll_deg = math.degrees(0.5 * (d_dy_dx - d_dx_dy))
    return float(zoom_pct), float(roll_deg), float(min_c)


def _distribution_summary(values: list[float], fallback: float = 0.0) -> dict[str, float]:
    if not values:
        v = round(float(fallback), 3)
        return {"mean": v, "p10": v, "p25": v, "p50": v, "p75": v, "p90": v}
    arr = np.array(values, dtype=np.float64)
    return {
        "mean": round(float(np.mean(arr)), 3),
        "p10": round(float(np.percentile(arr, 10)), 3),
        "p25": round(float(np.percentile(arr, 25)), 3),
        "p50": round(float(np.percentile(arr, 50)), 3),
        "p75": round(float(np.percentile(arr, 75)), 3),
        "p90": round(float(np.percentile(arr, 90)), 3),
    }


def detect_gradual_transitions(
    *,
    diff_global: list[float],
    cut_set: set[int],
    mean_oklabs: list[list[float]],
    luma_means: list[float],
    cut_thresh: float,
    med: float,
    mad: float,
) -> list[dict]:
    """Detect gradual transitions (dissolves, fades, smooth morphs) spanning 4-30 frames without hard-cut spikes."""
    n = len(diff_global)
    if n < 8:
        return []
    floor = max(2.5, med + 2.0 * max(mad, 0.5))
    gradual: list[dict] = []
    i = 1
    while i < n:
        if i not in cut_set and floor <= diff_global[i] < cut_thresh:
            s = i
            while i + 1 < n and (i + 1) not in cut_set and floor <= diff_global[i + 1] < cut_thresh:
                i += 1
            e = i
            dur = e - s + 1
            if 4 <= dur <= 30:
                cum_diff = float(sum(diff_global[s:e + 1]))
                oklab_shift = 0.0
                if s > 0 and e < len(mean_oklabs):
                    oklab_shift = float(
                        np.linalg.norm(
                            np.array(mean_oklabs[e], dtype=np.float32)
                            - np.array(mean_oklabs[s - 1], dtype=np.float32)
                        )
                    )
                luma_shift = abs(float(luma_means[e] - luma_means[s - 1])) if (s > 0 and e < len(luma_means)) else 0.0
                if cum_diff >= 18.0 and (oklab_shift >= 0.05 or luma_shift >= 8.0):
                    kind = "fade" if luma_shift >= 15.0 and oklab_shift < 0.08 else "dissolve_or_morph"
                    gradual.append({
                        "start_f": s,
                        "end_f": e,
                        "dur_f": dur,
                        "time_s": round(s / 30.0, 3),
                        "kind": kind,
                        "cumulative_diff": round(cum_diff, 2),
                        "oklab_shift": round(oklab_shift, 4),
                        "luma_shift": round(luma_shift, 2),
                    })
        i += 1
    return gradual


def compute_quartile_pacing_curve(
    *,
    total_frames: int,
    dedup_pi: list[dict],
    cuts: list[dict],
    cam_speed: list[float],
    luma_means: list[float],
    cut_set: set[int],
) -> dict:
    """Compute a 4-quartile temporal pacing arc (Opening -> Rising -> Escalation -> Climax/Outro)."""
    if total_frames < 4:
        return {"quartiles": [], "arc_shape": "insufficient_duration"}
    labels = ("Q1_opening", "Q2_rising", "Q3_escalation", "Q4_climax_outro")
    quartiles: list[dict] = []
    ipm_series: list[float] = []
    for idx, label in enumerate(labels):
        f0 = int(round((idx / 4.0) * total_frames))
        f1 = int(round(((idx + 1) / 4.0) * total_frames))
        span_f = max(1, f1 - f0)
        span_min = max((span_f / 30.0) / 60.0, 1e-4)
        q_pi = [ev for ev in dedup_pi if f0 <= ev["frame"] < f1]
        q_cuts = [c for c in cuts if f0 <= c["frame"] < f1]
        q_speeds = [cam_speed[k] for k in range(f0, min(f1, len(cam_speed))) if k > 0 and k not in cut_set]
        q_luma = luma_means[f0:min(f1, len(luma_means))]
        calm_pct = (sum(1 for s in q_speeds if s < 1.5) / max(len(q_speeds), 1)) * 100.0
        ipm = round(len(q_pi) / span_min, 2)
        ipm_series.append(ipm)
        quartiles.append({
            "quartile": label,
            "start_s": round(f0 / 30.0, 2),
            "end_s": round(f1 / 30.0, 2),
            "interrupts_count": len(q_pi),
            "cuts_count": len(q_cuts),
            "interrupts_per_min": ipm,
            "cam_speed_median": round(float(np.median(q_speeds)), 2) if q_speeds else 0.0,
            "calm_hold_pct": round(calm_pct, 1),
            "luma_mean": round(float(np.mean(q_luma)), 2) if q_luma else 0.0,
        })

    q1, q2, q3, q4 = ipm_series
    if q4 > q1 * 1.20 and q3 >= q2 * 0.90:
        arc_shape = "accelerating"
    elif q1 > q4 * 1.25:
        arc_shape = "front_loaded"
    elif max(ipm_series) - min(ipm_series) <= max(4.0, 0.20 * max(np.mean(ipm_series), 1.0)):
        arc_shape = "steady"
    else:
        arc_shape = "breathing_wave"
    return {"quartiles": quartiles, "arc_shape": arc_shape}


def summarize_spatial_activity(diff_bands: list[list[float]]) -> dict:
    """Summarize normalized visual motion energy across the 4 vertical canvas bands."""
    if not diff_bands:
        return {
            "top_0_25_pct": 0.0,
            "upper_mid_25_50_pct": 0.0,
            "lower_mid_50_75_pct": 0.0,
            "bottom_75_100_pct": 0.0,
            "center_focus_pct": 0.0,
            "dominant_zone": "unknown",
        }
    arr = np.array(diff_bands, dtype=np.float64)
    totals = arr.mean(axis=0)
    grand = float(totals.sum())
    if grand <= 1e-9:
        shares = [25.0, 25.0, 25.0, 25.0]
    else:
        shares = [round(float(v / grand) * 100.0, 1) for v in totals]
    zones = ("top_0_25", "upper_mid_25_50", "lower_mid_50_75", "bottom_75_100")
    dom_idx = int(np.argmax(shares))
    return {
        "top_0_25_pct": shares[0],
        "upper_mid_25_50_pct": shares[1],
        "lower_mid_50_75_pct": shares[2],
        "bottom_75_100_pct": shares[3],
        "center_focus_pct": round(shares[1] + shares[2], 1),
        "dominant_zone": zones[dom_idx],
    }


def analyze_video_stream_30fps(
    video_path: Path,
    orig_w: int,
    orig_h: int,
    ocr_boxes_by_frame: dict[int, list[tuple[float, float, float, float]]] | None = None,
) -> dict:
    """Stream all 30 FPS frames at 180x320 RGB24 via FFmpeg into NumPy for exact per-frame telemetry."""
    sw, sh = 180, 320
    scale_x = orig_w / sw
    scale_y = orig_h / sh
    cmd = [
        "ffmpeg", "-hide_banner", "-loglevel", "error",
        "-i", str(video_path),
        "-vf", f"fps=30,scale={sw}:{sh}",
        "-f", "rawvideo", "-pix_fmt", "rgb24", "-",
    ]
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE)
    assert proc.stdout is not None
    frame_bytes = sw * sh * 3

    luma_means: list[float] = []
    luma_stds: list[float] = []
    glow_ratios: list[float] = []
    dark_ratios: list[float] = []
    sat_means: list[float] = []
    vignette_ratios: list[float] = []
    warm_ratios: list[float] = []
    cool_ratios: list[float] = []
    mean_rgbs: list[list[float]] = []
    mean_oklabs: list[list[float]] = []
    sharpness_scores: list[float] = []
    first_lumas: list[np.ndarray] = []
    last_lumas: list[np.ndarray] = []

    shadow_rgb_sum = np.zeros(3, dtype=np.float64)
    shadow_cnt = 0
    mid_rgb_sum = np.zeros(3, dtype=np.float64)
    mid_cnt = 0
    high_rgb_sum = np.zeros(3, dtype=np.float64)
    high_cnt = 0

    diff_global: list[float] = []
    diff_bands: list[list[float]] = []
    cam_dx: list[float] = []
    cam_dy: list[float] = []
    cam_conf: list[float] = []
    cam_inlier_ratios: list[float] = []
    cam_speed: list[float] = []
    zoom_pcts: list[float] = []
    roll_degs: list[float] = []
    quad_confs: list[float] = []
    white_bar_cols: list[int] = []
    color_samples: list[tuple[int, int, int]] = []

    prev_rgb = None
    prev_gray = None
    frame_idx = 0

    while True:
        buf = proc.stdout.read(frame_bytes)
        if len(buf) < frame_bytes:
            break
        rgb = np.frombuffer(buf, dtype=np.uint8).reshape((sh, sw, 3)).astype(np.float32)
        r, g, b = rgb[:, :, 0], rgb[:, :, 1], rgb[:, :, 2]
        luma = 0.299 * r + 0.587 * g + 0.114 * b
        cmax = np.maximum(np.maximum(r, g), b)
        cmin = np.minimum(np.minimum(r, g), b)
        sat = np.where(cmax > 1.0, (cmax - cmin) / np.maximum(cmax, 1.0), 0.0)

        luma_means.append(round(float(luma.mean()), 2))
        luma_stds.append(round(float(luma.std()), 2))
        glow_ratios.append(round(float((luma > 225.0).mean()), 4))
        dark_ratios.append(round(float((luma < 28.0).mean()), 4))
        sat_means.append(round(float(sat.mean()), 4))

        m_rgb = rgb.mean(axis=(0, 1))
        mean_rgbs.append([float(m_rgb[0]), float(m_rgb[1]), float(m_rgb[2])])
        m_oklab = rgb_to_oklab(m_rgb[None, :])[0]
        mean_oklabs.append([float(m_oklab[0]), float(m_oklab[1]), float(m_oklab[2])])
        sharpness_scores.append(round(laplacian_sharpness(luma), 2))
        if len(first_lumas) < 3:
            first_lumas.append(luma.copy())
        last_lumas.append(luma.copy())
        if len(last_lumas) > 3:
            last_lumas.pop(0)
        warm_ratios.append(float((r > (b + 12.0)).mean()))
        cool_ratios.append(float((b > (r + 12.0)).mean()))

        c_tl = luma[0:64, 0:36].mean()
        c_tr = luma[0:64, sw - 36:sw].mean()
        c_bl = luma[sh - 64:sh, 0:36].mean()
        c_br = luma[sh - 64:sh, sw - 36:sw].mean()
        corners = 0.25 * float(c_tl + c_tr + c_bl + c_br)
        center = float(luma[96:224, 54:126].mean())
        vignette_ratios.append(round(corners / max(center, 1.0), 4))

        if frame_idx % 3 == 0:
            sh_mask = luma < 75.0
            md_mask = (luma >= 75.0) & (luma <= 180.0)
            hi_mask = luma > 180.0
            if np.any(sh_mask):
                pts = rgb[sh_mask]
                shadow_rgb_sum += pts.sum(axis=0)
                shadow_cnt += len(pts)
            if np.any(md_mask):
                pts = rgb[md_mask]
                mid_rgb_sum += pts.sum(axis=0)
                mid_cnt += len(pts)
            if np.any(hi_mask):
                pts = rgb[hi_mask]
                high_rgb_sum += pts.sum(axis=0)
                high_cnt += len(pts)

        if frame_idx % 15 == 0:
            quant = (rgb[::4, ::4].reshape(-1, 3) // 16).astype(np.int32)
            keys = quant[:, 0] * 256 + quant[:, 1] * 16 + quant[:, 2]
            uniq, counts = np.unique(keys, return_counts=True)
            top_idx = np.argsort(counts)[-6:][::-1]
            for k in uniq[top_idx]:
                cr = int((k // 256) * 16 + 8)
                cg = int(((k % 256) // 16) * 16 + 8)
                cb = int((k % 16) * 16 + 8)
                color_samples.append((cr, cg, cb))

        col_means = luma.mean(axis=0)
        bright_cols = np.where(col_means[3:sw - 3] > 235.0)[0]
        if 1 <= len(bright_cols) <= 6 and (bright_cols[-1] - bright_cols[0]) <= 6:
            white_bar_cols.append(int(bright_cols.mean() + 3))
        else:
            white_bar_cols.append(-1)

        if prev_rgb is not None:
            adiff = np.abs(rgb - prev_rgb).mean(axis=2)
            diff_global.append(round(float(adiff.mean()), 3))
            b0 = float(adiff[0:80, :].mean())
            b1 = float(adiff[80:160, :].mean())
            b2 = float(adiff[160:240, :].mean())
            b3 = float(adiff[240:320, :].mean())
            diff_bands.append([round(b0, 3), round(b1, 3), round(b2, 3), round(b3, 3)])

            ex_boxes = ocr_boxes_by_frame.get(frame_idx) if ocr_boxes_by_frame else None
            dx, dy, zp, rd, conf, inlier_r = estimate_camera_motion_4dof(
                prev_gray, luma, exclude_boxes_norm=ex_boxes
            )
            dx_full = dx * scale_x
            dy_full = dy * scale_y
            spd = math.hypot(dx_full, dy_full)
            cam_dx.append(round(dx_full, 2))
            cam_dy.append(round(dy_full, 2))
            cam_conf.append(round(conf, 4))
            cam_inlier_ratios.append(round(inlier_r, 4))
            cam_speed.append(round(spd, 2))

            if conf > 0.08 and inlier_r >= 0.4:
                zoom_pcts.append(round(zp, 4))
                roll_degs.append(round(rd, 4))
                quad_confs.append(round(conf, 4))
            else:
                zoom_pcts.append(0.0)
                roll_degs.append(0.0)
                quad_confs.append(0.0)
        else:
            diff_global.append(0.0)
            diff_bands.append([0.0, 0.0, 0.0, 0.0])
            cam_dx.append(0.0)
            cam_dy.append(0.0)
            cam_conf.append(1.0)
            cam_inlier_ratios.append(1.0)
            cam_speed.append(0.0)
            zoom_pcts.append(0.0)
            roll_degs.append(0.0)
            quad_confs.append(1.0)

        prev_rgb = rgb
        prev_gray = luma
        frame_idx += 1

    proc.wait()

    dg = np.array(diff_global, dtype=np.float32)
    med = float(np.median(dg)) if len(dg) else 0.0
    mad = float(np.median(np.abs(dg - med))) if len(dg) else 1.0
    cut_thresh = max(14.0, med + 8.0 * max(mad, 0.5))
    cuts = []
    last_cut = -15
    for i, val in enumerate(diff_global):
        if i > 0 and val >= cut_thresh and (i - last_cut) >= 10:
            cuts.append({"frame": i, "time_s": round(i / 30.0, 3), "diff": val})
            last_cut = i
    cut_set = {c["frame"] for c in cuts}

    color_transitions = []
    rgbs_arr = np.array(mean_rgbs, dtype=np.float32)
    oklabs_arr = np.array(mean_oklabs, dtype=np.float32)
    sats_arr = np.array(sat_means, dtype=np.float32)
    last_ct = -35
    for i in range(15, frame_idx - 15):
        if (i - last_ct) < 30:
            continue
        rgb_before = rgbs_arr[i - 15:i].mean(axis=0)
        rgb_after = rgbs_arr[i:i + 15].mean(axis=0)
        rgb_delta = float(np.linalg.norm(rgb_after - rgb_before))
        oklab_delta = float(np.linalg.norm(oklabs_arr[i:i + 15].mean(axis=0) - oklabs_arr[i - 15:i].mean(axis=0)))
        sat_delta = abs(float(sats_arr[i:i + 15].mean() - sats_arr[i - 15:i].mean()))
        if rgb_delta > 28.0 or oklab_delta > 0.11 or sat_delta > 0.14:
            color_transitions.append({
                "frame": i,
                "time_s": round(i / 30.0, 3),
                "rgb_delta": round(rgb_delta, 2),
                "oklab_delta_e": round(oklab_delta, 4),
                "sat_delta": round(sat_delta, 3),
            })
            last_ct = i

    white_wipes = []
    i = 0
    while i < len(white_bar_cols):
        if white_bar_cols[i] >= 0:
            j = i
            while j + 1 < len(white_bar_cols) and white_bar_cols[j + 1] >= 0:
                j += 1
            dur = j - i + 1
            if dur >= 4:
                xs = white_bar_cols[i:j + 1]
                diffs = [xs[k + 1] - xs[k] for k in range(len(xs) - 1)]
                span_px = xs[-1] - xs[0]
                mono_pos = all(d >= -1 for d in diffs) and span_px >= 15
                mono_neg = all(d <= 1 for d in diffs) and span_px <= -15
                if mono_pos or mono_neg:
                    white_wipes.append({
                        "start_f": i,
                        "end_f": j,
                        "dur_f": dur,
                        "direction": "L->R" if mono_pos else "R->L",
                    })
            i = j + 1
        else:
            i += 1

    speeds = [
        cam_speed[k]
        for k in range(1, frame_idx)
        if k not in cut_set and cam_conf[k] > 0.08
    ]
    n_valid = max(len(speeds), 1)
    calm_pct = 100.0 * sum(1 for v in speeds if v < 1.0) / n_valid
    drift_pct = 100.0 * sum(1 for v in speeds if 1.0 <= v < 6.0) / n_valid
    swoosh_pct = 100.0 * sum(1 for v in speeds if v >= 6.0) / n_valid

    accel_all: list[float] = []
    jerk_all: list[float] = []
    jerk_hold: list[float] = []
    jerk_swoosh: list[float] = []
    prev_v = None
    prev_a = None
    for k in range(1, frame_idx):
        if k in cut_set or (k - 1) in cut_set or (k + 1) in cut_set or cam_conf[k] <= 0.08:
            prev_v = None
            prev_a = None
            continue
        v = cam_speed[k]
        if prev_v is not None:
            a = abs(v - prev_v)
            accel_all.append(a)
            if prev_a is not None:
                jk = abs(a - prev_a)
                jerk_all.append(jk)
                if v < 1.5:
                    jerk_hold.append(jk)
                elif v >= 6.0:
                    jerk_swoosh.append(jk)
            prev_a = a
        prev_v = v

    is_sw = [
        (k > 0 and k not in cut_set and cam_conf[k] > 0.08 and cam_speed[k] >= 6.0)
        for k in range(frame_idx)
    ]
    for k in range(1, frame_idx - 1):
        if not is_sw[k] and is_sw[k - 1] and is_sw[k + 1] and k not in cut_set:
            is_sw[k] = True
    swooshes = []
    k = 0
    while k < frame_idx:
        if is_sw[k]:
            s = k
            while k + 1 < frame_idx and is_sw[k + 1]:
                k += 1
            e = k
            dur = e - s + 1
            if dur >= 3:
                seg_speeds = cam_speed[s:e + 1]
                pk_rel = int(np.argmax(seg_speeds))
                swooshes.append({
                    "start_f": s,
                    "end_f": e,
                    "dur_f": dur,
                    "peak_speed": round(float(seg_speeds[pk_rel]), 2),
                    "peak_norm_t": round(pk_rel / max(dur - 1, 1), 3),
                })
        k += 1

    valid_zoom = [abs(zoom_pcts[k]) for k in range(1, frame_idx) if k not in cut_set and quad_confs[k] >= 0.05]
    valid_roll = [abs(roll_degs[k]) for k in range(1, frame_idx) if k not in cut_set and quad_confs[k] >= 0.05]

    pi_frames: list[tuple[int, str]] = []
    for c in cuts:
        pi_frames.append((c["frame"], "cut"))
    for sw_ev in swooshes:
        if sw_ev["peak_speed"] >= 12.0:
            pi_frames.append((sw_ev["start_f"], "swoosh"))
    for ct in color_transitions:
        pi_frames.append((ct["frame"], "color_shift"))
    for ww in white_wipes:
        pi_frames.append((ww["start_f"], "white_wipe"))

    gradual_transitions = detect_gradual_transitions(
        diff_global=diff_global,
        cut_set=cut_set,
        mean_oklabs=mean_oklabs,
        luma_means=luma_means,
        cut_thresh=cut_thresh,
        med=med,
        mad=mad,
    )
    for gt in gradual_transitions:
        pi_frames.append((gt["start_f"], "gradual_transition"))
    pi_frames.sort(key=lambda x: x[0])

    dedup_pi: list[dict] = []
    for pf, ptype in pi_frames:
        if not dedup_pi or (pf - dedup_pi[-1]["frame"]) >= 15:
            dedup_pi.append({"frame": pf, "time_s": round(pf / 30.0, 2), "type": ptype})

    pi_intervals = []
    prev_pi_s = 0.0
    for ev in dedup_pi:
        pi_intervals.append(ev["time_s"] - prev_pi_s)
        prev_pi_s = ev["time_s"]
    dur_s = frame_idx / 30.0
    if dur_s - prev_pi_s > 0.5:
        pi_intervals.append(dur_s - prev_pi_s)

    pal_counts: dict[str, int] = {}
    for cr, cg, cb in color_samples:
        hx = f"#{cr:02x}{cg:02x}{cb:02x}"
        pal_counts[hx] = pal_counts.get(hx, 0) + 1
    top_palette = sorted(pal_counts.items(), key=lambda x: x[1], reverse=True)[:16]

    cut_intervals = []
    prev_t = 0.0
    for c in cuts:
        cut_intervals.append(round(c["time_s"] - prev_t, 3))
        prev_t = c["time_s"]
    if dur_s - prev_t > 0.5:
        cut_intervals.append(round(dur_s - prev_t, 3))

    shot_dist = _distribution_summary(cut_intervals, fallback=dur_s)
    pi_dist = _distribution_summary(pi_intervals, fallback=dur_s)
    pacing_curve = compute_quartile_pacing_curve(
        total_frames=frame_idx,
        dedup_pi=dedup_pi,
        cuts=cuts,
        cam_speed=cam_speed,
        luma_means=luma_means,
        cut_set=cut_set,
    )
    spatial_activity = summarize_spatial_activity(diff_bands)

    shadow_rgb = (shadow_rgb_sum / max(shadow_cnt, 1)).round(1).tolist()
    mid_rgb = (mid_rgb_sum / max(mid_cnt, 1)).round(1).tolist()
    high_rgb = (high_rgb_sum / max(high_cnt, 1)).round(1).tolist()

    if len(oklabs_arr):
        ok_m = oklabs_arr.mean(axis=0)
        ok_c = float(math.hypot(float(ok_m[1]), float(ok_m[2])))
        ok_h = float(math.degrees(math.atan2(float(ok_m[2]), float(ok_m[1]))) % 360.0)
        oklab_mean_lch = [round(float(ok_m[0]), 4), round(ok_c, 4), round(ok_h, 1)]
    else:
        oklab_mean_lch = [0.0, 0.0, 0.0]

    hold_sharp = [sharpness_scores[k] for k in range(1, frame_idx) if k not in cut_set and cam_speed[k] < 1.5]
    swoosh_sharp = [sharpness_scores[k] for k in range(1, frame_idx) if k not in cut_set and cam_speed[k] >= 12.0]
    blur_hold_med = round(float(np.median(hold_sharp)), 2) if hold_sharp else 0.0
    blur_swoosh_med = round(float(np.median(swoosh_sharp)), 2) if swoosh_sharp else blur_hold_med
    motion_blur_ratio = round(blur_swoosh_med / max(blur_hold_med, 1e-3), 3) if blur_hold_med > 0 else 1.0

    hook_end_f = min(150, frame_idx)
    hook_pi = [ev for ev in dedup_pi if ev["frame"] < hook_end_f]
    hook_summary = {
        "window_s": round(hook_end_f / 30.0, 2),
        "cuts": sum(1 for c in cuts if c["frame"] < hook_end_f),
        "swooshes": sum(1 for sw_ev in swooshes if sw_ev["start_f"] < hook_end_f),
        "color_shifts": sum(1 for ct in color_transitions if ct["frame"] < hook_end_f),
        "first_interrupt_s": hook_pi[0]["time_s"] if hook_pi else None,
        "luma_mean": round(float(np.mean(luma_means[:hook_end_f])), 2) if hook_end_f > 0 else 0.0,
    }

    end_win = min(120, frame_idx)
    end_start_f = max(0, frame_idx - end_win)
    end_speeds = [cam_speed[k] for k in range(end_start_f, frame_idx) if k > 0 and k not in cut_set]
    tail_15 = luma_means[max(0, frame_idx - 15):frame_idx]
    pre_tail = luma_means[max(0, frame_idx - 90):max(1, frame_idx - 45)]
    luma_fade_delta = round(float(np.mean(tail_15) - np.mean(pre_tail)), 2) if (tail_15 and pre_tail) else 0.0
    if first_lumas and last_lumas:
        n_seam = min(len(first_lumas), len(last_lumas))
        loop_seam_delta = round(
            float(np.mean([np.abs(first_lumas[idx] - last_lumas[idx]).mean() for idx in range(n_seam)])),
            2,
        )
    else:
        loop_seam_delta = 0.0
    ending_summary = {
        "window_s": round(end_win / 30.0, 2),
        "cam_speed_median": round(float(np.median(end_speeds)), 2) if end_speeds else 0.0,
        "luma_fade_delta": luma_fade_delta,
        "loop_luma_seam_delta": loop_seam_delta,
    }

    return {
        "total_frames_analyzed": frame_idx,
        "summary": {
            "luma_mean_avg": round(float(np.mean(luma_means)), 2),
            "luma_std_avg": round(float(np.mean(luma_stds)), 2),
            "sat_mean_avg": round(float(np.mean(sat_means)), 4),
            "oklab_mean_lch": oklab_mean_lch,
            "glow_ratio_avg": round(float(np.mean(glow_ratios)), 4),
            "glow_ratio_p95": round(float(np.percentile(glow_ratios, 95)), 4),
            "dark_ratio_avg": round(float(np.mean(dark_ratios)), 4),
            "vignette_falloff_pct": round((1.0 - float(np.median(vignette_ratios))) * 100.0, 2),
            "warm_pixel_pct": round(float(np.mean(warm_ratios)) * 100.0, 2),
            "cool_pixel_pct": round(float(np.mean(cool_ratios)) * 100.0, 2),
            "shadow_rgb_mean": shadow_rgb,
            "midtone_rgb_mean": mid_rgb,
            "highlight_rgb_mean": high_rgb,
            "blur_score_hold_median": blur_hold_med,
            "blur_score_swoosh_median": blur_swoosh_med,
            "motion_blur_ratio": motion_blur_ratio,
            "hard_cuts_count": len(cuts),
            "gradual_transitions_count": len(gradual_transitions),
            "white_wipes_count": len(white_wipes),
            "color_transitions_count": len(color_transitions),
            "swooshes_count": len(swooshes),
            "pattern_interrupt_median_s": pi_dist["p50"],
            "pattern_interrupt_p10_s": pi_dist["p10"],
            "pattern_interrupt_p90_s": pi_dist["p90"],
            "interrupts_per_min": round(len(dedup_pi) / max(dur_s / 60.0, 0.1), 2),
            "avg_shot_len_s": shot_dist["mean"],
            "median_shot_len_s": shot_dist["p50"],
            "shot_len_p10_s": shot_dist["p10"],
            "shot_len_p25_s": shot_dist["p25"],
            "shot_len_p75_s": shot_dist["p75"],
            "shot_len_p90_s": shot_dist["p90"],
            "shot_len_iqr_s": round(shot_dist["p75"] - shot_dist["p25"], 3),
            "calm_hold_pct": round(calm_pct, 2),
            "slow_drift_pct": round(drift_pct, 2),
            "fast_swoosh_pct": round(swoosh_pct, 2),
            "cam_speed_px_per_frame_median": round(float(np.median(speeds)), 2) if speeds else 0.0,
            "cam_speed_px_per_frame_p90": round(float(np.percentile(speeds, 90)), 2) if speeds else 0.0,
            "cam_speed_px_per_frame_max": round(float(np.max(speeds)), 2) if speeds else 0.0,
            "cam_inlier_ratio_median": round(float(np.median(cam_inlier_ratios[1:])), 4) if len(cam_inlier_ratios) > 1 else 1.0,
            "cam_accel_median": round(float(np.median(accel_all)), 3) if accel_all else 0.0,
            "cam_jerk_median": round(float(np.median(jerk_all)), 3) if jerk_all else 0.0,
            "cam_jerk_hold_median": round(float(np.median(jerk_hold)), 3) if jerk_hold else 0.0,
            "cam_jerk_swoosh_median": round(float(np.median(jerk_swoosh)), 3) if jerk_swoosh else 0.0,
            "zoom_pct_per_frame_p90": round(float(np.percentile(valid_zoom, 90)), 4) if valid_zoom else 0.0,
            "roll_deg_per_sec_p90": round(float(np.percentile(valid_roll, 90)) * 30.0, 2) if valid_roll else 0.0,
            "top_palette_hex": [{"hex": hx, "hits": cnt} for hx, cnt in top_palette],
        },
        "hook_summary": hook_summary,
        "ending_summary": ending_summary,
        "pacing_curve": pacing_curve,
        "spatial_activity": spatial_activity,
        "pattern_interrupts": dedup_pi,
        "cuts": cuts,
        "gradual_transitions": gradual_transitions,
        "white_wipes": white_wipes,
        "color_transitions": color_transitions,
        "swooshes": swooshes,
        "per_frame": {
            "luma_mean": luma_means,
            "glow_ratio": glow_ratios,
            "sharpness": sharpness_scores,
            "diff_global": diff_global,
            "diff_bands": diff_bands,
            "cam_dx_px": cam_dx,
            "cam_dy_px": cam_dy,
            "cam_speed_px": cam_speed,
            "cam_conf": cam_conf,
            "cam_inlier_ratio": cam_inlier_ratios,
            "zoom_pct_per_frame": zoom_pcts,
            "roll_deg_per_frame": roll_degs,
        },
    }


def _decode_stereo_pcm(audio_path: Path, sr: int = 44100) -> np.ndarray:
    pcm = subprocess.check_output([
        "ffmpeg", "-hide_banner", "-loglevel", "error",
        "-i", str(audio_path),
        "-ac", "2", "-ar", str(sr), "-f", "f32le", "-",
    ])
    raw = np.frombuffer(pcm, dtype=np.float32)
    n_pairs = len(raw) // 2
    return raw[: n_pairs * 2].reshape((n_pairs, 2))


def analyze_speech_alignment(
    transcript_path: Path,
    vis: dict | None,
    duration_s: float,
    fps: int = 30,
) -> tuple[dict, np.ndarray]:
    """Build 30 Hz ground-truth speech mask and clause-onset speech-to-visual anticipation lead metrics."""
    parsed = parse_subtitle_with_cues(transcript_path)
    words = parsed["words"]
    granularity = parsed["timing_granularity"]
    raw_clause_onsets = list(parsed["clause_onsets_s"])

    n_frames = max(1, int(round(duration_s * fps)))
    speech_mask = np.zeros(n_frames, dtype=bool)
    pauses: list[float] = []
    pause_onsets: list[float] = []
    prev_end: float | None = None

    for w in words:
        s0 = float(w["start"])
        s1 = float(w["end"])
        f0 = max(0, min(n_frames - 1, int(math.floor(s0 * fps))))
        f1 = max(f0 + 1, min(n_frames, int(math.ceil(s1 * fps))))
        speech_mask[f0:f1] = True
        if prev_end is not None:
            gap = s0 - prev_end
            if gap >= 0.25:
                pauses.append(round(gap, 3))
                pause_onsets.append(s0)
        prev_end = max(prev_end or 0.0, s1)

    speaking_span_s = max(float(words[-1]["end"]) - float(words[0]["start"]), 1.0) if len(words) >= 2 else max(duration_s, 1.0)
    wpm_overall = round((len(words) / speaking_span_s) * 60.0, 1) if words else 0.0

    # Rolling speaking-rate windows (10s window, 2.5s step; shrinks to 5s on short clips)
    rolling_wpms: list[float] = []
    if len(words) >= 4:
        win_s = 10.0 if speaking_span_s >= 12.0 else max(4.0, speaking_span_s * 0.5)
        step_s = max(1.0, win_s * 0.25)
        t_start = float(words[0]["start"])
        t_end = float(words[-1]["end"])
        cur = t_start
        while cur + win_s <= t_end + 1e-6:
            w_end = cur + win_s
            cnt = sum(1 for w in words if cur <= float(w["start"]) < w_end)
            if cnt > 0:
                rolling_wpms.append((cnt / win_s) * 60.0)
            cur += step_s
    if not rolling_wpms and wpm_overall > 0.0:
        rolling_wpms = [wpm_overall]

    wpm_p10 = round(float(np.percentile(rolling_wpms, 10)), 1) if rolling_wpms else 0.0
    wpm_med = round(float(np.median(rolling_wpms)), 1) if rolling_wpms else 0.0
    wpm_p90 = round(float(np.percentile(rolling_wpms, 90)), 1) if rolling_wpms else 0.0
    wpm_std = round(float(np.std(rolling_wpms)), 1) if len(rolling_wpms) > 1 else 0.0

    merged_onsets: list[float] = []
    for ts in sorted(raw_clause_onsets + pause_onsets):
        if not merged_onsets or (ts - merged_onsets[-1]) >= 0.30:
            merged_onsets.append(ts)

    clause_word_counts: list[int] = []
    if words and merged_onsets:
        bounds = merged_onsets + [float("inf")]
        for idx in range(len(merged_onsets)):
            c_cnt = sum(1 for w in words if bounds[idx] <= float(w["start"]) < bounds[idx + 1])
            if c_cnt > 0:
                clause_word_counts.append(c_cnt)

    leads_f: list[float] = []
    if vis is not None and merged_onsets:
        pi_events = vis.get("pattern_interrupts", [])
        onset_frames = np.array([ts * fps for ts in merged_onsets], dtype=np.float32)
        for ev in pi_events:
            ef = float(ev["frame"])
            diffs = ef - onset_frames
            idx = int(np.argmin(np.abs(diffs)))
            if abs(float(diffs[idx])) <= 15.0:
                leads_f.append(float(diffs[idx]))

    summary = {
        "transcript_file": transcript_path.name,
        "timing_granularity": granularity,
        "word_count": len(words),
        "clause_onset_count": len(merged_onsets),
        "words_per_clause_median": round(float(np.median(clause_word_counts)), 1) if clause_word_counts else 0.0,
        "wpm_overall": wpm_overall,
        "wpm_p10": wpm_p10,
        "wpm_median": wpm_med,
        "wpm_p90": wpm_p90,
        "wpm_std": wpm_std,
        "pause_count": len(pauses),
        "pause_median_s": round(float(np.median(pauses)), 3) if pauses else 0.0,
        "pause_p90_s": round(float(np.percentile(pauses, 90)), 3) if pauses else 0.0,
        "speech_active_pct": round(float(speech_mask.mean()) * 100.0, 2),
        "speech_to_visual_lead_frames_p25": round(float(np.percentile(leads_f, 25)), 2) if leads_f else None,
        "speech_to_visual_lead_frames_median": round(float(np.median(leads_f)), 2) if leads_f else None,
        "speech_to_visual_lead_frames_p75": round(float(np.percentile(leads_f, 75)), 2) if leads_f else None,
    }
    return summary, speech_mask


def analyze_audio(
    video_path: Path,
    vis: dict | None = None,
    speech_mask_override: np.ndarray | None = None,
    stem_dir: Path | None = None,
) -> dict:
    proc = subprocess.run([
        "ffmpeg", "-hide_banner", "-i", str(video_path),
        "-af", "ebur128=peak=true", "-f", "null", "-",
    ], capture_output=True, text=True)
    stderr = proc.stderr

    def grab(pattern: str):
        m = re.search(pattern, stderr)
        return float(m.group(1)) if m else None

    lufs_i = grab(r"Summary:[\s\S]*?I:\s+(-?\d+\.?\d*)\s+LUFS")
    lra = grab(r"Summary:[\s\S]*?LRA:\s+(\d+\.?\d*)\s+LU")
    true_peak = grab(r"True peak:[\s\S]*?Peak:\s+(-?\d+\.?\d*)\s+dBFS")

    sr = 44100
    stereo = _decode_stereo_pcm(video_path, sr=sr)
    step = sr // 30
    n_frames = len(stereo) // step
    if n_frames == 0:
        return {
            "integrated_lufs": lufs_i,
            "loudness_range_lu": lra,
            "true_peak_dbfs": true_peak,
            "rms_db_median": None,
            "rms_db_p95": None,
            "audio_tail_rms_db": None,
            "stereo_phase_correlation_median": 1.0,
            "stereo_width_ratio_median": 0.0,
            "stereo_balance_db_median": 0.0,
            "ducking_lowmid_delta_db": 0.0,
            "voice_bed_contrast_lowmid_db": 0.0,
            "stem_music_ducking_db": None,
            "stem_dialogue_snr_db": None,
            "ducking_source": "empty",
            "transient_count": 0,
            "non_speech_transient_count": 0,
            "transients_per_sec": 0.0,
            "av_sync_best_lag_frames": 0,
            "av_sync_best_lag_ms": 0.0,
            "av_sync_best_corr": 0.0,
            "sample_transients": [],
            "rms_db_30hz": [],
            "peak_30hz": [],
        }

    trimmed_st = stereo[: n_frames * step].reshape((n_frames, step, 2))
    left = trimmed_st[:, :, 0]
    right = trimmed_st[:, :, 1]
    trimmed = 0.5 * (left + right)
    side = 0.5 * (left - right)

    rms = np.sqrt(np.mean(trimmed ** 2, axis=1) + 1e-12)
    rms_l = np.sqrt(np.mean(left ** 2, axis=1) + 1e-12)
    rms_r = np.sqrt(np.mean(right ** 2, axis=1) + 1e-12)
    rms_s = np.sqrt(np.mean(side ** 2, axis=1) + 1e-12)
    db = 20.0 * np.log10(rms)
    peaks = np.max(np.abs(trimmed_st), axis=(1, 2))

    active_audio = db > -50.0
    l_cent = left - np.mean(left, axis=1, keepdims=True)
    r_cent = right - np.mean(right, axis=1, keepdims=True)
    corr_num = np.sum(l_cent * r_cent, axis=1)
    corr_den = np.sqrt(np.sum(l_cent ** 2, axis=1) * np.sum(r_cent ** 2, axis=1)) + 1e-12
    phase_corr = np.clip(corr_num / corr_den, -1.0, 1.0)
    width_ratio = rms_s / np.maximum(rms, 1e-6)
    balance_db = 20.0 * np.log10(np.maximum(rms_r, 1e-6) / np.maximum(rms_l, 1e-6))

    if np.any(active_audio):
        stereo_corr_med = round(float(np.median(phase_corr[active_audio])), 4)
        stereo_width_med = round(float(np.median(width_ratio[active_audio])), 4)
        stereo_bal_med = round(float(np.median(balance_db[active_audio])), 3)
    else:
        stereo_corr_med, stereo_width_med, stereo_bal_med = 1.0, 0.0, 0.0

    tail_frames = min(90, n_frames)
    audio_tail_rms_db = round(float(np.median(db[-tail_frames:])), 2)

    win = np.hanning(step).astype(np.float32)
    win_norm = float(np.sum(win ** 2))
    spec = np.fft.rfft(trimmed * win[None, :], axis=1)
    pwr = (np.abs(spec) ** 2) / max(win_norm * sr, 1.0)
    freqs = np.fft.rfftfreq(step, d=1.0 / sr)

    def band_db(f_lo: float, f_hi: float) -> np.ndarray:
        mask = (freqs >= f_lo) & (freqs < f_hi)
        bp = np.mean(pwr[:, mask], axis=1) if np.any(mask) else np.full(n_frames, 1e-12)
        return 10.0 * np.log10(np.maximum(bp, 1e-12))

    sub_db = band_db(20.0, 120.0)
    low_mid_db = band_db(120.0, 300.0)
    voice_db = band_db(300.0, 3500.0)
    air_db = band_db(3500.0, 12000.0)

    ducking_source = "band_energy"
    vocals_wav = (stem_dir / "vocals.wav") if stem_dir else None
    accomp_wav = (stem_dir / "accompaniment.wav") if stem_dir else None

    if speech_mask_override is not None and len(speech_mask_override) > 0:
        n_m = min(n_frames, len(speech_mask_override))
        voice_active = np.zeros(n_frames, dtype=bool)
        voice_active[:n_m] = speech_mask_override[:n_m]
        ducking_source = "transcript_mask"
    else:
        v_p20 = float(np.percentile(voice_db, 20))
        voice_active = voice_db > (v_p20 + 6.0)
    pause_mask = ~voice_active
    voice_lowmid_med = float(np.median(low_mid_db[voice_active])) if np.any(voice_active) else 0.0
    pause_lowmid_med = float(np.median(low_mid_db[pause_mask])) if np.any(pause_mask) else 0.0
    voice_bed_contrast_db = round(pause_lowmid_med - voice_lowmid_med, 2) if (np.any(voice_active) and np.any(pause_mask)) else 0.0
    ducking_delta_db = voice_bed_contrast_db

    stem_music_ducking_db: float | None = None
    stem_dialogue_snr_db: float | None = None
    if vocals_wav and vocals_wav.exists() and accomp_wav and accomp_wav.exists():
        v_st = _decode_stereo_pcm(vocals_wav, sr=sr)
        a_st = _decode_stereo_pcm(accomp_wav, sr=sr)
        n_st = min(n_frames, len(v_st) // step, len(a_st) // step)
        v_mono = 0.5 * (v_st[: n_st * step, 0] + v_st[: n_st * step, 1]).reshape((n_st, step))
        a_mono = 0.5 * (a_st[: n_st * step, 0] + a_st[: n_st * step, 1]).reshape((n_st, step))
        v_rms_db = 20.0 * np.log10(np.sqrt(np.mean(v_mono ** 2, axis=1) + 1e-12))
        a_rms_db = 20.0 * np.log10(np.sqrt(np.mean(a_mono ** 2, axis=1) + 1e-12))
        stem_va = speech_mask_override[:n_st] if (speech_mask_override is not None and len(speech_mask_override) >= n_st) else (v_rms_db > -42.0)
        stem_pm = ~stem_va
        if np.any(stem_va) and np.any(stem_pm):
            # Sign invariant: negative dB when isolated accompaniment is attenuated under speech
            stem_music_ducking_db = round(float(np.median(a_rms_db[stem_va]) - np.median(a_rms_db[stem_pm])), 2)
            stem_dialogue_snr_db = round(float(np.median(v_rms_db[stem_va]) - np.median(a_rms_db[stem_va])), 2)
        voice_active = np.zeros(n_frames, dtype=bool)
        voice_active[:n_st] = stem_va
        ducking_source = "isolated_stems"

    db_diff = np.diff(db, prepend=db[0])
    sub_rel = sub_db - np.median(sub_db)
    mid_rel = low_mid_db - np.median(low_mid_db)
    air_rel = air_db - np.median(air_db)

    pwr_sum = np.sum(pwr, axis=1) + 1e-12
    spec_centroid = np.sum(pwr * freqs[None, :], axis=1) / pwr_sum
    spec_flatness = np.exp(np.mean(np.log(np.maximum(pwr, 1e-12)), axis=1)) / np.maximum(np.mean(pwr, axis=1), 1e-12)

    transients = []
    last_tr = -10
    for i in range(1, len(db_diff)):
        if db_diff[i] > 6.0 and db[i] > -24.0 and (i - last_tr) >= 4:
            centroid_hz = float(spec_centroid[i])
            flatness = float(spec_flatness[i])
            pan = float((rms_r[i] - rms_l[i]) / max(rms_r[i] + rms_l[i], 1e-6))
            scores = {
                "sub_impact": float(sub_rel[i]),
                "mid_whoosh": float(mid_rel[i]),
                "high_tick_click": float(air_rel[i]),
            }
            sfx_cls = max(scores, key=lambda k: scores[k])
            if sfx_cls == "high_tick_click" and flatness < 0.08 and centroid_hz > 1400.0:
                sfx_cls = "tonal_chime"
            elif sfx_cls == "mid_whoosh" and flatness > 0.25 and centroid_hz > 2000.0:
                sfx_cls = "noisy_swipe"
            transients.append({
                "frame": int(i),
                "time_s": round(i / 30.0, 3),
                "db_jump": round(float(db_diff[i]), 2),
                "db": round(float(db[i]), 2),
                "pan": round(pan, 3),
                "spectral_centroid_hz": round(centroid_hz, 1),
                "spectral_flatness": round(flatness, 4),
                "during_speech": bool(voice_active[i]) if i < len(voice_active) else False,
                "class": sfx_cls,
            })
            last_tr = i

    av_best_lag = 0
    av_best_corr = 0.0
    if vis is not None:
        n_common = min(vis["total_frames_analyzed"], n_frames)
        aud_vec = np.zeros(n_common, dtype=np.float32)
        for tr in transients:
            if tr["frame"] < n_common:
                aud_vec[tr["frame"]] = max(1.0, tr["db_jump"] / 6.0)
        dg = np.array(vis["per_frame"]["diff_global"][:n_common], dtype=np.float32)
        sp = np.array(vis["per_frame"]["cam_speed_px"][:n_common], dtype=np.float32)
        dg_p90 = float(np.percentile(dg, 90)) if len(dg) else 10.0
        vis_vec = ((dg > dg_p90) | (sp > 10.0)).astype(np.float32)
        denom = max(float(np.linalg.norm(aud_vec) * np.linalg.norm(vis_vec)), 1e-6)
        best_c = -1.0
        for lag in range(-6, 7):
            if lag < 0:
                c = float(np.dot(aud_vec[: n_common + lag], vis_vec[-lag:])) / denom
            elif lag > 0:
                c = float(np.dot(aud_vec[lag:], vis_vec[: n_common - lag])) / denom
            else:
                c = float(np.dot(aud_vec, vis_vec)) / denom
            if c > best_c:
                best_c = c
                av_best_lag = lag
                av_best_corr = round(c, 4)

    dur_s = n_frames / 30.0
    return {
        "integrated_lufs": lufs_i,
        "loudness_range_lu": lra,
        "true_peak_dbfs": true_peak,
        "rms_db_median": round(float(np.median(db)), 2),
        "rms_db_p95": round(float(np.percentile(db, 95)), 2),
        "audio_tail_rms_db": audio_tail_rms_db,
        "stereo_phase_correlation_median": stereo_corr_med,
        "stereo_width_ratio_median": stereo_width_med,
        "stereo_balance_db_median": stereo_bal_med,
        "ducking_lowmid_delta_db": ducking_delta_db,
        "voice_bed_contrast_lowmid_db": voice_bed_contrast_db,
        "stem_music_ducking_db": stem_music_ducking_db,
        "stem_dialogue_snr_db": stem_dialogue_snr_db,
        "ducking_source": ducking_source,
        "transient_count": len(transients),
        "non_speech_transient_count": sum(1 for tr in transients if not tr["during_speech"]),
        "transients_per_sec": round(len(transients) / max(dur_s, 1.0), 3),
        "av_sync_best_lag_frames": av_best_lag,
        "av_sync_best_lag_ms": round(av_best_lag * (1000.0 / 30.0), 1),
        "av_sync_best_corr": av_best_corr,
        "sample_transients": transients[:40],
        "rms_db_30hz": [round(float(x), 2) for x in db],
        "peak_30hz": [round(float(x), 4) for x in peaks],
    }


def has_audio_stream(video_path: Path) -> bool:
    raw = subprocess.check_output([
        "ffprobe", "-v", "quiet", "-print_format", "json",
        "-show_streams", "-select_streams", "a", str(video_path),
    ])
    info = json.loads(raw)
    return bool(info.get("streams"))


def _parse_range_pair(raw: object) -> tuple[float, float] | None:
    if isinstance(raw, (list, tuple)) and len(raw) == 2:
        return (float(raw[0]), float(raw[1]))
    return None


def _metric_percentiles(values: list[float]) -> dict[str, float | int] | None:
    clean = [float(v) for v in values if v is not None and math.isfinite(float(v))]
    if not clean:
        return None
    arr = np.array(clean, dtype=np.float64)
    return {
        "n": len(clean),
        "min": round(float(np.min(arr)), 3),
        "p10": round(float(np.percentile(arr, 10)), 3),
        "p25": round(float(np.percentile(arr, 25)), 3),
        "median": round(float(np.median(arr)), 3),
        "p75": round(float(np.percentile(arr, 75)), 3),
        "p90": round(float(np.percentile(arr, 90)), 3),
        "max": round(float(np.max(arr)), 3),
    }


def _gcd_aspect(w: int, h: int) -> str:
    if w <= 0 or h <= 0:
        return "9:16"
    g = math.gcd(w, h)
    return f"{w // g}:{h // g}"


def _recommend_audio_corridor(lufs_stats: dict | None, tp_stats: dict | None) -> dict:
    if not lufs_stats:
        return {
            "loudness_profile": "social_youtube",
            "custom_loudness": None,
        }
    med_lufs = float(lufs_stats["median"])
    p10_lufs = float(lufs_stats["p10"])
    p90_lufs = float(lufs_stats["p90"])
    tp_max = float(tp_stats["p90"]) if tp_stats else -1.0

    # Match a canonical named loudness preset if the corpus median sits cleanly inside its corridor.
    for preset_name in ("social_youtube", "broadcast_ebu_r128", "broadcast_atsc_a85", "netflix"):
        spec = NAMED_LOUDNESS_PROFILES[preset_name]
        if spec.min_lufs <= med_lufs <= spec.max_lufs and tp_max <= spec.max_true_peak_db + 0.5:
            return {
                "loudness_profile": preset_name,
                "custom_loudness": None,
            }

    target = round(max(-60.0, min(-5.0, med_lufs)), 1)
    lo = round(max(-70.0, min(target - 1.5, p10_lufs - 1.0)), 1)
    hi = round(min(0.0, max(target + 1.5, p90_lufs + 1.0)), 1)
    tp_ceiling = round(max(-6.0, min(-0.5, min(-1.0, tp_max + 0.5))), 1)
    return {
        "loudness_profile": "custom",
        "custom_loudness": {
            "name": "calibrated_corpus_corridor",
            "target_lufs": target,
            "min_lufs": lo,
            "max_lufs": hi,
            "max_true_peak_db": tp_ceiling,
        },
    }


def summarize_corpus_calibration(manifest: dict) -> dict:
    """Aggregate P10-P90 corridor distributions, cross-video Oklab diversity, and an ADR-0002 Brand contract draft."""
    brand_label = str(manifest.get("brand") or "studio-default")
    raw_samples = manifest.get("samples", {})
    samples = list(raw_samples.values()) if isinstance(raw_samples, dict) else []
    n_samples = len(samples)

    if n_samples >= 5:
        confidence = "high"
    elif n_samples >= 3:
        confidence = "medium"
    else:
        confidence = "low"

    warnings: list[str] = []
    if n_samples < 5:
        warnings.append(
            f"Only {n_samples} reference sample(s) analyzed; calibrate against 5-10 varied videos for stable P10-P90 corridors."
        )

    # Format consensus
    fmt_counts: dict[tuple[int, int, int], int] = {}
    for s in samples:
        w = int(s.get("width", 0) or 0)
        h = int(s.get("height", 0) or 0)
        fps = int(round(float(s.get("fps", 30) or 30)))
        if w > 0 and h > 0:
            fmt_counts[(w, h, fps)] = fmt_counts.get((w, h, fps), 0) + 1
    if fmt_counts:
        (dom_w, dom_h, dom_fps), dom_cnt = max(fmt_counts.items(), key=lambda kv: kv[1])
        fmt_consistency = round((dom_cnt / max(n_samples, 1)) * 100.0, 1)
    else:
        dom_w, dom_h, dom_fps, fmt_consistency = 1080, 1920, 30, 0.0
    dom_aspect = _gcd_aspect(dom_w, dom_h)

    # Provenance coverage
    n_transcript = sum(1 for s in samples if isinstance(s.get("speech_summary"), dict))
    n_stems = sum(1 for s in samples if (s.get("provenance") or {}).get("stem_separated") == "measured")
    n_ocr = sum(1 for s in samples if (s.get("provenance") or {}).get("ocr_masked") == "measured")
    if n_samples > 0 and n_transcript == 0:
        warnings.append(
            "No sidecar .vtt/.srt transcripts found; WPM corridor and speech-to-visual lead are unmeasured (supply transcripts to calibrate pacing.wpm_range accurately)."
        )

    def _collect(section: str, key: str) -> list[float]:
        out: list[float] = []
        for s in samples:
            sec = s.get(section)
            if isinstance(sec, dict) and sec.get(key) is not None:
                out.append(float(sec[key]))
        return out

    audio_dist = {
        "integrated_lufs": _metric_percentiles(_collect("audio_summary", "integrated_lufs")),
        "loudness_range_lu": _metric_percentiles(_collect("audio_summary", "loudness_range_lu")),
        "true_peak_dbfs": _metric_percentiles(_collect("audio_summary", "true_peak_dbfs")),
        "stereo_phase_correlation_median": _metric_percentiles(_collect("audio_summary", "stereo_phase_correlation_median")),
        "ducking_lowmid_delta_db": _metric_percentiles(_collect("audio_summary", "ducking_lowmid_delta_db")),
        "transients_per_sec": _metric_percentiles(_collect("audio_summary", "transients_per_sec")),
        "av_sync_best_lag_frames": _metric_percentiles(_collect("audio_summary", "av_sync_best_lag_frames")),
    }
    speech_dist = {
        "wpm_overall": _metric_percentiles(_collect("speech_summary", "wpm_overall")),
        "wpm_p10": _metric_percentiles(_collect("speech_summary", "wpm_p10")),
        "wpm_p90": _metric_percentiles(_collect("speech_summary", "wpm_p90")),
        "words_per_clause_median": _metric_percentiles(_collect("speech_summary", "words_per_clause_median")),
        "pause_median_s": _metric_percentiles(_collect("speech_summary", "pause_median_s")),
        "speech_active_pct": _metric_percentiles(_collect("speech_summary", "speech_active_pct")),
        "speech_to_visual_lead_frames_median": _metric_percentiles(_collect("speech_summary", "speech_to_visual_lead_frames_median")),
    }
    rhythm_dist = {
        "duration_s": _metric_percentiles([float(s["duration_s"]) for s in samples if s.get("duration_s") is not None]),
        "pattern_interrupt_median_s": _metric_percentiles(_collect("visual_summary", "pattern_interrupt_median_s")),
        "interrupts_per_min": _metric_percentiles(_collect("visual_summary", "interrupts_per_min")),
        "median_shot_len_s": _metric_percentiles(_collect("visual_summary", "median_shot_len_s")),
        "shot_len_iqr_s": _metric_percentiles(_collect("visual_summary", "shot_len_iqr_s")),
        "hard_cuts_count": _metric_percentiles(_collect("visual_summary", "hard_cuts_count")),
        "gradual_transitions_count": _metric_percentiles(_collect("visual_summary", "gradual_transitions_count")),
        "calm_hold_pct": _metric_percentiles(_collect("visual_summary", "calm_hold_pct")),
        "slow_drift_pct": _metric_percentiles(_collect("visual_summary", "slow_drift_pct")),
        "fast_swoosh_pct": _metric_percentiles(_collect("visual_summary", "fast_swoosh_pct")),
        "cam_speed_px_per_frame_median": _metric_percentiles(_collect("visual_summary", "cam_speed_px_per_frame_median")),
        "cam_jerk_hold_median": _metric_percentiles(_collect("visual_summary", "cam_jerk_hold_median")),
        "hook_first_interrupt_s": _metric_percentiles(_collect("hook_summary", "first_interrupt_s")),
    }
    spatial_dist = {
        "top_0_25_pct": _metric_percentiles(_collect("spatial_activity", "top_0_25_pct")),
        "upper_mid_25_50_pct": _metric_percentiles(_collect("spatial_activity", "upper_mid_25_50_pct")),
        "lower_mid_50_75_pct": _metric_percentiles(_collect("spatial_activity", "lower_mid_50_75_pct")),
        "bottom_75_100_pct": _metric_percentiles(_collect("spatial_activity", "bottom_75_100_pct")),
        "center_focus_pct": _metric_percentiles(_collect("spatial_activity", "center_focus_pct")),
    }

    # Corpus-level 4-quartile pacing arc
    quartile_labels = ("Q1_opening", "Q2_rising", "Q3_escalation", "Q4_climax_outro")
    corpus_quartiles: list[dict] = []
    for q_label in quartile_labels:
        q_ipms: list[float] = []
        q_cam: list[float] = []
        q_calm: list[float] = []
        for s in samples:
            pc = s.get("pacing_curve")
            if isinstance(pc, dict):
                for q in pc.get("quartiles", []):
                    if isinstance(q, dict) and q.get("quartile") == q_label:
                        if q.get("interrupts_per_min") is not None:
                            q_ipms.append(float(q["interrupts_per_min"]))
                        if q.get("cam_speed_median") is not None:
                            q_cam.append(float(q["cam_speed_median"]))
                        if q.get("calm_hold_pct") is not None:
                            q_calm.append(float(q["calm_hold_pct"]))
        if q_ipms:
            corpus_quartiles.append({
                "quartile": q_label,
                "interrupts_per_min_median": round(float(np.median(q_ipms)), 2),
                "cam_speed_median": round(float(np.median(q_cam)), 2) if q_cam else 0.0,
                "calm_hold_pct_median": round(float(np.median(q_calm)), 1) if q_calm else 0.0,
            })

    # Cross-video Oklab visual diversity (used to calibrate variety.min_oklab_delta_e, NOT to lock a palette)
    dom_hexes: list[tuple[str, str]] = []
    for s in samples:
        vs = s.get("visual_summary") or {}
        pal = vs.get("top_palette_hex") or []
        if pal and isinstance(pal[0], dict) and isinstance(pal[0].get("hex"), str):
            dom_hexes.append((str(s.get("slug", "")), pal[0]["hex"]))
    pairwise_des: list[float] = []
    for i in range(len(dom_hexes)):
        for j in range(i + 1, len(dom_hexes)):
            try:
                pairwise_des.append(oklab_distance(dom_hexes[i][1], dom_hexes[j][1]))
            except ValueError:
                continue
    oklab_stats = _metric_percentiles(pairwise_des)
    if oklab_stats is None:
        diversity_assessment = "insufficient_samples"
        rec_min_de = 0.12
    else:
        med_de = float(oklab_stats["median"])
        if med_de >= 0.22:
            diversity_assessment = "high_variety"
            rec_min_de = 0.14
        elif med_de >= 0.12:
            diversity_assessment = "moderate_variety"
            rec_min_de = 0.12
        else:
            diversity_assessment = "uniform_warning"
            rec_min_de = 0.12
            warnings.append(
                f"Reference corpus shows low cross-video color diversity (median Oklab Delta E = {med_de:.3f}); keep Visual Ledger min_oklab_delta_e >= 0.12 to avoid repetitive episodes."
            )

    # Build ADR-0002-compliant machine-enforced brand.json corridor suggestion
    audio_rec = _recommend_audio_corridor(audio_dist["integrated_lufs"], audio_dist["true_peak_dbfs"])
    lead_stat = speech_dist["speech_to_visual_lead_frames_median"] or audio_dist["av_sync_best_lag_frames"]
    rec_vis_lead = int(round(max(-12.0, min(0.0, float(lead_stat["median"]))))) if lead_stat else -3
    av_lag_stat = audio_dist["av_sync_best_lag_frames"]
    rec_prelap = round(max(-12.0, min(0.0, float(av_lag_stat["median"]))), 1) if av_lag_stat else -3.5

    if speech_dist["wpm_p10"] and speech_dist["wpm_p90"]:
        wpm_lo = round(max(60.0, min(300.0, float(speech_dist["wpm_p10"]["median"]) - 10.0)), 1)
        wpm_hi = round(max(wpm_lo + 25.0, min(350.0, float(speech_dist["wpm_p90"]["median"]) + 10.0)), 1)
    elif speech_dist["wpm_overall"]:
        wpm_lo = round(max(60.0, min(300.0, float(speech_dist["wpm_overall"]["p10"]) - 10.0)), 1)
        wpm_hi = round(max(wpm_lo + 25.0, min(350.0, float(speech_dist["wpm_overall"]["p90"]) + 10.0)), 1)
    else:
        wpm_lo, wpm_hi = 135.0, 205.0

    corridor_suggestion = {
        "format": {
            "aspect_ratio": dom_aspect,
            "width": dom_w,
            "height": dom_h,
            "fps": dom_fps,
        },
        "audio": {
            **audio_rec,
            "visual_lead_f": rec_vis_lead,
            "audio_prelap_f": rec_prelap,
        },
        "pacing": {
            "wpm_range": [wpm_lo, wpm_hi],
            "subtitle_mode": "kinetic_short" if dom_h > dom_w else "broadcast_standard",
        },
        "variety": {
            "ledger_enabled": True,
            "ledger_file": "visual_ledger.jsonl",
            "window_episodes": 5,
            "recency_decay": 0.75,
            "min_oklab_delta_e": rec_min_de,
            "max_window_similarity": 0.70,
            "max_facet_repeats": 2,
        },
    }

    # Self-verify that the suggested corridor passes the strict closed-world Brand schema.
    probe_slug = brand_label if re.match(r"^[a-z0-9][a-z0-9_-]*$", brand_label) else "calibrated-brand"
    validate_brand_manifest({
        "schema_version": BRAND_SCHEMA_VERSION,
        "brand_id": probe_slug,
        "display_name": probe_slug.replace("-", " ").title(),
        **corridor_suggestion,
        "editorial": {
            "audience": "Target audience verified via Layer 3 review.",
            "voice": "Editorial voice verified via Layer 3 review.",
            "anti_slop_rules": ["Replace with channel anti-slop guardrails."],
        },
    })

    return {
        "telemetry_version": TELEMETRY_VERSION,
        "brand": brand_label,
        "sample_count": n_samples,
        "confidence": confidence,
        "provenance_coverage": {
            "transcript_samples": n_transcript,
            "transcript_coverage_pct": round((n_transcript / max(n_samples, 1)) * 100.0, 1) if n_samples else 0.0,
            "stem_samples": n_stems,
            "ocr_masked_samples": n_ocr,
        },
        "format_consensus": {
            "aspect_ratio": dom_aspect,
            "width": dom_w,
            "height": dom_h,
            "fps": dom_fps,
            "consistency_pct": fmt_consistency,
        },
        "distributions": {
            "audio": audio_dist,
            "speech": speech_dist,
            "rhythm_and_camera": rhythm_dist,
            "spatial_activity": spatial_dist,
        },
        "corpus_pacing_curve": corpus_quartiles,
        "visual_diversity": {
            "dominant_hex_samples": [{"slug": sl, "dominant_hex": hx} for sl, hx in dom_hexes],
            "pairwise_oklab_delta_e": oklab_stats,
            "diversity_assessment": diversity_assessment,
            "recommended_min_oklab_delta_e": rec_min_de,
        },
        "brand_json_corridor_suggestion": corridor_suggestion,
        "layer3_semantic_checklist": [
            "Inspect sheets/ contact sheets + transcripts across all samples to articulate editorial.audience and editorial.voice.",
            "List 3-5 concrete editorial.anti_slop_rules observed as things the reference channel never does.",
            "Separate elements present in EVERY reference video (candidate Show Package elements: watermark, tail sting, base typography) from elements that change every episode (keep free in Episode Blueprint).",
            "Keep creative visual worlds and directing prose in DIRECTING.md rather than brand.json per ADR-0002.",
        ],
        "warnings": warnings,
    }


def render_calibration_brief_markdown(summary: dict) -> str:
    """Render a standalone Markdown calibration brief combining quantitative corridors and Layer 3 review prompts."""
    lines: list[str] = [
        f"# Reference Telemetry Calibration Brief (`{summary['brand']}`)",
        "",
        f"- **Telemetry version:** `{summary['telemetry_version']}`",
        f"- **Samples analyzed:** `{summary['sample_count']}` (statistical confidence: **{summary['confidence']}**)",
        f"- **Transcript coverage:** `{summary['provenance_coverage']['transcript_samples']}/{summary['sample_count']}` "
        f"({summary['provenance_coverage']['transcript_coverage_pct']}%)",
        f"- **Dominant format:** `{summary['format_consensus']['width']}x{summary['format_consensus']['height']}` "
        f"(`{summary['format_consensus']['aspect_ratio']}`) @ `{summary['format_consensus']['fps']} fps` "
        f"({summary['format_consensus']['consistency_pct']}% match)",
        "",
    ]

    if summary.get("warnings"):
        lines.append("## Warnings")
        lines.append("")
        for w in summary["warnings"]:
            lines.append(f"- {w}")
        lines.append("")

    def _append_dist_table(title: str, mapping: dict[str, dict | None]) -> None:
        rows = [(k, v) for k, v in mapping.items() if isinstance(v, dict)]
        if not rows:
            return
        lines.append(f"## {title}")
        lines.append("")
        lines.append("| Metric | n | P10 | Median | P90 |")
        lines.append("| --- | ---: | ---: | ---: | ---: |")
        for key, st in rows:
            lines.append(f"| `{key}` | {st['n']} | {st['p10']} | **{st['median']}** | {st['p90']} |")
        lines.append("")

    dists = summary["distributions"]
    _append_dist_table("Layer 1 — Audio Mastering Corridor (BS.1770 / EBU R128)", dists["audio"])
    _append_dist_table("Layer 2 — Speech & Prosody Corridor", dists["speech"])
    _append_dist_table("Layer 1 — Editorial Rhythm & Camera Kinematics", dists["rhythm_and_camera"])
    _append_dist_table("Spatial Activity Distribution (4 Vertical Canvas Bands)", dists["spatial_activity"])

    if summary.get("corpus_pacing_curve"):
        lines.append("## 4-Quartile Temporal Pacing Curve")
        lines.append("")
        lines.append("| Quartile | Interrupts/min (Median) | Cam Speed px/f (Median) | Calm Hold % (Median) |")
        lines.append("| --- | ---: | ---: | ---: |")
        for q in summary["corpus_pacing_curve"]:
            lines.append(
                f"| `{q['quartile']}` | {q['interrupts_per_min_median']} | "
                f"{q['cam_speed_median']} | {q['calm_hold_pct_median']}% |"
            )
        lines.append("")

    vd = summary["visual_diversity"]
    lines.append("## Cross-Video Oklab Visual Diversity (Anti-Generic Calibration)")
    lines.append("")
    lines.append(f"- **Assessment:** `{vd['diversity_assessment']}`")
    lines.append(f"- **Recommended `variety.min_oklab_delta_e`:** `{vd['recommended_min_oklab_delta_e']}`")
    if isinstance(vd.get("pairwise_oklab_delta_e"), dict):
        st = vd["pairwise_oklab_delta_e"]
        lines.append(
            f"- **Pairwise dominant-color Delta E_OK:** min `{st['min']}`, median `{st['median']}`, max `{st['max']}` "
            f"across `{st['n']}` sample pair(s)."
        )
    lines.append("")

    lines.append("## Ready-to-Review `brand.json` Corridor Draft")
    lines.append("")
    lines.append("```json")
    lines.append(json.dumps(summary["brand_json_corridor_suggestion"], indent=2, ensure_ascii=False))
    lines.append("```")
    lines.append("")

    lines.append("## Layer 3 — Semantic & Editorial Review Worksheet")
    lines.append("")
    for item in summary["layer3_semantic_checklist"]:
        lines.append(f"- [ ] {item}")
    lines.append("")
    return "\n".join(lines)


def telemetry_guardrails_from_brand(
    brand: BrandGuardrails | str | None,
    *,
    repo_root: Path = REPO_ROOT,
    overrides: dict | None = None,
) -> tuple[BrandGuardrails, dict]:
    """Derive declarative telemetry audio/AV guardrails from a registered Brand and overlay optional overrides."""
    resolved = resolve_brand(brand, repo_root=repo_root)
    merged: dict = {}
    if not resolved.is_neutral_default:
        loudness = resolve_loudness_spec(resolved)
        merged["lufs_target"] = loudness.target_lufs
        merged["lufs_hard_range"] = [loudness.min_lufs, loudness.max_lufs]
        merged["true_peak_hard_ceiling_dbfs"] = loudness.max_true_peak_db
        merged["true_peak_ceiling_dbfs"] = loudness.max_true_peak_db
        merged["av_prelap_frames"] = resolved.audio_prelap_f
    if isinstance(overrides, dict):
        merged.update(overrides)
    return resolved, merged


def evaluate_gate(
    visual_summary: dict,
    audio_summary: dict | None,
    guardrails: dict | None = None,
    allow_no_audio: bool = False,
    *,
    brand: BrandGuardrails | str | None = None,
    repo_root: Path = REPO_ROOT,
) -> dict:
    resolved_brand, cfg = telemetry_guardrails_from_brand(
        brand,
        repo_root=repo_root,
        overrides=guardrails if isinstance(guardrails, dict) else None,
    )

    hold_jerk_max = float(cfg.get("hold_jerk_max_px_per_f2", 0.05))
    pi_bounds = _parse_range_pair(cfg.get("pattern_interrupt_range_s"))
    luma_bounds = _parse_range_pair(cfg.get("luma_mean_range"))
    sat_bounds = _parse_range_pair(cfg.get("sat_mean_range"))
    vig_bounds = _parse_range_pair(cfg.get("vignette_falloff_range_pct"))

    lufs_target_raw = cfg.get("lufs_target")
    lufs_target = float(lufs_target_raw) if lufs_target_raw is not None else None
    lufs_hard_override = _parse_range_pair(cfg.get("lufs_hard_range"))
    tp_hard_raw = cfg.get("true_peak_hard_ceiling_dbfs")
    tp_hard = float(tp_hard_raw) if tp_hard_raw is not None else -1.0
    tp_target_raw = cfg.get("true_peak_ceiling_dbfs")
    tp_target = float(tp_target_raw) if tp_target_raw is not None else tp_hard
    duck_target_raw = cfg.get("ducking_lowmid_target_db")
    duck_target = float(duck_target_raw) if duck_target_raw is not None else None
    stem_duck_bounds = _parse_range_pair(cfg.get("stem_ducking_range_db"))
    av_prelap_raw = cfg.get("av_prelap_frames")
    av_prelap_target = float(av_prelap_raw) if av_prelap_raw is not None else None

    hard_failures: list[dict] = []
    advisories: list[dict] = []
    metrics: dict[str, object] = {}

    def check_hard(metric: str, actual: float | None, ok: bool, expected: str) -> None:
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

    def check_warn(metric: str, actual: float | None, ok: bool, expected: str) -> None:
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

    jerk_hold = visual_summary.get("cam_jerk_hold_median")
    if jerk_hold is not None:
        check_hard("cam_jerk_hold_median", float(jerk_hold), float(jerk_hold) <= hold_jerk_max, f"<= {hold_jerk_max:.2f}")

    luma = visual_summary.get("luma_mean_avg")
    if luma is not None:
        if luma_bounds is not None:
            check_warn("luma_mean_avg", float(luma), luma_bounds[0] <= float(luma) <= luma_bounds[1], f"[{luma_bounds[0]:.1f}, {luma_bounds[1]:.1f}]")
        else:
            metrics["luma_mean_avg"] = float(luma)

    sat = visual_summary.get("sat_mean_avg")
    if sat is not None:
        if sat_bounds is not None:
            check_warn("sat_mean_avg", float(sat), sat_bounds[0] <= float(sat) <= sat_bounds[1], f"[{sat_bounds[0]:.3f}, {sat_bounds[1]:.3f}]")
        else:
            metrics["sat_mean_avg"] = float(sat)

    vig = visual_summary.get("vignette_falloff_pct")
    if vig is not None:
        if vig_bounds is not None:
            check_warn("vignette_falloff_pct", float(vig), vig_bounds[0] <= float(vig) <= vig_bounds[1], f"[{vig_bounds[0]:.1f}, {vig_bounds[1]:.1f}]")
        else:
            metrics["vignette_falloff_pct"] = float(vig)

    pi_med = visual_summary.get("pattern_interrupt_median_s")
    if pi_med is not None:
        if pi_bounds is not None:
            check_warn("pattern_interrupt_median_s", float(pi_med), pi_bounds[0] <= float(pi_med) <= pi_bounds[1], f"[{pi_bounds[0]:.2f}, {pi_bounds[1]:.2f}]")
        else:
            metrics["pattern_interrupt_median_s"] = float(pi_med)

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
                s_lo, s_hi = stem_duck_bounds
                check_warn("stem_music_ducking_db", sdv, s_lo <= sdv <= s_hi, f"[{s_lo:.1f}, {s_hi:.1f}] dB")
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


def run_self_test() -> int:
    import tempfile

    assert (REPO_ROOT / "studio" / "pipeline").is_dir(), f"unexpected REPO_ROOT: {REPO_ROOT}"

    ideal_vis = {
        "luma_mean_avg": 90.0,
        "sat_mean_avg": 0.55,
        "vignette_falloff_pct": 14.0,
        "pattern_interrupt_median_s": 2.0,
        "cam_jerk_hold_median": 0.03,
    }
    ideal_aud = {
        "integrated_lufs": -18.0,
        "true_peak_dbfs": -1.6,
        "ducking_lowmid_delta_db": -18.0,
        "av_sync_best_lag_frames": -3,
    }

    # Neutral fallback (no declarative guardrails) enforces technical safety checks without style advisories
    r_neutral = evaluate_gate(ideal_vis, ideal_aud, guardrails=None)
    assert r_neutral["status"] == "PASS" and not r_neutral["hard_failures"] and not r_neutral["advisories"], r_neutral

    sample_guardrails = {
        "hold_jerk_max_px_per_f2": 0.05,
        "pattern_interrupt_range_s": [1.4, 2.6],
        "luma_mean_range": [70.0, 120.0],
        "sat_mean_range": [0.45, 0.70],
        "vignette_falloff_range_pct": [10.0, 20.0],
        "lufs_target": -18.0,
        "true_peak_ceiling_dbfs": -1.5,
        "ducking_lowmid_target_db": -18.0,
        "stem_ducking_range_db": [-24.0, -4.0],
        "av_prelap_frames": -3.0,
        "stereo_phase_correlation_hard_min": -0.2,
        "stereo_phase_correlation_target_min": 0.2,
        "stereo_balance_max_abs_db": 2.5,
    }

    r_pass = evaluate_gate(ideal_vis, ideal_aud, sample_guardrails)
    assert r_pass["status"] == "PASS" and not r_pass["hard_failures"] and not r_pass["advisories"], r_pass

    bad_jerk = {**ideal_vis, "cam_jerk_hold_median": 0.09}
    r_jerk = evaluate_gate(bad_jerk, ideal_aud, sample_guardrails)
    assert r_jerk["status"] == "FAIL" and any(
        f["metric"] == "cam_jerk_hold_median" and f["rule"] == "cam_jerk_hold_median" and f.get("detail")
        for f in r_jerk["hard_failures"]
    )

    # Social (-14 LUFS) and Netflix (-27 LUFS / -2.0 dBTP) targets must derive hard corridors dynamically (never hardcoded -21..-16)
    r_social = evaluate_gate(
        ideal_vis,
        {**ideal_aud, "integrated_lufs": -14.0, "true_peak_dbfs": -1.2},
        {"lufs_target": -14.0, "true_peak_ceiling_dbfs": -1.0},
    )
    assert r_social["status"] == "PASS", r_social
    r_netflix_tp = evaluate_gate(
        ideal_vis,
        {**ideal_aud, "integrated_lufs": -27.0, "true_peak_dbfs": -1.4},
        {"lufs_target": -27.0, "lufs_hard_range": [-29.0, -25.0], "true_peak_hard_ceiling_dbfs": -2.0},
    )
    assert r_netflix_tp["status"] == "FAIL" and any(f["rule"] == "true_peak_dbfs" for f in r_netflix_tp["hard_failures"]), r_netflix_tp

    bad_peak = {**ideal_aud, "true_peak_dbfs": -0.2}
    r_peak = evaluate_gate(ideal_vis, bad_peak, sample_guardrails)
    assert r_peak["status"] == "FAIL" and any(f["metric"] == "true_peak_dbfs" for f in r_peak["hard_failures"])

    daylight_vis = {**ideal_vis, "vignette_falloff_pct": 6.0}
    r_warn = evaluate_gate(daylight_vis, ideal_aud, sample_guardrails)
    assert r_warn["status"] == "WARN" and not r_warn["hard_failures"] and len(r_warn["advisories"]) == 1, r_warn

    r_no_aud_fail = evaluate_gate(ideal_vis, None, sample_guardrails, allow_no_audio=False)
    assert r_no_aud_fail["status"] == "FAIL" and any(f["metric"] == "missing_audio_stream" for f in r_no_aud_fail["hard_failures"])

    r_no_aud_ok = evaluate_gate(ideal_vis, None, sample_guardrails, allow_no_audio=True)
    assert r_no_aud_ok["status"] == "PASS" and not r_no_aud_ok["hard_failures"], r_no_aud_ok

    silent_muxed = {"integrated_lufs": None, "true_peak_dbfs": None, "ducking_lowmid_delta_db": 0.0, "av_sync_best_lag_frames": 0}
    r_silent_mux = evaluate_gate(ideal_vis, silent_muxed, sample_guardrails, allow_no_audio=False)
    assert r_silent_mux["status"] == "FAIL" and any(f["metric"] == "integrated_lufs" for f in r_silent_mux["hard_failures"]), r_silent_mux

    bad_phase = {**ideal_aud, "stereo_phase_correlation_median": -0.45}
    r_phase = evaluate_gate(ideal_vis, bad_phase, sample_guardrails)
    assert r_phase["status"] == "FAIL" and any(f["metric"] == "stereo_phase_correlation_median" for f in r_phase["hard_failures"]), r_phase

    stem_ok = {**ideal_aud, "stem_music_ducking_db": -9.5}
    r_stem_ok = evaluate_gate(ideal_vis, stem_ok, sample_guardrails)
    assert r_stem_ok["status"] == "PASS", r_stem_ok
    stem_bad = {**ideal_aud, "stem_music_ducking_db": 9.5}
    r_stem_bad = evaluate_gate(ideal_vis, stem_bad, sample_guardrails)
    assert r_stem_bad["status"] == "WARN" and any(a["metric"] == "stem_music_ducking_db" for a in r_stem_bad["advisories"]), r_stem_bad

    ok_wb = rgb_to_oklab(np.array([[0.0, 0.0, 0.0], [255.0, 255.0, 255.0]], dtype=np.float32))
    assert abs(float(ok_wb[0, 0])) < 1e-4 and abs(float(ok_wb[1, 0]) - 1.0) < 1e-3, ok_wb

    rng = np.random.default_rng(42)
    bg = rng.normal(128.0, 35.0, size=(320, 180)).astype(np.float32)
    bg_shifted = np.roll(np.roll(bg, 4, axis=1), -3, axis=0)
    prev_f = bg.copy()
    curr_f = bg_shifted.copy()
    prev_f[120:190, 50:130] = 240.0
    curr_f[120:190, 25:105] = 240.0
    p_dx, p_dy, _p_conf, p_inlier = estimate_camera_motion_patch_vote(prev_f, curr_f)
    assert abs(p_dx - (-4.0)) < 0.75 and abs(p_dy - 3.0) < 0.75 and p_inlier >= 0.65, (p_dx, p_dy, p_inlier)

    bg_whip = np.roll(np.roll(bg, 24, axis=1), -18, axis=0)
    w_dx, w_dy, _wz, _wr, _wc, w_inlier = estimate_camera_motion_4dof(bg, bg_whip)
    assert abs(w_dx - (-24.0)) < 1.0 and abs(w_dy - 18.0) < 1.0 and w_inlier >= 0.75, (w_dx, w_dy, w_inlier)

    with tempfile.TemporaryDirectory() as td:
        vtt_p = Path(td) / "clip.en.vtt"
        vtt_p.write_text(
            "WEBVTT\n\n"
            "00:00:00.500 --> 00:00:01.500\nWhy Canada is\nmostly empty\n\n"
            "00:00:01.500 --> 00:00:01.510\nmostly empty\n\n"
            "00:00:02.100 --> 00:00:03.100\nmostly empty\nLook at this map\n",
            encoding="utf-8",
        )
        (Path(td) / "clip.info.json").write_text('{"title": "not a transcript"}', encoding="utf-8")
        fake_mp4 = Path(td) / "clip.mp4"
        fake_mp4.write_bytes(b"")
        assert _find_sidecar_transcript(fake_mp4) == vtt_p, _find_sidecar_transcript(fake_mp4)
        fake_vis = {"pattern_interrupts": [{"frame": 12, "time_s": 0.4, "type": "swoosh"}]}
        sp_sum, sp_mask = analyze_speech_alignment(vtt_p, fake_vis, duration_s=4.0, fps=30)
        assert sp_sum["word_count"] == 9 and sp_sum["clause_onset_count"] == 2 and sp_sum["pause_count"] == 1 and sp_mask.sum() > 0, sp_sum
        assert sp_sum["wpm_p10"] > 0.0 and sp_sum["wpm_p90"] >= sp_sum["wpm_p10"], sp_sum
        assert sp_sum["words_per_clause_median"] >= 1.0, sp_sum
        assert sp_sum["speech_to_visual_lead_frames_median"] == -3.0, sp_sum

        # Gradual transition detection, quartile pacing curve, and spatial activity
        n_frames = 120
        dg = [0.4] * n_frames
        oklabs = [[0.2, 0.0, 0.0]] * n_frames
        lumas = [35.0] * n_frames
        for idx in range(40, 50):
            dg[idx] = 4.2
            t = (idx - 39) / 10.0
            oklabs[idx] = [0.2 + 0.35 * t, 0.05 * t, -0.04 * t]
            lumas[idx] = 35.0 + 45.0 * t
        for idx in range(50, n_frames):
            oklabs[idx] = [0.55, 0.05, -0.04]
            lumas[idx] = 80.0
        gt = detect_gradual_transitions(
            diff_global=dg,
            cut_set=set(),
            mean_oklabs=oklabs,
            luma_means=lumas,
            cut_thresh=14.0,
            med=0.4,
            mad=0.2,
        )
        assert len(gt) == 1 and gt[0]["start_f"] == 40 and gt[0]["dur_f"] == 10, f"Unexpected gradual transitions: {gt}"

        curve = compute_quartile_pacing_curve(
            total_frames=240,
            dedup_pi=[{"frame": 10, "time_s": 0.33, "type": "cut"}, {"frame": 150, "time_s": 5.0, "type": "cut"}, {"frame": 190, "time_s": 6.33, "type": "cut"}, {"frame": 215, "time_s": 7.17, "type": "cut"}],
            cuts=[{"frame": 10}, {"frame": 150}, {"frame": 190}, {"frame": 215}],
            cam_speed=[1.0] * 240,
            luma_means=[60.0] * 240,
            cut_set={10, 150, 190, 215},
        )
        assert len(curve["quartiles"]) == 4 and curve["arc_shape"] == "accelerating", f"Unexpected curve: {curve}"

        sp = summarize_spatial_activity([[1.0, 4.0, 4.0, 1.0]] * 10)
        assert sp["center_focus_pct"] == 80.0 and sp["dominant_zone"] in ("upper_mid_25_50", "lower_mid_50_75")

        # Cross-corpus Brand calibration summary & Markdown brief
        fake_manifest = {
            "brand": "atlas-test",
            "samples": {
                "s1": {
                    "slug": "s1",
                    "width": 1080,
                    "height": 1920,
                    "fps": 30,
                    "duration_s": 42.0,
                    "provenance": {"transcript_aligned": "measured", "stem_separated": "unavailable", "ocr_masked": "unavailable"},
                    "visual_summary": {"pattern_interrupt_median_s": 2.1, "interrupts_per_min": 28.0, "median_shot_len_s": 2.2, "shot_len_iqr_s": 0.9, "hard_cuts_count": 18, "gradual_transitions_count": 2, "calm_hold_pct": 48.0, "slow_drift_pct": 36.0, "fast_swoosh_pct": 16.0, "cam_speed_px_per_frame_median": 2.1, "cam_jerk_hold_median": 0.14, "top_palette_hex": [{"hex": "#1B2A4A", "hits": 20}]},
                    "hook_summary": {"first_interrupt_s": 1.1},
                    "audio_summary": {"integrated_lufs": -14.2, "loudness_range_lu": 4.2, "true_peak_dbfs": -1.1, "stereo_phase_correlation_median": 0.88, "ducking_lowmid_delta_db": -5.4, "transients_per_sec": 0.85, "av_sync_best_lag_frames": -3},
                    "speech_summary": {"wpm_overall": 168.0, "wpm_p10": 148.0, "wpm_p90": 192.0, "words_per_clause_median": 7.0, "pause_median_s": 0.34, "speech_active_pct": 86.0, "speech_to_visual_lead_frames_median": -3.0},
                    "pacing_curve": curve,
                    "spatial_activity": sp,
                },
                "s2": {
                    "slug": "s2",
                    "width": 1080,
                    "height": 1920,
                    "fps": 30,
                    "duration_s": 48.0,
                    "provenance": {"transcript_aligned": "measured", "stem_separated": "unavailable", "ocr_masked": "unavailable"},
                    "visual_summary": {"pattern_interrupt_median_s": 2.5, "interrupts_per_min": 24.0, "median_shot_len_s": 2.6, "shot_len_iqr_s": 1.1, "hard_cuts_count": 16, "gradual_transitions_count": 3, "calm_hold_pct": 54.0, "slow_drift_pct": 32.0, "fast_swoosh_pct": 14.0, "cam_speed_px_per_frame_median": 1.8, "cam_jerk_hold_median": 0.12, "top_palette_hex": [{"hex": "#F4E8D1", "hits": 22}]},
                    "hook_summary": {"first_interrupt_s": 1.4},
                    "audio_summary": {"integrated_lufs": -13.8, "loudness_range_lu": 3.8, "true_peak_dbfs": -1.2, "stereo_phase_correlation_median": 0.91, "ducking_lowmid_delta_db": -6.0, "transients_per_sec": 0.72, "av_sync_best_lag_frames": -2},
                    "speech_summary": {"wpm_overall": 176.0, "wpm_p10": 154.0, "wpm_p90": 198.0, "words_per_clause_median": 6.5, "pause_median_s": 0.38, "speech_active_pct": 84.0, "speech_to_visual_lead_frames_median": -2.0},
                    "pacing_curve": curve,
                    "spatial_activity": sp,
                },
            },
        }
        cal = summarize_corpus_calibration(fake_manifest)
        assert cal["sample_count"] == 2 and cal["confidence"] == "low"
        assert cal["visual_diversity"]["diversity_assessment"] == "high_variety"
        assert cal["brand_json_corridor_suggestion"]["audio"]["loudness_profile"] == "social_youtube"
        assert cal["brand_json_corridor_suggestion"]["format"]["width"] == 1080
        brief_md = render_calibration_brief_markdown(cal)
        assert "Layer 3 — Semantic & Editorial Review Worksheet" in brief_md
        assert "brand.json" in brief_md

    print("SELF-TEST PASS: deep telemetry, gradual transitions, pacing curve, spatial activity, and corpus calibration verified.")
    return 0


def _is_valid_transcript_json(path: Path) -> bool:
    try:
        payload = json.loads(path.read_text(encoding="utf-8-sig"))
    except (OSError, json.JSONDecodeError):
        return False
    if isinstance(payload, list):
        return bool(payload) and isinstance(payload[0], dict) and "start" in payload[0]
    if isinstance(payload, dict):
        return any(isinstance(payload.get(k), list) for k in ("cues", "words", "segments"))
    return False


def _find_sidecar_transcript(video_path: Path) -> Path | None:
    stem = video_path.stem
    parent = video_path.parent
    candidates: list[Path] = [
        parent / f"{stem}.captions.json",
        parent / f"{stem}.vtt",
        parent / f"{stem}.en.vtt",
        parent / f"{stem}.id.vtt",
    ]
    candidates.extend(sorted(parent.glob(f"{stem}.*.vtt")))
    candidates.extend([
        parent / f"{stem}.srt",
        parent / f"{stem}.en.srt",
        parent / f"{stem}.id.srt",
    ])
    candidates.extend(sorted(parent.glob(f"{stem}.*.srt")))

    seen: set[Path] = set()
    for cand in candidates:
        if cand in seen:
            continue
        seen.add(cand)
        if cand.exists():
            return cand

    raw_json = parent / f"{stem}.json"
    if raw_json.exists() and _is_valid_transcript_json(raw_json):
        return raw_json
    return None


def _load_ocr_boxes_by_frame(ocr_json_path: Path, fps: int = 30) -> dict[int, list[tuple[float, float, float, float]]]:
    """Load 2 FPS OCR JSON boxes and expand across each sample's +/-7 frame window at 30 FPS."""
    if not ocr_json_path.exists():
        return {}
    try:
        payload = json.loads(ocr_json_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {}

    frames = payload.get("frames", payload) if isinstance(payload, dict) else payload
    if not isinstance(frames, list):
        return {}

    by_frame: dict[int, list[tuple[float, float, float, float]]] = {}
    for item in frames:
        if not isinstance(item, dict):
            continue
        t_s = item.get("time_s", item.get("t_s"))
        f_idx = int(round(float(t_s) * fps)) if t_s is not None else int(item.get("frame", -1))
        if f_idx < 0:
            continue
        boxes: list[tuple[float, float, float, float]] = []
        for det in item.get("boxes", item.get("observations", item.get("items", []))):
            if not isinstance(det, dict):
                continue
            bb = det.get("bbox", det.get("box"))
            if isinstance(bb, list) and len(bb) == 4:
                x0, y0, x1, y1 = [float(v) for v in bb]
                if max(x0, y0, x1, y1) > 1.5:
                    x0, x1 = x0 / 1080.0, x1 / 1080.0
                    y0, y1 = y0 / 1920.0, y1 / 1920.0
                boxes.append((max(0.0, x0), max(0.0, y0), min(1.0, x1), min(1.0, y1)))
        if boxes:
            for f in range(max(0, f_idx - 7), f_idx + 8):
                by_frame.setdefault(f, []).extend(boxes)
    return by_frame


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--input-dir", default=None)
    ap.add_argument("--out-dir", default=None)
    ap.add_argument("--brand", default="studio-default", help="Registered Brand ID for corpus labeling and --gate-mp4 guardrails (default: studio-default)")
    ap.add_argument("--repo-root", default=str(REPO_ROOT), help="Repository root containing brands/")
    ap.add_argument("--skip-frame-dump", action="store_true")
    ap.add_argument("--force-upgrade", action="store_true", help="Re-analyze samples whose telemetry_version differs from current TELEMETRY_VERSION")
    ap.add_argument("--summarize-corpus", default=None, help="Path to an existing corpus_manifest.json to emit calibration_summary.json and calibration_brief.md without re-running FFmpeg")
    ap.add_argument("--transcript", default=None, help="Optional .vtt, .srt, or captions.json transcript for speech-to-visual alignment")
    ap.add_argument("--stem-dir", default=None, help="Optional directory containing vocals.wav + accompaniment.wav stems")
    ap.add_argument("--ocr-bin", default=None, help="Optional path to compiled Vision OCR helper")
    ap.add_argument("--ocr-json", default=None, help="Optional pre-extracted OCR JSON for foreground text masking during camera estimation")
    ap.add_argument("--gate-mp4", default=None, help="Single rendered .mp4 to evaluate against declarative telemetry guardrails")
    ap.add_argument("--guardrails", default=None, help="Optional path to a declarative telemetry guardrails JSON config")
    ap.add_argument("--strict", action="store_true", help="Treat soft advisories as non-zero exit")
    ap.add_argument("--allow-no-audio", action="store_true", help="Allow silent visual-only renders without failing")
    ap.add_argument("--json-out", default=None, help="Optional JSON report path for --gate-mp4")
    ap.add_argument("--self-test", action="store_true", help="Run built-in unit self-test suite")
    args = ap.parse_args()

    if args.self_test:
        raise SystemExit(run_self_test())

    if args.summarize_corpus:
        manifest_file = Path(args.summarize_corpus)
        manifest = json.loads(manifest_file.read_text(encoding="utf-8"))
        target_dir = Path(args.out_dir) if args.out_dir else manifest_file.parent
        target_dir.mkdir(parents=True, exist_ok=True)
        cal_summary = summarize_corpus_calibration(manifest)
        summary_path = target_dir / "calibration_summary.json"
        brief_path = target_dir / "calibration_brief.md"
        summary_path.write_text(json.dumps(cal_summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        brief_path.write_text(render_calibration_brief_markdown(cal_summary), encoding="utf-8")
        print(json.dumps({"calibration_summary": str(summary_path), "calibration_brief": str(brief_path), "sample_count": cal_summary["sample_count"], "confidence": cal_summary["confidence"]}, indent=2))
        raise SystemExit(0)

    if args.gate_mp4:
        vp = Path(args.gate_mp4)
        guardrails = json.loads(Path(args.guardrails).read_text(encoding="utf-8")) if args.guardrails else None
        meta = ffprobe_meta(vp)
        ocr_boxes = _load_ocr_boxes_by_frame(Path(args.ocr_json)) if args.ocr_json else None
        vis = analyze_video_stream_30fps(vp, meta["width"], meta["height"], ocr_boxes_by_frame=ocr_boxes)
        tr_path = Path(args.transcript) if args.transcript else None
        speech_sum, speech_mask = (
            analyze_speech_alignment(tr_path, vis, meta["duration_s"]) if (tr_path and tr_path.exists()) else (None, None)
        )
        stem_dir = Path(args.stem_dir) if args.stem_dir else None
        aud = analyze_audio(vp, vis, speech_mask_override=speech_mask, stem_dir=stem_dir) if has_audio_stream(vp) else None
        aud_summary = (
            {
                "integrated_lufs": aud["integrated_lufs"],
                "loudness_range_lu": aud["loudness_range_lu"],
                "true_peak_dbfs": aud["true_peak_dbfs"],
                "stereo_phase_correlation_median": aud["stereo_phase_correlation_median"],
                "stereo_width_ratio_median": aud["stereo_width_ratio_median"],
                "stereo_balance_db_median": aud["stereo_balance_db_median"],
                "ducking_lowmid_delta_db": aud["ducking_lowmid_delta_db"],
                "voice_bed_contrast_lowmid_db": aud["voice_bed_contrast_lowmid_db"],
                "stem_music_ducking_db": aud["stem_music_ducking_db"],
                "stem_dialogue_snr_db": aud["stem_dialogue_snr_db"],
                "ducking_source": aud["ducking_source"],
                "non_speech_transient_count": aud["non_speech_transient_count"],
                "av_sync_best_lag_frames": aud["av_sync_best_lag_frames"],
            }
            if aud is not None
            else None
        )
        report = evaluate_gate(
            vis["summary"],
            aud_summary,
            guardrails=guardrails,
            allow_no_audio=args.allow_no_audio,
            brand=args.brand,
            repo_root=Path(args.repo_root),
        )
        report["telemetry_version"] = TELEMETRY_VERSION
        report["video"] = str(vp)
        report["meta"] = meta
        report["hook_summary"] = vis["hook_summary"]
        report["ending_summary"] = vis["ending_summary"]
        report["pacing_curve"] = vis["pacing_curve"]
        report["spatial_activity"] = vis["spatial_activity"]
        if speech_sum is not None:
            report["speech_summary"] = speech_sum
        rendered_json = json.dumps(report, indent=2, ensure_ascii=False)
        if args.json_out:
            out_path = Path(args.json_out)
            out_path.parent.mkdir(parents=True, exist_ok=True)
            out_path.write_text(rendered_json + "\n", encoding="utf-8")
        print(rendered_json)
        should_fail = report["status"] == "FAIL" or (args.strict and report["status"] == "WARN")
        raise SystemExit(1 if should_fail else 0)

    if not args.input_dir or not args.out_dir:
        ap.error("Provide --input-dir and --out-dir, or --gate-mp4 [--guardrails], or --self-test")

    in_dir = Path(args.input_dir)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    videos = sorted(in_dir.glob("*.mp4"))
    manifest_path = out_dir / "corpus_manifest.json"
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else {"brand": args.brand, "samples": {}}

    for vp in videos:
        slug = slugify_video(vp.name)
        fp = file_fingerprint(vp)
        sample_dir = out_dir / "samples" / slug
        sample_dir.mkdir(parents=True, exist_ok=True)
        telemetry_path = sample_dir / "telemetry_30fps.json"

        existing_entry = manifest["samples"].get(slug, {})
        needs_upgrade = args.force_upgrade and existing_entry.get("telemetry_version") != TELEMETRY_VERSION
        if slug in manifest["samples"] and existing_entry.get("fingerprint") == fp and telemetry_path.exists() and not needs_upgrade:
            print(f"[SKIP] {slug} (unchanged)", flush=True)
            continue

        print(f"[ANALYZE] {slug} <- {vp.name}", flush=True)
        meta = ffprobe_meta(vp)
        n_dumped = 0
        if not args.skip_frame_dump:
            n_dumped = extract_all_frames_30fps(vp, sample_dir / "frames_30fps")
        generate_contact_sheets(vp, sample_dir / "sheets", meta["duration_s"])

        ocr_out = sample_dir / "ocr_2fps.json"
        ocr_ran = False
        if args.ocr_bin:
            tmp_ocr = sample_dir / "_tmp_ocr_2fps"
            tmp_ocr.mkdir(parents=True, exist_ok=True)
            try:
                subprocess.run([
                    "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
                    "-i", str(vp), "-vf", "fps=2,scale=540:960", "-q:v", "4",
                    str(tmp_ocr / "s_%05d.jpg"),
                ], check=True)
                subprocess.run([args.ocr_bin, str(tmp_ocr), str(ocr_out), "2.0"], check=True)
                ocr_ran = True
            finally:
                if tmp_ocr.exists():
                    shutil.rmtree(tmp_ocr)
        ocr_src = Path(args.ocr_json) if args.ocr_json else (ocr_out if ocr_out.exists() else None)
        ocr_boxes = _load_ocr_boxes_by_frame(ocr_src) if ocr_src else None

        vis = analyze_video_stream_30fps(vp, meta["width"], meta["height"], ocr_boxes_by_frame=ocr_boxes)
        tr_path = Path(args.transcript) if args.transcript else _find_sidecar_transcript(vp)
        speech_sum, speech_mask = (
            analyze_speech_alignment(tr_path, vis, meta["duration_s"]) if (tr_path and tr_path.exists()) else (None, None)
        )
        stem_dir = Path(args.stem_dir) if args.stem_dir else None
        aud = analyze_audio(vp, vis, speech_mask_override=speech_mask, stem_dir=stem_dir)

        provenance = {
            "visual_30fps": "measured",
            "stereo_audio": "measured",
            "transcript_aligned": "measured" if speech_sum is not None else "unavailable",
            "stem_separated": "measured" if aud["ducking_source"] == "isolated_stems" else "unavailable",
            "ocr_extracted": "measured" if (ocr_ran or (ocr_src and ocr_src.exists())) else "unavailable",
            "ocr_masked": "measured" if ocr_boxes else "unavailable",
        }
        record = {
            "telemetry_version": TELEMETRY_VERSION,
            "provenance": provenance,
            "slug": slug,
            "fingerprint": fp,
            "meta": meta,
            "frames_dumped_30fps": n_dumped,
            "visual": vis,
            "audio": aud,
            "speech": speech_sum,
        }
        telemetry_path.write_text(json.dumps(record, indent=2, ensure_ascii=False))

        manifest["samples"][slug] = {
            "telemetry_version": TELEMETRY_VERSION,
            "provenance": provenance,
            "slug": slug,
            "fingerprint": fp,
            "file": meta["file"],
            "duration_s": meta["duration_s"],
            "width": meta["width"],
            "height": meta["height"],
            "fps": meta["fps"],
            "frames_dumped_30fps": n_dumped,
            "visual_summary": vis["summary"],
            "hook_summary": vis["hook_summary"],
            "ending_summary": vis["ending_summary"],
            "pacing_curve": vis["pacing_curve"],
            "spatial_activity": vis["spatial_activity"],
            "speech_summary": speech_sum,
            "audio_summary": {
                "integrated_lufs": aud["integrated_lufs"],
                "loudness_range_lu": aud["loudness_range_lu"],
                "true_peak_dbfs": aud["true_peak_dbfs"],
                "rms_db_median": aud["rms_db_median"],
                "audio_tail_rms_db": aud["audio_tail_rms_db"],
                "stereo_phase_correlation_median": aud["stereo_phase_correlation_median"],
                "stereo_width_ratio_median": aud["stereo_width_ratio_median"],
                "stereo_balance_db_median": aud["stereo_balance_db_median"],
                "transient_count": aud["transient_count"],
                "non_speech_transient_count": aud["non_speech_transient_count"],
                "transients_per_sec": aud["transients_per_sec"],
                "ducking_lowmid_delta_db": aud["ducking_lowmid_delta_db"],
                "voice_bed_contrast_lowmid_db": aud["voice_bed_contrast_lowmid_db"],
                "stem_music_ducking_db": aud["stem_music_ducking_db"],
                "stem_dialogue_snr_db": aud["stem_dialogue_snr_db"],
                "ducking_source": aud["ducking_source"],
                "av_sync_best_lag_frames": aud["av_sync_best_lag_frames"],
            },
            "cuts_count": len(vis["cuts"]),
        }
        manifest_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False))
        print(
            f"  done: {vis['total_frames_analyzed']}f @ 30fps | cuts={len(vis['cuts'])} | "
            f"LUFS={aud['integrated_lufs']} | corr={aud['stereo_phase_correlation_median']} | "
            f"med_cam_px={vis['summary']['cam_speed_px_per_frame_median']}",
            flush=True,
        )

    cal_summary = summarize_corpus_calibration(manifest)
    (out_dir / "calibration_summary.json").write_text(
        json.dumps(cal_summary, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    (out_dir / "calibration_brief.md").write_text(
        render_calibration_brief_markdown(cal_summary),
        encoding="utf-8",
    )
    print(
        f"[ALL DONE] Total samples in corpus: {len(manifest['samples'])} | "
        f"confidence={cal_summary['confidence']} | wrote calibration_summary.json & calibration_brief.md",
        flush=True,
    )


if __name__ == "__main__":
    main()
