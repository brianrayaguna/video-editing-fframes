#!/usr/bin/env python3
"""Brand-neutral broadcast & studio mastering QC gate (FFmpeg + NumPy, zero external pip deps).

Checks:
  - ITU-R BT.1702-3 Photosensitive Epilepsy (PSE) flash check (luminance & saturated red, >=25% area, >3 Hz)
  - Automated visual defects (blackdetect, freezedetect, broadcast range/clipping via signalstats)
  - Container, explicit BT.709 color metadata, CFR cadence, and 48 kHz audio sample-rate probe
  - Multi-profile ITU-R BS.1770 / EBU R128 loudness & true-peak verification + optional stem-sum check
  - Perceptual regression (SSIM + PSNR always; libvmaf auto-detected when compiled in FFmpeg)
  - Studio review artifact generators (4-panel scopes PNG + A/B split-screen MP4)
"""

from __future__ import annotations

import argparse
import concurrent.futures
import functools
import json
import math
import re
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.brand import (
    NAMED_LOUDNESS_PROFILES,
    BrandFormat,
    BrandGuardrails,
    LoudnessSpec,
    resolve_brand,
    resolve_loudness_spec,
)

_BLACK_RE = re.compile(r"black_start:(?P<start>[0-9.]+)\s+black_end:(?P<end>[0-9.]+)\s+black_duration:(?P<dur>[0-9.]+)")
_FREEZE_START_RE = re.compile(r"lavfi\.freezedetect\.freeze_start:\s*(?P<start>[0-9.]+)")
_FREEZE_DUR_RE = re.compile(r"lavfi\.freezedetect\.freeze_duration:\s*(?P<dur>[0-9.]+)")
_BRNG_RE = re.compile(r"lavfi\.signalstats\.BRNG=(?P<brng>[0-9.eE+-]+)")
_SSIM_RE = re.compile(r"All:(?P<ssim>[0-9.]+)")
_PSNR_RE = re.compile(r"average:(?P<psnr>inf|[0-9.]+)")
_VMAF_RE = re.compile(r"VMAF score:\s*(?P<vmaf>[0-9.]+)")
_EBUR_I_RE = re.compile(r"I:\s*(?P<val>-?[0-9.]+)\s*LUFS")
_EBUR_LRA_RE = re.compile(r"LRA:\s*(?P<val>-?[0-9.]+)\s*LU")
_EBUR_TP_RE = re.compile(r"Peak:\s*(?P<val>-?[0-9.]+)\s*dBFS")


def _parse_fraction(raw: str | None) -> float:
    if not raw or raw in ("0/0", "N/A"):
        return 0.0
    if "/" in raw:
        a, b = raw.split("/", 1)
        denom = float(b)
        return float(a) / denom if denom > 0 else 0.0
    return float(raw)


@functools.lru_cache(maxsize=None)
def _has_ffmpeg_filter(name: str) -> bool:
    proc = subprocess.run(["ffmpeg", "-hide_banner", "-filters"], capture_output=True, text=True, check=False)
    return bool(re.search(rf"\b{re.escape(name)}\b", proc.stdout))


def check_container_and_color(mp4_path: Path) -> dict:
    """Inspect container streams via ffprobe for BT.709 metadata, CFR cadence, and 48 kHz audio."""
    cmd = [
        "ffprobe",
        "-v",
        "error",
        "-show_streams",
        "-show_format",
        "-of",
        "json",
        str(mp4_path),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=True)
    data = json.loads(proc.stdout)
    streams = data.get("streams", [])
    v_stream = next((s for s in streams if s.get("codec_type") == "video"), None)
    a_stream = next((s for s in streams if s.get("codec_type") == "audio"), None)
    if v_stream is None:
        return {"has_video": False, "color_ok": False, "cfr_ok": False, "fps": 0.0, "has_audio": a_stream is not None}

    r_fps = _parse_fraction(v_stream.get("r_frame_rate"))
    avg_fps = _parse_fraction(v_stream.get("avg_frame_rate"))
    cfr_ok = r_fps > 0.0 and abs(r_fps - avg_fps) <= 0.05

    cs = str(v_stream.get("color_space", "")).lower()
    cp = str(v_stream.get("color_primaries", "")).lower()
    ct = str(v_stream.get("color_transfer", "")).lower()
    cr = str(v_stream.get("color_range", "")).lower()
    color_ok = cs == "bt709" and cp == "bt709" and ct == "bt709" and cr in ("tv", "mpeg", "")

    sample_rate = int(a_stream.get("sample_rate", 0)) if a_stream and a_stream.get("sample_rate") else None
    raw_dur = v_stream.get("duration") or data.get("format", {}).get("duration")
    try:
        duration_s = float(raw_dur) if raw_dur not in (None, "N/A") else None
    except ValueError:
        duration_s = None
    return {
        "has_video": True,
        "codec_name": v_stream.get("codec_name"),
        "pix_fmt": v_stream.get("pix_fmt"),
        "width": int(v_stream.get("width", 0)),
        "height": int(v_stream.get("height", 0)),
        "duration_s": round(duration_s, 4) if duration_s is not None else None,
        "fps": round(r_fps, 4),
        "avg_fps": round(avg_fps, 4),
        "cfr_ok": cfr_ok,
        "color_space": cs or "unspecified",
        "color_primaries": cp or "unspecified",
        "color_transfer": ct or "unspecified",
        "color_range": cr or "unspecified",
        "color_ok": color_ok,
        "has_audio": a_stream is not None,
        "audio_sample_rate": sample_rate,
        "audio_codec": a_stream.get("codec_name") if a_stream else None,
    }


def _analyze_pse_rgb(raw: bytes, w: int, h: int, fps: float) -> dict:
    frame_bytes = w * h * 3
    n_frames = len(raw) // frame_bytes
    if n_frames < 2:
        return {"frames_analyzed": n_frames, "max_luma_flashes_per_s": 0, "max_red_flashes_per_s": 0, "violations": []}

    frames = np.frombuffer(raw[: n_frames * frame_bytes], dtype=np.uint8).reshape((n_frames, h, w, 3))
    rgb = frames.astype(np.float32) * (1.0 / 255.0)
    luma = 0.2126 * rgb[..., 0] + 0.7152 * rgb[..., 1] + 0.0722 * rgb[..., 2]
    rgb_sum = rgb[..., 0] + rgb[..., 1] + rgb[..., 2] + 1e-6
    sat_red = ((rgb[..., 0] / rgb_sum) >= 0.80) & ((rgb[..., 0] - np.maximum(rgb[..., 1], rgb[..., 2])) >= 0.25)

    dl = np.diff(luma, axis=0)
    dark_mask = np.minimum(luma[1:], luma[:-1]) < 0.80
    rise_areas = ((dl >= 0.20) & dark_mask).mean(axis=(1, 2))
    fall_areas = ((dl <= -0.20) & dark_mask).mean(axis=(1, 2))
    luma_events: list[tuple[int, int]] = [
        (i + 1, 1 if r >= 0.25 else -1)
        for i, (r, f) in enumerate(zip(rise_areas, fall_areas))
        if r >= 0.25 or f >= 0.25
    ]

    red_prev = sat_red[:-1]
    red_curr = sat_red[1:]
    red_in_areas = (red_curr & ~red_prev).mean(axis=(1, 2))
    red_out_areas = (red_prev & ~red_curr).mean(axis=(1, 2))
    red_events: list[tuple[int, int]] = [
        (i + 1, 1 if ri >= 0.25 else -1)
        for i, (ri, ro) in enumerate(zip(red_in_areas, red_out_areas))
        if ri >= 0.25 or ro >= 0.25
    ]

    def _count_flashes(events: list[tuple[int, int]]) -> tuple[int, list[int]]:
        """A flash is a pair of opposing transitions (rise+fall or fall+rise)."""
        flash_frames: list[int] = []
        last_dir = 0
        for f_idx, direction in events:
            if last_dir != 0 and direction == -last_dir:
                flash_frames.append(f_idx)
                last_dir = 0
            else:
                last_dir = direction
        win_f = max(1, int(round(fps)))
        max_rate = 0
        peak_frames: list[int] = []
        right = 0
        total = len(flash_frames)
        for left, f_idx in enumerate(flash_frames):
            while right < total and (flash_frames[right] - f_idx) < win_f:
                right += 1
            count = right - left
            if count > max_rate:
                max_rate = count
            if count > 3:
                peak_frames.append(f_idx)
        return max_rate, peak_frames

    max_luma_rate, luma_peak_frames = _count_flashes(luma_events)
    max_red_rate, red_peak_frames = _count_flashes(red_events)

    violations: list[dict] = []
    if max_luma_rate > 3:
        violations.append({
            "rule": "PSE_LUMINANCE_FLASH_VIOLATION",
            "frame": luma_peak_frames[0] if luma_peak_frames else 0,
            "flashes_per_s": max_luma_rate,
            "detail": f"Detected {max_luma_rate} luminance flashes/s (> 3 Hz ITU-R BT.1702 limit) over >=25% screen area.",
        })
    if max_red_rate > 3:
        violations.append({
            "rule": "PSE_SATURATED_RED_FLASH_VIOLATION",
            "frame": red_peak_frames[0] if red_peak_frames else 0,
            "flashes_per_s": max_red_rate,
            "detail": f"Detected {max_red_rate} saturated-red flashes/s (> 3 Hz ITU-R BT.1702 limit) over >=25% screen area.",
        })

    return {
        "frames_analyzed": n_frames,
        "fps": round(fps, 3),
        "max_luma_flashes_per_s": max_luma_rate,
        "max_red_flashes_per_s": max_red_rate,
        "violations": violations,
    }


def check_pse_flashes(mp4_path: Path, fps: float | None = None) -> dict:
    """ITU-R BT.1702-3 photosensitive epilepsy flash detector (>3 flashes/s over >=25% frame area)."""
    if fps is None or fps <= 0:
        probe = check_container_and_color(mp4_path)
        fps = float(probe.get("fps", 30.0) or 30.0)
    w, h = 160, 90
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-i",
        str(mp4_path),
        "-an",
        "-sn",
        "-dn",
        "-vf",
        f"scale={w}:{h}:flags=fast_bilinear",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "pipe:1",
    ]
    proc = subprocess.run(cmd, capture_output=True, check=True)
    return _analyze_pse_rgb(proc.stdout, w, h, fps)


def _parse_defect_outputs(
    stderr: str,
    brng_text: str,
    *,
    mp4_path: Path,
    duration_s: float | None,
    min_freeze_s: float,
    brng_threshold: float,
) -> dict:
    blacks = [
        {"start_s": float(m.group("start")), "end_s": float(m.group("end")), "duration_s": float(m.group("dur"))}
        for m in _BLACK_RE.finditer(stderr)
    ]
    freeze_starts = [float(m.group("start")) for m in _FREEZE_START_RE.finditer(stderr)]
    freeze_durs = [float(m.group("dur")) for m in _FREEZE_DUR_RE.finditer(stderr)]
    freezes = [
        {"start_s": s, "duration_s": d}
        for s, d in zip(freeze_starts, freeze_durs)
    ]
    if len(freeze_starts) > len(freeze_durs):
        clip_dur = duration_s
        if clip_dur is None:
            clip_dur = check_container_and_color(mp4_path).get("duration_s")
        if clip_dur is not None:
            tail_start = freeze_starts[-1]
            tail_dur = max(0.0, float(clip_dur) - tail_start)
            if tail_dur >= min_freeze_s - 1e-3:
                freezes.append({"start_s": tail_start, "duration_s": round(tail_dur, 4), "to_eof": True})

    brng_vals = [float(m.group("brng")) for m in _BRNG_RE.finditer(brng_text)]
    max_brng = max(brng_vals) if brng_vals else 0.0
    out_of_gamut_frames = sum(1 for v in brng_vals if v > brng_threshold)
    return {
        "black_intervals": blacks,
        "freeze_intervals": freezes,
        "max_brng_ratio": round(max_brng, 5),
        "out_of_gamut_frames": out_of_gamut_frames,
    }


def check_visual_defects(
    mp4_path: Path,
    *,
    duration_s: float | None = None,
    min_freeze_s: float = 2.0,
    brng_threshold: float = 0.02,
) -> dict:
    """Detect black frames, frozen frames (including freezes reaching EOF), and broadcast out-of-gamut clipping."""
    cmd = [
        "ffmpeg",
        "-hide_banner",
        "-i",
        str(mp4_path),
        "-an",
        "-sn",
        "-dn",
        "-vf",
        (
            f"scale=w='min(iw,360)':h=-2:flags=neighbor,"
            f"blackdetect=d=0.15:pix_th=0.05,freezedetect=n=0.001:d={min_freeze_s},"
            "signalstats=stat=brng,metadata=mode=print:file=-:key=lavfi.signalstats.BRNG"
        ),
        "-f",
        "null",
        "-",
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    return _parse_defect_outputs(
        proc.stderr,
        proc.stdout,
        mp4_path=mp4_path,
        duration_s=duration_s,
        min_freeze_s=min_freeze_s,
        brng_threshold=brng_threshold,
    )


def _check_pse_and_defects_single_pass(
    mp4_path: Path,
    *,
    fps: float,
    duration_s: float | None,
    min_freeze_s: float = 2.0,
    brng_threshold: float = 0.02,
) -> tuple[dict, dict]:
    """Decode video stream once to compute both ITU-R BT.1702 PSE and visual defect telemetry."""
    w, h = 160, 90
    with tempfile.TemporaryDirectory() as td:
        brng_file = Path(td) / "brng.txt"
        escaped_path = str(brng_file).replace("\\", "/").replace(":", "\\:")
        fc = (
            "[0:v]split=2[vp][vd];"
            f"[vp]scale={w}:{h}:flags=fast_bilinear,format=rgb24[out_p];"
            f"[vd]scale=w='min(iw,360)':h=-2:flags=neighbor,"
            f"blackdetect=d=0.15:pix_th=0.05,freezedetect=n=0.001:d={min_freeze_s},"
            f"signalstats=stat=brng,metadata=mode=print:file='{escaped_path}':key=lavfi.signalstats.BRNG[out_d]"
        )
        cmd = [
            "ffmpeg",
            "-hide_banner",
            "-i",
            str(mp4_path),
            "-an",
            "-sn",
            "-dn",
            "-filter_complex",
            fc,
            "-map",
            "[out_p]",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "pipe:1",
            "-map",
            "[out_d]",
            "-f",
            "null",
            "-",
        ]
        proc = subprocess.run(cmd, capture_output=True, check=False)
        pse = _analyze_pse_rgb(proc.stdout, w, h, fps)
        brng_text = brng_file.read_text(encoding="utf-8", errors="ignore") if brng_file.is_file() else ""
        defects = _parse_defect_outputs(
            proc.stderr.decode("utf-8", errors="ignore"),
            brng_text,
            mp4_path=mp4_path,
            duration_s=duration_s,
            min_freeze_s=min_freeze_s,
            brng_threshold=brng_threshold,
        )
        return pse, defects


def _measure_ebur128(path: Path) -> dict | None:
    cmd = [
        "ffmpeg",
        "-hide_banner",
        "-i",
        str(path),
        "-vn",
        "-sn",
        "-dn",
        "-af",
        "ebur128=peak=true",
        "-f",
        "null",
        "-",
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    tail = proc.stderr[-3000:]
    i_matches = _EBUR_I_RE.findall(tail)
    lra_matches = _EBUR_LRA_RE.findall(tail)
    tp_matches = _EBUR_TP_RE.findall(tail)
    if not i_matches:
        return None
    return {
        "integrated_lufs": float(i_matches[-1]),
        "lra_lu": float(lra_matches[-1]) if lra_matches else 0.0,
        "true_peak_dbfs": float(tp_matches[-1]) if tp_matches else -99.0,
    }


def check_audio_profile(
    mp4_path: Path,
    profile_name: str | LoudnessSpec = "social_youtube",
    *,
    loudness_spec: LoudnessSpec | None = None,
    stems: list[Path] | None = None,
    allow_no_audio: bool = False,
    probe: dict | None = None,
) -> dict:
    """Measure ITU-R BS.1770 integrated LUFS, LRA, True Peak, and optional stem-sum delta."""
    if loudness_spec is not None:
        spec = loudness_spec
    elif isinstance(profile_name, LoudnessSpec):
        spec = profile_name
    else:
        spec = resolve_loudness_spec(override_profile=profile_name)

    probe = probe if probe is not None else check_container_and_color(mp4_path)
    if not probe.get("has_audio"):
        return {
            "profile": spec.name,
            "target_lufs": spec.target_lufs,
            "min_lufs": spec.min_lufs,
            "max_lufs": spec.max_lufs,
            "max_true_peak_db": spec.max_true_peak_db,
            "has_audio": False,
            "passed": bool(allow_no_audio),
            "violations": [] if allow_no_audio else [{"rule": "missing_audio_stream", "detail": "No audio stream present."}],
        }

    ebur = _measure_ebur128(mp4_path)
    if ebur is None:
        return {
            "profile": spec.name,
            "target_lufs": spec.target_lufs,
            "min_lufs": spec.min_lufs,
            "max_lufs": spec.max_lufs,
            "max_true_peak_db": spec.max_true_peak_db,
            "has_audio": True,
            "passed": False,
            "violations": [{"rule": "AUDIO_LOUDNESS_OUT_OF_RANGE", "detail": "Failed to measure EBU R128 loudness."}],
        }

    violations: list[dict] = []
    lufs = ebur["integrated_lufs"]
    tp = ebur["true_peak_dbfs"]
    if not (spec.min_lufs <= lufs <= spec.max_lufs):
        violations.append({
            "rule": "AUDIO_LOUDNESS_OUT_OF_RANGE",
            "detail": f"Integrated {lufs:.2f} LUFS outside {spec.name} [{spec.min_lufs}, {spec.max_lufs}] LUFS.",
        })
    if tp > spec.max_true_peak_db + 1e-3:
        violations.append({
            "rule": "AUDIO_TRUE_PEAK_EXCEEDED",
            "detail": f"True peak {tp:.2f} dBTP exceeds {spec.name} ceiling {spec.max_true_peak_db} dBTP.",
        })

    stem_sum_delta_lu: float | None = None
    if stems:
        inputs: list[str] = []
        for s in stems:
            inputs.extend(["-i", str(s)])
        amix = f"amix=inputs={len(stems)}:duration=longest:normalize=0,ebur128=peak=true"
        proc = subprocess.run(
            ["ffmpeg", "-hide_banner", *inputs, "-filter_complex", amix, "-f", "null", "-"],
            capture_output=True,
            text=True,
            check=False,
        )
        m = _EBUR_I_RE.findall(proc.stderr[-3000:])
        if m:
            stem_lufs = float(m[-1])
            stem_sum_delta_lu = round(abs(lufs - stem_lufs), 3)
            if stem_sum_delta_lu > 0.5:
                violations.append({
                    "rule": "AUDIO_STEM_SUM_MISMATCH",
                    "detail": f"Master ({lufs:.2f} LUFS) vs stem sum ({stem_lufs:.2f} LUFS) differs by {stem_sum_delta_lu:.2f} LU (> 0.5 LU).",
                })

    return {
        "profile": spec.name,
        "target_lufs": spec.target_lufs,
        "min_lufs": spec.min_lufs,
        "max_lufs": spec.max_lufs,
        "max_true_peak_db": spec.max_true_peak_db,
        "has_audio": True,
        "integrated_lufs": lufs,
        "lra_lu": ebur["lra_lu"],
        "true_peak_dbfs": tp,
        "stem_sum_delta_lu": stem_sum_delta_lu,
        "passed": len(violations) == 0,
        "violations": violations,
    }


def check_perceptual_regression(reference_mp4: Path, candidate_mp4: Path) -> dict:
    """Compute SSIM and PSNR (always) plus libvmaf when compiled into local FFmpeg."""
    cmd = [
        "ffmpeg",
        "-hide_banner",
        "-i",
        str(candidate_mp4),
        "-i",
        str(reference_mp4),
        "-lavfi",
        "[0:v][1:v]ssim;[0:v][1:v]psnr",
        "-f",
        "null",
        "-",
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    ssim_m = _SSIM_RE.search(proc.stderr)
    psnr_m = _PSNR_RE.search(proc.stderr)
    ssim_val = float(ssim_m.group("ssim")) if ssim_m else 0.0
    psnr_raw = psnr_m.group("psnr") if psnr_m else "0.0"
    psnr_val = float("inf") if psnr_raw == "inf" else float(psnr_raw)

    vmaf_available = _has_ffmpeg_filter("libvmaf")
    vmaf_val: float | None = None
    if vmaf_available:
        v_proc = subprocess.run(
            [
                "ffmpeg",
                "-hide_banner",
                "-i",
                str(candidate_mp4),
                "-i",
                str(reference_mp4),
                "-lavfi",
                "libvmaf",
                "-f",
                "null",
                "-",
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        vm = _VMAF_RE.search(v_proc.stderr)
        if vm:
            vmaf_val = float(vm.group("vmaf"))

    return {
        "ssim": round(ssim_val, 6),
        "psnr": "inf" if math.isinf(psnr_val) else round(psnr_val, 3),
        "vmaf_available": vmaf_available,
        "vmaf": round(vmaf_val, 3) if vmaf_val is not None else None,
    }


def render_review_artifacts(
    mp4_path: Path,
    out_dir: Path,
    *,
    reference_mp4: Path | None = None,
    split_screen_out: Path | None = None,
) -> dict:
    """Render 4-panel broadcast video scopes PNG and optional A/B split-screen comparison MP4."""
    out_dir.mkdir(parents=True, exist_ok=True)
    scopes_png = out_dir / "scopes.png"
    fc = (
        "[0:v]split=4[v1][v2][v3][v4];"
        "[v1]waveform=mode=column:display=overlay:filter=lowpass,scale=480:270,format=rgb24[wf];"
        "[v2]waveform=mode=column:display=parade:components=7,scale=480:270,format=rgb24[pr];"
        "[v3]vectorscope=mode=color3:graticule=green,scale=480:270,format=rgb24[vs];"
        "[v4]histogram=display_mode=parade,scale=480:270,format=rgb24[hg];"
        "[wf][pr]hstack=inputs=2[top];[vs][hg]hstack=inputs=2[bot];[top][bot]vstack=inputs=2[out]"
    )
    subprocess.run(
        [
            "ffmpeg",
            "-y",
            "-v",
            "error",
            "-i",
            str(mp4_path),
            "-filter_complex",
            fc,
            "-map",
            "[out]",
            "-frames:v",
            "1",
            str(scopes_png),
        ],
        check=True,
    )

    artifacts: dict[str, str] = {"scopes_png": str(scopes_png)}
    if reference_mp4 is not None and split_screen_out is not None:
        split_screen_out.parent.mkdir(parents=True, exist_ok=True)
        ab_fc = (
            "[0:v]crop=iw/2:ih:0:0[left];"
            "[1:v]crop=iw/2:ih:iw/2:0[right];"
            "[left][right]hstack=inputs=2,drawbox=x=iw/2-1:y=0:w=2:h=ih:color=yellow:t=fill[ab]"
        )
        subprocess.run(
            [
                "ffmpeg",
                "-y",
                "-v",
                "error",
                "-i",
                str(reference_mp4),
                "-i",
                str(mp4_path),
                "-filter_complex",
                ab_fc,
                "-map",
                "[ab]",
                "-c:v",
                "libx264",
                "-crf",
                "18",
                "-pix_fmt",
                "yuv420p",
                str(split_screen_out),
            ],
            check=True,
        )
        artifacts["split_screen_mp4"] = str(split_screen_out)
    return artifacts


def _check_brand_format(container: dict, brand_id: str, fmt: BrandFormat) -> list[dict]:
    failures: list[dict] = []
    actual_w = int(container.get("width", 0) or 0)
    actual_h = int(container.get("height", 0) or 0)
    actual_fps = float(container.get("fps", 0.0) or 0.0)
    if actual_w != fmt.width or actual_h != fmt.height:
        failures.append({
            "rule": "BRAND_FORMAT_RESOLUTION_MISMATCH",
            "detail": (
                f"Video dimensions {actual_w}x{actual_h} do not match Brand '{brand_id}' "
                f"format corridor {fmt.width}x{fmt.height} ({fmt.aspect_ratio})."
            ),
        })
    if abs(actual_fps - float(fmt.fps)) > 0.05:
        failures.append({
            "rule": "BRAND_FORMAT_FPS_MISMATCH",
            "detail": (
                f"Video frame rate {actual_fps:.3f} fps does not match Brand '{brand_id}' "
                f"format corridor {fmt.fps} fps."
            ),
        })
    return failures


def run_studio_qc(
    mp4_path: Path,
    *,
    brand: BrandGuardrails | str | None = "studio-default",
    repo_root: Path = REPO_ROOT,
    audio_profile: str | None = None,
    reference_mp4: Path | None = None,
    stems: list[Path] | None = None,
    allow_no_audio: bool = False,
    render_scopes_dir: Path | None = None,
    split_screen_out: Path | None = None,
    min_ssim: float = 0.92,
) -> dict:
    """Execute full studio QC battery and emit structured report with hard_failures & advisories."""
    guardrails = resolve_brand(brand, repo_root=repo_root)
    loudness_spec = resolve_loudness_spec(guardrails, override_profile=audio_profile)

    container = check_container_and_color(mp4_path)
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        vis_fut = pool.submit(
            _check_pse_and_defects_single_pass,
            mp4_path,
            fps=container.get("fps") or 30.0,
            duration_s=container.get("duration_s"),
        )
        audio_fut = pool.submit(
            check_audio_profile,
            mp4_path,
            loudness_spec=loudness_spec,
            stems=stems,
            allow_no_audio=allow_no_audio,
            probe=container,
        )
        perc_fut = (
            pool.submit(check_perceptual_regression, reference_mp4, mp4_path)
            if reference_mp4 is not None
            else None
        )
        art_fut = (
            pool.submit(
                render_review_artifacts,
                mp4_path,
                render_scopes_dir,
                reference_mp4=reference_mp4,
                split_screen_out=split_screen_out,
            )
            if render_scopes_dir is not None
            else None
        )
        pse, defects = vis_fut.result()
        audio = audio_fut.result()
        perceptual = perc_fut.result() if perc_fut is not None else None
        artifacts = art_fut.result() if art_fut is not None else {}

    hard_failures: list[dict] = []
    advisories: list[dict] = []

    if guardrails.format is not None and not guardrails.is_neutral_default:
        hard_failures.extend(_check_brand_format(container, guardrails.brand_id, guardrails.format))

    for v in pse["violations"]:
        hard_failures.append({"rule": v["rule"], "frame": v.get("frame"), "detail": v["detail"]})
    if not container.get("cfr_ok"):
        hard_failures.append({
            "rule": "NON_CFR_TIMESTAMPS",
            "detail": f"Variable frame rate detected (r_fps={container.get('fps')}, avg_fps={container.get('avg_fps')}).",
        })
    if not container.get("color_ok"):
        advisories.append({
            "rule": "COLOR_METADATA_NON_BT709",
            "detail": f"Non-BT.709 color tags: {container.get('color_space')}/{container.get('color_primaries')}/{container.get('color_transfer')}.",
        })
    if container.get("has_audio") and container.get("audio_sample_rate") not in (None, 48000):
        advisories.append({
            "rule": "AUDIO_SAMPLE_RATE_MISMATCH",
            "detail": f"Audio sample rate {container.get('audio_sample_rate')} Hz (studio target 48000 Hz).",
        })
    for b in defects["black_intervals"]:
        hard_failures.append({
            "rule": "BLACK_FRAME_DEFECT",
            "detail": f"Black interval {b['start_s']:.2f}s..{b['end_s']:.2f}s ({b['duration_s']:.2f}s).",
        })
    for frz in defects["freeze_intervals"]:
        advisories.append({
            "rule": "FROZEN_FRAME_DEFECT",
            "detail": f"Frozen interval at {frz['start_s']:.2f}s ({frz['duration_s']:.2f}s).",
        })
    if defects.get("out_of_gamut_frames", 0) > 0:
        entry = {
            "rule": "OUT_OF_GAMUT_CLIPPING",
            "detail": (
                f"Broadcast-range clipping detected on {defects['out_of_gamut_frames']} frame(s) "
                f"(max BRNG ratio {defects['max_brng_ratio']:.3f})."
            ),
        }
        if defects.get("max_brng_ratio", 0.0) >= 0.05:
            hard_failures.append(entry)
        else:
            advisories.append(entry)
    for av in audio.get("violations", []):
        hard_failures.append({"rule": av["rule"], "detail": av["detail"]})
    if perceptual is not None and perceptual["ssim"] < min_ssim:
        hard_failures.append({
            "rule": "PERCEPTUAL_SSIM_REGRESSION",
            "detail": f"SSIM {perceptual['ssim']:.4f} dropped below floor {min_ssim:.4f}.",
        })

    brand_format_summary = (
        {
            "aspect_ratio": guardrails.format.aspect_ratio,
            "width": guardrails.format.width,
            "height": guardrails.format.height,
            "fps": guardrails.format.fps,
        }
        if guardrails.format is not None
        else None
    )

    return {
        "status": "FAIL" if hard_failures else "PASS",
        "brand": guardrails.brand_id,
        "brand_format": brand_format_summary,
        "file": str(mp4_path),
        "container_color": container,
        "pse": pse,
        "visual_defects": defects,
        "audio": audio,
        "perceptual": perceptual,
        "review_artifacts": artifacts,
        "hard_failures": hard_failures,
        "advisories": advisories,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Run studio broadcast QC gate on a rendered video.")
    parser.add_argument("video", type=Path)
    parser.add_argument("--brand", type=str, default="studio-default", help="Brand ID (or 'studio-default')")
    parser.add_argument("--repo-root", type=Path, default=REPO_ROOT, help="Repository root containing brands/")
    parser.add_argument(
        "--audio-profile",
        choices=tuple(sorted(NAMED_LOUDNESS_PROFILES.keys())),
        default=None,
        help="Optional explicit loudness preset override (defaults to Brand loudness corridor)",
    )
    parser.add_argument("--reference", type=Path, default=None)
    parser.add_argument("--stem", type=Path, action="append", default=[])
    parser.add_argument("--allow-no-audio", action="store_true")
    parser.add_argument("--scopes-dir", type=Path, default=None)
    parser.add_argument("--split-screen-out", type=Path, default=None)
    parser.add_argument("--json-out", type=Path, default=None)
    args = parser.parse_args(argv)

    report = run_studio_qc(
        args.video,
        brand=args.brand,
        repo_root=args.repo_root,
        audio_profile=args.audio_profile,
        reference_mp4=args.reference,
        stems=args.stem or None,
        allow_no_audio=args.allow_no_audio,
        render_scopes_dir=args.scopes_dir,
        split_screen_out=args.split_screen_out,
    )
    rendered = json.dumps(report, indent=2)
    if args.json_out:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(rendered + "\n", encoding="utf-8")
    print(rendered)
    return 0 if report["status"] == "PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())
