#!/usr/bin/env python3
"""
Incremental 30 FPS FFmpeg Full-Frame Extractor & Quantitative Video/Audio/Kinematics Analyzer
for the Geoverum brand analysis pipeline.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import shutil
import subprocess
from pathlib import Path

import numpy as np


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


def analyze_video_stream_30fps(video_path: Path, orig_w: int, orig_h: int) -> dict:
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

            dx, dy, conf = phase_corr_shift(prev_gray[40:260, 15:165], luma[40:260, 15:165])
            dx_full = dx * scale_x
            dy_full = dy * scale_y
            spd = math.hypot(dx_full, dy_full)
            cam_dx.append(round(dx_full, 2))
            cam_dy.append(round(dy_full, 2))
            cam_conf.append(round(conf, 4))
            cam_speed.append(round(spd, 2))

            if conf > 0.08:
                zp, rd, qc = estimate_quadrant_zoom_roll(prev_gray, luma)
                zoom_pcts.append(round(zp, 4))
                roll_degs.append(round(rd, 4))
                quad_confs.append(round(qc, 4))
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
    sats_arr = np.array(sat_means, dtype=np.float32)
    last_ct = -35
    for i in range(15, frame_idx - 15):
        if (i - last_ct) < 30:
            continue
        rgb_before = rgbs_arr[i - 15:i].mean(axis=0)
        rgb_after = rgbs_arr[i:i + 15].mean(axis=0)
        rgb_delta = float(np.linalg.norm(rgb_after - rgb_before))
        sat_delta = abs(float(sats_arr[i:i + 15].mean() - sats_arr[i - 15:i].mean()))
        if rgb_delta > 28.0 or sat_delta > 0.14:
            color_transitions.append({
                "frame": i,
                "time_s": round(i / 30.0, 3),
                "rgb_delta": round(rgb_delta, 2),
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

    shadow_rgb = (shadow_rgb_sum / max(shadow_cnt, 1)).round(1).tolist()
    mid_rgb = (mid_rgb_sum / max(mid_cnt, 1)).round(1).tolist()
    high_rgb = (high_rgb_sum / max(high_cnt, 1)).round(1).tolist()

    return {
        "total_frames_analyzed": frame_idx,
        "summary": {
            "luma_mean_avg": round(float(np.mean(luma_means)), 2),
            "luma_std_avg": round(float(np.mean(luma_stds)), 2),
            "sat_mean_avg": round(float(np.mean(sat_means)), 4),
            "glow_ratio_avg": round(float(np.mean(glow_ratios)), 4),
            "glow_ratio_p95": round(float(np.percentile(glow_ratios, 95)), 4),
            "dark_ratio_avg": round(float(np.mean(dark_ratios)), 4),
            "vignette_falloff_pct": round((1.0 - float(np.median(vignette_ratios))) * 100.0, 2),
            "warm_pixel_pct": round(float(np.mean(warm_ratios)) * 100.0, 2),
            "cool_pixel_pct": round(float(np.mean(cool_ratios)) * 100.0, 2),
            "shadow_rgb_mean": shadow_rgb,
            "midtone_rgb_mean": mid_rgb,
            "highlight_rgb_mean": high_rgb,
            "hard_cuts_count": len(cuts),
            "white_wipes_count": len(white_wipes),
            "color_transitions_count": len(color_transitions),
            "swooshes_count": len(swooshes),
            "pattern_interrupt_median_s": round(float(np.median(pi_intervals)), 2) if pi_intervals else round(dur_s, 2),
            "interrupts_per_min": round(len(dedup_pi) / max(dur_s / 60.0, 0.1), 2),
            "avg_shot_len_s": round(float(np.mean(cut_intervals)), 2) if cut_intervals else round(dur_s, 2),
            "median_shot_len_s": round(float(np.median(cut_intervals)), 2) if cut_intervals else round(dur_s, 2),
            "calm_hold_pct": round(calm_pct, 2),
            "slow_drift_pct": round(drift_pct, 2),
            "fast_swoosh_pct": round(swoosh_pct, 2),
            "cam_speed_px_per_frame_median": round(float(np.median(speeds)), 2) if speeds else 0.0,
            "cam_speed_px_per_frame_p90": round(float(np.percentile(speeds, 90)), 2) if speeds else 0.0,
            "cam_speed_px_per_frame_max": round(float(np.max(speeds)), 2) if speeds else 0.0,
            "cam_accel_median": round(float(np.median(accel_all)), 3) if accel_all else 0.0,
            "cam_jerk_median": round(float(np.median(jerk_all)), 3) if jerk_all else 0.0,
            "cam_jerk_hold_median": round(float(np.median(jerk_hold)), 3) if jerk_hold else 0.0,
            "cam_jerk_swoosh_median": round(float(np.median(jerk_swoosh)), 3) if jerk_swoosh else 0.0,
            "zoom_pct_per_frame_p90": round(float(np.percentile(valid_zoom, 90)), 4) if valid_zoom else 0.0,
            "roll_deg_per_sec_p90": round(float(np.percentile(valid_roll, 90)) * 30.0, 2) if valid_roll else 0.0,
            "top_palette_hex": [{"hex": hx, "hits": cnt} for hx, cnt in top_palette],
        },
        "cuts": cuts,
        "white_wipes": white_wipes,
        "color_transitions": color_transitions,
        "swooshes": swooshes,
        "per_frame": {
            "luma_mean": luma_means,
            "glow_ratio": glow_ratios,
            "diff_global": diff_global,
            "diff_bands": diff_bands,
            "cam_dx_px": cam_dx,
            "cam_dy_px": cam_dy,
            "cam_speed_px": cam_speed,
            "cam_conf": cam_conf,
            "zoom_pct_per_frame": zoom_pcts,
            "roll_deg_per_frame": roll_degs,
        },
    }


def analyze_audio(video_path: Path, vis: dict | None = None) -> dict:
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

    pcm = subprocess.check_output([
        "ffmpeg", "-hide_banner", "-loglevel", "error",
        "-i", str(video_path),
        "-ac", "1", "-ar", "44100", "-f", "f32le", "-",
    ])
    samples = np.frombuffer(pcm, dtype=np.float32)
    sr = 44100
    step = sr // 30
    n_frames = len(samples) // step
    if n_frames == 0:
        return {
            "integrated_lufs": lufs_i,
            "loudness_range_lu": lra,
            "true_peak_dbfs": true_peak,
            "rms_db_median": None,
            "rms_db_p95": None,
            "ducking_lowmid_delta_db": 0.0,
            "transient_count": 0,
            "transients_per_sec": 0.0,
            "av_sync_best_lag_frames": 0,
            "av_sync_best_lag_ms": 0.0,
            "av_sync_best_corr": 0.0,
            "sample_transients": [],
            "rms_db_30hz": [],
            "peak_30hz": [],
        }
    trimmed = samples[: n_frames * step].reshape((n_frames, step))
    rms = np.sqrt(np.mean(trimmed ** 2, axis=1) + 1e-12)
    db = 20.0 * np.log10(rms)
    peaks = np.max(np.abs(trimmed), axis=1)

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

    v_p20 = float(np.percentile(voice_db, 20))
    voice_active = voice_db > (v_p20 + 6.0)
    pause_mask = ~voice_active
    voice_lowmid_med = float(np.median(low_mid_db[voice_active])) if np.any(voice_active) else 0.0
    pause_lowmid_med = float(np.median(low_mid_db[pause_mask])) if np.any(pause_mask) else 0.0
    ducking_delta_db = round(pause_lowmid_med - voice_lowmid_med, 2) if (np.any(voice_active) and np.any(pause_mask)) else 0.0

    db_diff = np.diff(db, prepend=db[0])
    sub_rel = sub_db - np.median(sub_db)
    mid_rel = low_mid_db - np.median(low_mid_db)
    air_rel = air_db - np.median(air_db)

    transients = []
    last_tr = -10
    for i in range(1, len(db_diff)):
        if db_diff[i] > 6.0 and db[i] > -24.0 and (i - last_tr) >= 4:
            scores = {
                "sub_impact": float(sub_rel[i]),
                "mid_whoosh": float(mid_rel[i]),
                "high_tick_click": float(air_rel[i]),
            }
            transients.append({
                "frame": int(i),
                "time_s": round(i / 30.0, 3),
                "db_jump": round(float(db_diff[i]), 2),
                "db": round(float(db[i]), 2),
                "class": max(scores, key=lambda k: scores[k]),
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
        "ducking_lowmid_delta_db": ducking_delta_db,
        "transient_count": len(transients),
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


def evaluate_gate(
    visual_summary: dict,
    audio_summary: dict | None,
    tokens_dir: Path,
    allow_no_audio: bool = False,
) -> dict:
    foundation = json.loads((tokens_dir / "foundation.tokens.json").read_text(encoding="utf-8"))
    camera = json.loads((tokens_dir / "camera.tokens.json").read_text(encoding="utf-8"))
    audio_tok = json.loads((tokens_dir / "audio.tokens.json").read_text(encoding="utf-8"))

    g_cam = camera["geoverum"]["camera"]
    g_aud = audio_tok["geoverum"]["audio"]
    g_photo = foundation["geoverum"]["color"]["color_grading_photometry"]

    hold_jerk_max = float(g_cam["smoothness_jerk_limits"]["hold_median_max_px_per_f2"]["$value"])
    pi_p10, pi_p90 = [float(v) for v in g_cam["pattern_interrupt_cadence"]["p10_p90_interval_s"]["$value"]]
    lufs_target = float(g_aud["master_integrated_lufs_target"]["$value"])
    tp_target = float(g_aud["true_peak_ceiling_dbfs"]["$value"])
    duck_target = float(g_aud["music_ducking"]["lowmid_120_300hz_delta_db"]["$value"])
    av_prelap_target = float(g_aud["av_sync"]["transition_prelap_frames"]["$value"])
    vig_min = float(g_photo["vignette_falloff_daylight_pct"]["$value"])
    vig_max = float(g_photo["vignette_falloff_dramatic_pct"]["$value"])

    hard_failures: list[dict] = []
    advisories: list[dict] = []
    metrics: dict[str, object] = {}

    def check_hard(metric: str, actual: float | None, ok: bool, expected: str) -> None:
        metrics[metric] = actual
        if not ok:
            hard_failures.append({"metric": metric, "actual": actual, "expected": expected, "severity": "hard"})

    def check_warn(metric: str, actual: float | None, ok: bool, expected: str) -> None:
        metrics[metric] = actual
        if not ok:
            advisories.append({"metric": metric, "actual": actual, "expected": expected, "severity": "warn"})

    jerk_hold = visual_summary.get("cam_jerk_hold_median")
    if jerk_hold is not None:
        check_hard("cam_jerk_hold_median", float(jerk_hold), float(jerk_hold) <= hold_jerk_max, f"<= {hold_jerk_max:.2f}")

    luma = visual_summary.get("luma_mean_avg")
    if luma is not None:
        check_warn("luma_mean_avg", float(luma), 70.6 <= float(luma) <= 116.8, "[70.6, 116.8]")

    sat = visual_summary.get("sat_mean_avg")
    if sat is not None:
        check_warn("sat_mean_avg", float(sat), 0.505 <= float(sat) <= 0.690, "[0.505, 0.690]")

    vig = visual_summary.get("vignette_falloff_pct")
    if vig is not None:
        check_warn("vignette_falloff_pct", float(vig), vig_min <= float(vig) <= vig_max, f"[{vig_min:.1f}, {vig_max:.1f}]")

    pi_med = visual_summary.get("pattern_interrupt_median_s")
    if pi_med is not None:
        check_warn("pattern_interrupt_median_s", float(pi_med), pi_p10 <= float(pi_med) <= pi_p90, f"[{pi_p10:.2f}, {pi_p90:.2f}]")

    if audio_summary is None:
        if not allow_no_audio:
            hard_failures.append({
                "metric": "missing_audio_stream",
                "actual": None,
                "expected": "audio stream present (or pass --allow-no-audio)",
                "severity": "hard",
            })
    else:
        lufs = audio_summary.get("integrated_lufs")
        if lufs is None:
            check_hard("integrated_lufs", None, False, "[-21.0, -16.0] (non-silent audio stream)")
        else:
            lv = float(lufs)
            check_hard("integrated_lufs", lv, -21.0 <= lv <= -16.0, "[-21.0, -16.0] (hard)")
            if -21.0 <= lv <= -16.0:
                lo, hi = round(lufs_target - 0.6, 2), round(lufs_target + 0.6, 2)
                check_warn("integrated_lufs", lv, lo <= lv <= hi, f"[{lo:.1f}, {hi:.1f}]")

        tp = audio_summary.get("true_peak_dbfs")
        if tp is not None:
            tv = float(tp)
            check_hard("true_peak_dbfs", tv, tv <= -1.0, "<= -1.0 dBFS (hard)")
            if tv <= -1.0:
                check_warn("true_peak_dbfs", tv, tv <= tp_target, f"<= {tp_target:.1f} dBFS")

        duck = audio_summary.get("ducking_lowmid_delta_db")
        if duck is not None:
            dv = float(duck)
            d_lo, d_hi = duck_target - 6.0, duck_target + 5.0
            check_warn("ducking_lowmid_delta_db", dv, d_lo <= dv <= d_hi, f"[{d_lo:.1f}, {d_hi:.1f}] dB")

        lag = audio_summary.get("av_sync_best_lag_frames")
        if lag is not None:
            lag_v = float(lag)
            check_hard("av_sync_best_lag_frames", lag_v, abs(lag_v) <= 6.0, "abs(lag) <= 6f (hard)")
            if abs(lag_v) <= 6.0:
                lag_lo, lag_hi = av_prelap_target - 1.5, av_prelap_target + 1.5
                check_warn("av_sync_best_lag_frames", lag_v, lag_lo <= lag_v <= lag_hi, f"[{lag_lo:.1f}, {lag_hi:.1f}]f")

    status = "FAIL" if hard_failures else ("WARN" if advisories else "PASS")
    return {
        "status": status,
        "hard_failures": hard_failures,
        "advisories": advisories,
        "metrics": metrics,
    }


def run_self_test() -> int:
    tokens_dir = Path(__file__).resolve().parent.parent / "tokens"
    ideal_vis = {
        "luma_mean_avg": 86.0,
        "sat_mean_avg": 0.56,
        "vignette_falloff_pct": 14.5,
        "pattern_interrupt_median_s": 1.93,
        "cam_jerk_hold_median": 0.03,
    }
    ideal_aud = {
        "integrated_lufs": -18.6,
        "true_peak_dbfs": -1.6,
        "ducking_lowmid_delta_db": -20.0,
        "av_sync_best_lag_frames": -3,
    }

    r_pass = evaluate_gate(ideal_vis, ideal_aud, tokens_dir)
    assert r_pass["status"] == "PASS" and not r_pass["hard_failures"] and not r_pass["advisories"], r_pass

    bad_jerk = {**ideal_vis, "cam_jerk_hold_median": 0.09}
    r_jerk = evaluate_gate(bad_jerk, ideal_aud, tokens_dir)
    assert r_jerk["status"] == "FAIL" and any(f["metric"] == "cam_jerk_hold_median" for f in r_jerk["hard_failures"])

    bad_peak = {**ideal_aud, "true_peak_dbfs": -0.2}
    r_peak = evaluate_gate(ideal_vis, bad_peak, tokens_dir)
    assert r_peak["status"] == "FAIL" and any(f["metric"] == "true_peak_dbfs" for f in r_peak["hard_failures"])

    daylight_vis = {**ideal_vis, "vignette_falloff_pct": 6.0}
    r_warn = evaluate_gate(daylight_vis, ideal_aud, tokens_dir)
    assert r_warn["status"] == "WARN" and not r_warn["hard_failures"] and len(r_warn["advisories"]) == 1, r_warn

    r_no_aud_fail = evaluate_gate(ideal_vis, None, tokens_dir, allow_no_audio=False)
    assert r_no_aud_fail["status"] == "FAIL" and any(f["metric"] == "missing_audio_stream" for f in r_no_aud_fail["hard_failures"])

    r_no_aud_ok = evaluate_gate(ideal_vis, None, tokens_dir, allow_no_audio=True)
    assert r_no_aud_ok["status"] == "PASS" and not r_no_aud_ok["hard_failures"], r_no_aud_ok

    # Muxed silent audio stream (integrated_lufs=None from -inf LUFS) must hard-fail
    silent_muxed = {"integrated_lufs": None, "true_peak_dbfs": None, "ducking_lowmid_delta_db": 0.0, "av_sync_best_lag_frames": 0}
    r_silent_mux = evaluate_gate(ideal_vis, silent_muxed, tokens_dir, allow_no_audio=False)
    assert r_silent_mux["status"] == "FAIL" and any(f["metric"] == "integrated_lufs" for f in r_silent_mux["hard_failures"]), r_silent_mux

    manifest_path = Path(__file__).resolve().parent / "corpus_manifest.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    full_corpus_samples = [
        s for s in manifest["samples"].values()
        if "vignette_falloff_pct" in s["visual_summary"] and "ducking_lowmid_delta_db" in s["audio_summary"]
    ]
    kin_pass = sum(
        1 for s in full_corpus_samples
        if not evaluate_gate(s["visual_summary"], None, tokens_dir, allow_no_audio=True)["hard_failures"]
    )
    assert kin_pass >= 8, f"expected >=8/10 corpus samples to pass kinematics hard gate, got {kin_pass}/{len(full_corpus_samples)}"

    print(f"SELF-TEST PASS: two-tier mp4 gate verified ({kin_pass}/{len(full_corpus_samples)} corpus samples pass hard kinematics).")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--input-dir", default=None)
    ap.add_argument("--out-dir", default=None)
    ap.add_argument("--skip-frame-dump", action="store_true")
    ap.add_argument("--ocr-bin", default=None, help="Optional path to compiled Vision OCR helper")
    ap.add_argument("--gate-mp4", default=None, help="Single rendered .mp4 to evaluate against brand tokens")
    ap.add_argument("--gate-tokens", default=None, help="Path to brand tokens directory")
    ap.add_argument("--strict", action="store_true", help="Treat soft P10-P90 advisories as non-zero exit")
    ap.add_argument("--allow-no-audio", action="store_true", help="Allow silent visual-only renders without failing")
    ap.add_argument("--json-out", default=None, help="Optional JSON report path for --gate-mp4")
    ap.add_argument("--self-test", action="store_true", help="Run built-in unit self-test suite")
    args = ap.parse_args()

    if args.self_test:
        raise SystemExit(run_self_test())

    if args.gate_mp4:
        vp = Path(args.gate_mp4)
        tokens_dir = Path(args.gate_tokens) if args.gate_tokens else (Path(__file__).resolve().parent.parent / "tokens")
        meta = ffprobe_meta(vp)
        vis = analyze_video_stream_30fps(vp, meta["width"], meta["height"])
        aud = analyze_audio(vp, vis) if has_audio_stream(vp) else None
        aud_summary = (
            {
                "integrated_lufs": aud["integrated_lufs"],
                "loudness_range_lu": aud["loudness_range_lu"],
                "true_peak_dbfs": aud["true_peak_dbfs"],
                "ducking_lowmid_delta_db": aud["ducking_lowmid_delta_db"],
                "av_sync_best_lag_frames": aud["av_sync_best_lag_frames"],
            }
            if aud is not None
            else None
        )
        report = evaluate_gate(vis["summary"], aud_summary, tokens_dir, allow_no_audio=args.allow_no_audio)
        report["video"] = str(vp)
        report["meta"] = meta
        rendered_json = json.dumps(report, indent=2, ensure_ascii=False)
        if args.json_out:
            out_path = Path(args.json_out)
            out_path.parent.mkdir(parents=True, exist_ok=True)
            out_path.write_text(rendered_json + "\n", encoding="utf-8")
        print(rendered_json)
        should_fail = report["status"] == "FAIL" or (args.strict and report["status"] == "WARN")
        raise SystemExit(1 if should_fail else 0)

    if not args.input_dir or not args.out_dir:
        ap.error("Provide --input-dir and --out-dir, or --gate-mp4 --gate-tokens, or --self-test")

    in_dir = Path(args.input_dir)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    videos = sorted(in_dir.glob("*.mp4"))
    manifest_path = out_dir / "corpus_manifest.json"
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else {"brand": "geoverum", "samples": {}}

    for vp in videos:
        slug = slugify_video(vp.name)
        fp = file_fingerprint(vp)
        sample_dir = out_dir / "samples" / slug
        sample_dir.mkdir(parents=True, exist_ok=True)
        telemetry_path = sample_dir / "telemetry_30fps.json"

        if slug in manifest["samples"] and manifest["samples"][slug].get("fingerprint") == fp and telemetry_path.exists():
            print(f"[SKIP] {slug} (unchanged)", flush=True)
            continue

        print(f"[ANALYZE] {slug} <- {vp.name}", flush=True)
        meta = ffprobe_meta(vp)
        n_dumped = 0
        if not args.skip_frame_dump:
            n_dumped = extract_all_frames_30fps(vp, sample_dir / "frames_30fps")
        generate_contact_sheets(vp, sample_dir / "sheets", meta["duration_s"])
        vis = analyze_video_stream_30fps(vp, meta["width"], meta["height"])
        aud = analyze_audio(vp, vis)

        if args.ocr_bin:
            tmp_ocr = sample_dir / "_tmp_ocr_2fps"
            ocr_out = sample_dir / "ocr_2fps.json"
            tmp_ocr.mkdir(parents=True, exist_ok=True)
            try:
                subprocess.run([
                    "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
                    "-i", str(vp), "-vf", "fps=2,scale=540:960", "-q:v", "4",
                    str(tmp_ocr / "s_%05d.jpg"),
                ], check=True)
                subprocess.run([args.ocr_bin, str(tmp_ocr), str(ocr_out), "2.0"], check=True)
            finally:
                if tmp_ocr.exists():
                    shutil.rmtree(tmp_ocr)

        record = {
            "slug": slug,
            "fingerprint": fp,
            "meta": meta,
            "frames_dumped_30fps": n_dumped,
            "visual": vis,
            "audio": aud,
        }
        telemetry_path.write_text(json.dumps(record, indent=2, ensure_ascii=False))

        manifest["samples"][slug] = {
            "slug": slug,
            "fingerprint": fp,
            "file": meta["file"],
            "duration_s": meta["duration_s"],
            "width": meta["width"],
            "height": meta["height"],
            "fps": meta["fps"],
            "frames_dumped_30fps": n_dumped,
            "visual_summary": vis["summary"],
            "audio_summary": {
                "integrated_lufs": aud["integrated_lufs"],
                "loudness_range_lu": aud["loudness_range_lu"],
                "true_peak_dbfs": aud["true_peak_dbfs"],
                "rms_db_median": aud["rms_db_median"],
                "transient_count": aud["transient_count"],
                "transients_per_sec": aud["transients_per_sec"],
                "ducking_lowmid_delta_db": aud["ducking_lowmid_delta_db"],
                "av_sync_best_lag_frames": aud["av_sync_best_lag_frames"],
            },
            "cuts_count": len(vis["cuts"]),
        }
        manifest_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False))
        print(
            f"  done: {vis['total_frames_analyzed']}f @ 30fps | cuts={len(vis['cuts'])} | "
            f"LUFS={aud['integrated_lufs']} | med_cam_px={vis['summary']['cam_speed_px_per_frame_median']}",
            flush=True,
        )

    print(f"[ALL DONE] Total samples in corpus: {len(manifest['samples'])}", flush=True)


if __name__ == "__main__":
    main()
