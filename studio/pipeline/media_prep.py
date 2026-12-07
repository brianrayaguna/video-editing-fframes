#!/usr/bin/env python3
"""Offline FFmpeg footage & archival preparation CLI (CFR retiming, optical flow, restoration, aspect fit).

All commands enforce explicit BT.709 color tagging, even pixel dimensions for yuv420p,
and distortion-free aspect conversion (never stretching pixels).
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

BT709_FLAGS = [
    "-colorspace",
    "bt709",
    "-color_primaries",
    "bt709",
    "-color_trc",
    "bt709",
    "-color_range",
    "tv",
]


def _even(n: int) -> int:
    v = max(2, int(n))
    return v - (v % 2)


def _codec_flags_for(dst: Path) -> list[str]:
    if dst.suffix.lower() == ".mov":
        return [
            "-c:v",
            "prores_ks",
            "-profile:v",
            "3",
            "-pix_fmt",
            "yuv422p10le",
            *BT709_FLAGS,
            "-c:a",
            "pcm_s24le",
            "-ar",
            "48000",
        ]
    return [
        "-c:v",
        "libx264",
        "-crf",
        "18",
        "-preset",
        "medium",
        "-pix_fmt",
        "yuv420p",
        *BT709_FLAGS,
        "-movflags",
        "+faststart",
        "-c:a",
        "aac",
        "-b:a",
        "256k",
        "-ar",
        "48000",
    ]


def _atempo_chain(speed: float) -> str:
    """Build a valid cascaded FFmpeg `atempo` chain (each stage within [0.5, 2.0])."""
    stages: list[str] = []
    rem = max(0.1, min(16.0, float(speed)))
    while rem > 2.0 + 1e-6:
        stages.append("atempo=2.0")
        rem /= 2.0
    while rem < 0.5 - 1e-6:
        stages.append("atempo=0.5")
        rem /= 0.5
    stages.append(f"atempo={rem:.5f}")
    return ",".join(stages)


def build_audio_retime_cmd(
    src: Path,
    dst: Path,
    *,
    speed: float = 1.0,
    sample_rate: int = 48000,
    channels: int | None = None,
) -> list[str]:
    """Build an FFmpeg command retiming an audio-only asset with pitch-preserving `atempo`."""
    spd = max(0.1, min(16.0, float(speed)))
    sr = max(8000, int(sample_rate))
    cmd = ["ffmpeg", "-y", "-v", "error", "-i", str(src), "-vn"]
    if abs(spd - 1.0) > 1e-4:
        cmd.extend(["-af", _atempo_chain(spd)])
    if channels is not None:
        cmd.extend(["-ac", str(max(1, int(channels)))])
    cmd.extend(["-ar", str(sr)])
    if dst.suffix.lower() == ".wav":
        cmd.extend(["-c:a", "pcm_s24le"])
    else:
        cmd.extend(["-c:a", "aac", "-b:a", "256k"])
    cmd.append(str(dst))
    return cmd


def build_cfr_retime_cmd(
    src: Path,
    dst: Path,
    fps: float,
    *,
    optical_flow: bool = False,
    speed: float = 1.0,
) -> list[str]:
    """Build an FFmpeg command converting footage to constant frame rate (CFR) with optional optical flow."""
    target_fps = max(1.0, float(fps))
    spd = max(0.1, min(16.0, float(speed)))
    filters: list[str] = []
    audio_args: list[str] = []
    if abs(spd - 1.0) > 1e-4:
        filters.append(f"setpts=PTS/{spd:.5f}")
        audio_args.extend(["-af", _atempo_chain(spd)])
    if optical_flow:
        filters.append(f"minterpolate=fps={target_fps:.3f}:mi_mode=mci:mc_mode=aobmc:me_mode=bidir:vsbmc=1")
    else:
        filters.append(f"fps={target_fps:.3f}")
    return [
        "ffmpeg",
        "-y",
        "-v",
        "error",
        "-i",
        str(src),
        "-vf",
        ",".join(filters),
        *audio_args,
        "-fps_mode",
        "cfr",
        *_codec_flags_for(dst),
        str(dst),
    ]


def build_archival_restore_cmd(
    src: Path,
    dst: Path,
    *,
    deinterlace: bool = True,
    deflicker: bool = True,
    denoise: bool = True,
) -> list[str]:
    """Build an FFmpeg command restoring archival footage (bwdif deinterlace, deflicker, hqdn3d denoise)."""
    filters: list[str] = []
    if deinterlace:
        filters.append("bwdif=mode=send_frame:parity=auto:deint=interlaced")
    if deflicker:
        filters.append("deflicker=mode=pm:size=5")
    if denoise:
        filters.append("hqdn3d=3.0:2.5:4.0:3.0")
    if not filters:
        filters.append("null")
    return [
        "ffmpeg",
        "-y",
        "-v",
        "error",
        "-i",
        str(src),
        "-vf",
        ",".join(filters),
        *_codec_flags_for(dst),
        str(dst),
    ]


def build_aspect_fit_cmd(
    src: Path,
    dst: Path,
    width: int,
    height: int,
    mode: str = "pillarbox_blur",
) -> list[str]:
    """Build an FFmpeg command fitting mismatched aspect ratios (e.g. 4:3 -> 16:9/9:16) with zero stretching."""
    w = _even(width)
    h = _even(height)
    if mode == "pillarbox_blur":
        fc = (
            f"[0:v]scale=trunc(iw*sar/2)*2:trunc(ih/2)*2,setsar=1,split=2[bg][fg];"
            f"[bg]scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h},boxblur=24:4,eq=brightness=-0.12[b];"
            f"[fg]scale={w}:{h}:force_original_aspect_ratio=decrease[f];"
            f"[b][f]overlay=(W-w)/2:(H-h)/2,setsar=1[vout]"
        )
        return [
            "ffmpeg",
            "-y",
            "-v",
            "error",
            "-i",
            str(src),
            "-filter_complex",
            fc,
            "-map",
            "[vout]",
            "-map",
            "0:a?",
            *_codec_flags_for(dst),
            str(dst),
        ]
    if mode == "cover_crop":
        vf = f"scale=trunc(iw*sar/2)*2:trunc(ih/2)*2,setsar=1,scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h},setsar=1"
        return [
            "ffmpeg",
            "-y",
            "-v",
            "error",
            "-i",
            str(src),
            "-vf",
            vf,
            *_codec_flags_for(dst),
            str(dst),
        ]
    raise ValueError(f"unsupported aspect fit mode: {mode!r} (expected 'pillarbox_blur' or 'cover_crop')")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Studio FFmpeg archival restoration and retiming CLI.")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_retime = sub.add_parser("retime", help="Convert to CFR with optional optical flow / speed")
    p_retime.add_argument("src", type=Path)
    p_retime.add_argument("dst", type=Path)
    p_retime.add_argument("--fps", type=float, default=30.0)
    p_retime.add_argument("--speed", type=float, default=1.0)
    p_retime.add_argument("--optical-flow", action="store_true")
    p_retime.add_argument("--dry-run", action="store_true")

    p_aretime = sub.add_parser("retime-audio", help="Retime audio-only track with pitch-preserving atempo")
    p_aretime.add_argument("src", type=Path)
    p_aretime.add_argument("dst", type=Path)
    p_aretime.add_argument("--speed", type=float, default=1.0)
    p_aretime.add_argument("--sample-rate", type=int, default=48000)
    p_aretime.add_argument("--channels", type=int, default=None)
    p_aretime.add_argument("--dry-run", action="store_true")

    p_rest = sub.add_parser("restore", help="Deinterlace, deflicker, and denoise archival media")
    p_rest.add_argument("src", type=Path)
    p_rest.add_argument("dst", type=Path)
    p_rest.add_argument("--no-deinterlace", action="store_true")
    p_rest.add_argument("--no-deflicker", action="store_true")
    p_rest.add_argument("--no-denoise", action="store_true")
    p_rest.add_argument("--dry-run", action="store_true")

    p_fit = sub.add_parser("fit-aspect", help="Reframe aspect ratio without stretching")
    p_fit.add_argument("src", type=Path)
    p_fit.add_argument("dst", type=Path)
    p_fit.add_argument("--width", type=int, required=True)
    p_fit.add_argument("--height", type=int, required=True)
    p_fit.add_argument("--mode", choices=("pillarbox_blur", "cover_crop"), default="pillarbox_blur")
    p_fit.add_argument("--dry-run", action="store_true")

    args = parser.parse_args(argv)
    if args.cmd == "retime":
        cmd = build_cfr_retime_cmd(
            args.src, args.dst, fps=args.fps, optical_flow=args.optical_flow, speed=args.speed
        )
    elif args.cmd == "retime-audio":
        cmd = build_audio_retime_cmd(
            args.src, args.dst, speed=args.speed, sample_rate=args.sample_rate, channels=args.channels
        )
    elif args.cmd == "restore":
        cmd = build_archival_restore_cmd(
            args.src,
            args.dst,
            deinterlace=not args.no_deinterlace,
            deflicker=not args.no_deflicker,
            denoise=not args.no_denoise,
        )
    else:
        cmd = build_aspect_fit_cmd(args.src, args.dst, args.width, args.height, mode=args.mode)

    if args.dry_run:
        print(" ".join(cmd))
        return 0
    args.dst.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(cmd, check=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
