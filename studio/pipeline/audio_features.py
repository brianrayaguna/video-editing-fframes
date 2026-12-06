#!/usr/bin/env python3
"""Offline deterministic audio-reactive feature extractor (RMS envelope, 4-band FFT, onsets).

Outputs JSON conforming directly to `fframes_studio_kit::audio_reactive::AudioReactiveTrack`.
Uses Python 3 stdlib + NumPy + FFmpeg only.
"""

from __future__ import annotations

import argparse
import json
import math
import subprocess
import sys
from pathlib import Path

import numpy as np

SAMPLE_RATE = 48000
BANDS_HZ = {
    "sub": (20.0, 120.0),
    "low": (120.0, 300.0),
    "mid": (300.0, 3500.0),
    "high": (3500.0, 12000.0),
}


def _decode_mono_f32(audio_path: Path, sample_rate: int = SAMPLE_RATE) -> np.ndarray:
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-i",
        str(audio_path),
        "-ac",
        "1",
        "-ar",
        str(sample_rate),
        "-f",
        "f32le",
        "pipe:1",
    ]
    proc = subprocess.run(cmd, capture_output=True, check=True)
    if not proc.stdout:
        return np.zeros(0, dtype=np.float32)
    return np.frombuffer(proc.stdout, dtype=np.float32)


def extract_audio_features(audio_path: Path, fps: int = 30) -> dict:
    """Extract per-frame normalized RMS, 4-band FFT energies, spectral-flux onsets, and BPM."""
    if fps <= 0:
        raise ValueError("fps must be > 0")
    samples = _decode_mono_f32(audio_path, SAMPLE_RATE)
    if samples.size == 0:
        return {"fps": fps, "onset_frames": [], "estimated_bpm": None, "frames": []}

    hop = max(1, int(round(SAMPLE_RATE / float(fps))))
    n_frames = max(1, int(round(samples.size / float(hop))))
    fft_size = 1
    while fft_size < max(1024, hop):
        fft_size <<= 1
    window = np.hanning(fft_size).astype(np.float32)
    freqs = np.fft.rfftfreq(fft_size, d=1.0 / SAMPLE_RATE)
    band_masks = {
        name: (freqs >= lo) & (freqs < hi) for name, (lo, hi) in BANDS_HZ.items()
    }

    raw_rms = np.zeros(n_frames, dtype=np.float64)
    raw_bands = {k: np.zeros(n_frames, dtype=np.float64) for k in BANDS_HZ}
    flux = np.zeros(n_frames, dtype=np.float64)
    prev_mag: np.ndarray | None = None

    for idx in range(n_frames):
        start = idx * hop
        end = min(samples.size, start + hop)
        chunk = samples[start:end]
        if chunk.size > 0:
            raw_rms[idx] = float(np.sqrt(np.mean(chunk.astype(np.float64) ** 2)))
        buf = np.zeros(fft_size, dtype=np.float32)
        seg = samples[start : min(samples.size, start + fft_size)]
        buf[: seg.size] = seg
        spec = np.abs(np.fft.rfft(buf * window))
        if prev_mag is not None:
            diff = spec - prev_mag
            flux[idx] = float(np.sum(np.maximum(diff, 0.0)))
        prev_mag = spec
        for name, mask in band_masks.items():
            if np.any(mask):
                raw_bands[name][idx] = float(np.sqrt(np.mean(spec[mask] ** 2)))

    max_rms = float(np.max(raw_rms)) if raw_rms.size else 0.0
    max_band_global = max(
        (float(np.max(arr)) for arr in raw_bands.values()), default=0.0
    )

    frames: list[dict] = []
    for idx in range(n_frames):
        rms_val = (raw_rms[idx] / max_rms) if max_rms > 1e-9 else 0.0
        row = {"rms": round(float(rms_val), 5)}
        for name in ("sub", "low", "mid", "high"):
            val = (raw_bands[name][idx] / max_band_global) if max_band_global > 1e-9 else 0.0
            row[name] = round(float(val), 5)
        frames.append(row)

    onset_frames: list[int] = []
    max_flux = float(np.max(flux)) if flux.size else 0.0
    if max_flux > 1e-6 and max_rms > 1e-6:
        norm_flux = flux / max_flux
        win_half = max(3, int(round(fps * 0.25)))
        min_gap = max(4, int(round(fps * 0.13)))
        last_onset = -min_gap
        for idx in range(1, n_frames):
            lo = max(0, idx - win_half)
            hi = min(n_frames, idx + win_half + 1)
            local_med = float(np.median(norm_flux[lo:hi]))
            thresh = max(0.18, local_med * 1.8)
            is_peak = norm_flux[idx] >= thresh and norm_flux[idx] >= norm_flux[idx - 1]
            if idx + 1 < n_frames:
                is_peak = is_peak and norm_flux[idx] >= norm_flux[idx + 1]
            if is_peak and (idx - last_onset) >= min_gap:
                onset_frames.append(idx)
                last_onset = idx

    estimated_bpm: float | None = None
    if len(onset_frames) >= 2:
        gaps_s = [
            (onset_frames[i] - onset_frames[i - 1]) / float(fps)
            for i in range(1, len(onset_frames))
            if (onset_frames[i] - onset_frames[i - 1]) > 0
        ]
        if gaps_s:
            med_gap = float(np.median(gaps_s))
            if med_gap > 1e-3:
                bpm = 60.0 / med_gap
                while bpm < 60.0:
                    bpm *= 2.0
                while bpm > 190.0:
                    bpm *= 0.5
                if math.isfinite(bpm):
                    estimated_bpm = round(bpm, 2)

    return {
        "fps": int(fps),
        "onset_frames": onset_frames,
        "estimated_bpm": estimated_bpm,
        "frames": frames,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Extract deterministic audio-reactive JSON features.")
    parser.add_argument("--audio", required=True, type=Path, help="Input audio/video file")
    parser.add_argument("--fps", type=int, default=30, help="Target video FPS")
    parser.add_argument("--out", required=True, type=Path, help="Output JSON path")
    args = parser.parse_args(argv)

    payload = extract_audio_features(args.audio, fps=args.fps)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
