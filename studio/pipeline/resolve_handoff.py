#!/usr/bin/env python3
"""DaVinci Resolve OpenTimelineIO (.otiod / .otioz / .otio) handoff packager.

Probes rendered media with ffprobe, validates FPS and frame coverage against
`director_ir.json`, optionally transcodes masters to 10-bit BT.709 ProRes 422 HQ
(converting BT.601 -> BT.709 cleanly without color shift), invokes
`fframes-director export-otio`, and assembles a portable `.otiod` directory bundle
or uncompressed `.otioz` archive ready for DaVinci Resolve 18.5 / 19 / 20.
"""

from __future__ import annotations

import argparse
import json
import math
import os
import shutil
import subprocess
import sys
import zipfile
from dataclasses import asdict, dataclass
from fractions import Fraction
from pathlib import Path
from typing import Callable

REPO_ROOT = Path(__file__).resolve().parents[2]
OTIOD_VERSION = "1.0.0"


@dataclass(frozen=True)
class MediaProbeInfo:
    path: str
    codec_name: str | None
    pix_fmt: str | None
    width: int | None
    height: int | None
    fps: float | None
    frame_count: int | None
    duration_s: float | None
    color_primaries: str | None
    color_transfer: str | None
    color_space: str | None
    audio_sample_rate: int | None
    audio_channels: int | None


def _parse_rate(rate_str: str | None) -> float | None:
    if not rate_str or rate_str in ("0/0", "N/A"):
        return None
    try:
        frac = Fraction(rate_str)
        return float(frac) if frac > 0 else None
    except (ValueError, ZeroDivisionError):
        return None


def _rescale_frames(value: int, src_rate: int, target_fps: int) -> int:
    if src_rate == target_fps:
        return max(0, value)
    num = value * target_fps
    return max(0, (num + src_rate // 2) // src_rate)


def compute_ir_total_frames(ir: dict) -> int:
    """Compute exact timeline length in frames from DirectorTimeline acts."""
    fps = int(ir["fps"])
    total = 0
    for act in ir.get("acts", []):
        rng = act["range"]
        start = _rescale_frames(int(rng["start"]["value"]), int(rng["start"]["rate"]), fps)
        dur = _rescale_frames(int(rng["duration"]["value"]), int(rng["duration"]["rate"]), fps)
        total = max(total, start + dur)
    return total


def probe_media(path: Path) -> MediaProbeInfo:
    """Inspect a media file using ffprobe and return structured stream metadata."""
    cmd = [
        "ffprobe",
        "-v",
        "error",
        "-print_format",
        "json",
        "-show_streams",
        "-show_format",
        str(path),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        raise RuntimeError(f"ffprobe failed for {path}: {proc.stderr.strip()}")

    data = json.loads(proc.stdout)
    streams = data.get("streams", [])
    fmt = data.get("format", {})
    video = next((s for s in streams if s.get("codec_type") == "video"), None)
    audio = next((s for s in streams if s.get("codec_type") == "audio"), None)

    duration_s: float | None = None
    for raw_dur in (
        video.get("duration") if video else None,
        audio.get("duration") if audio else None,
        fmt.get("duration"),
    ):
        if raw_dur not in (None, "N/A"):
            try:
                duration_s = float(raw_dur)
                break
            except ValueError:
                pass

    fps = None
    frame_count = None
    if video is not None:
        fps = _parse_rate(video.get("avg_frame_rate")) or _parse_rate(video.get("r_frame_rate"))
        raw_nb = video.get("nb_frames")
        if raw_nb not in (None, "N/A"):
            try:
                frame_count = int(raw_nb)
            except ValueError:
                frame_count = None
        if frame_count is None and duration_s is not None and fps is not None:
            frame_count = int(round(duration_s * fps))

    sample_rate = None
    channels = None
    if audio is not None:
        if audio.get("sample_rate") not in (None, "N/A"):
            try:
                sample_rate = int(audio["sample_rate"])
            except ValueError:
                pass
        if audio.get("channels") is not None:
            try:
                channels = int(audio["channels"])
            except ValueError:
                pass

    return MediaProbeInfo(
        path=str(path),
        codec_name=video.get("codec_name") if video else (audio.get("codec_name") if audio else None),
        pix_fmt=video.get("pix_fmt") if video else None,
        width=int(video["width"]) if video and video.get("width") else None,
        height=int(video["height"]) if video and video.get("height") else None,
        fps=fps,
        frame_count=frame_count,
        duration_s=duration_s,
        color_primaries=video.get("color_primaries") if video else None,
        color_transfer=video.get("color_transfer") if video else None,
        color_space=video.get("color_space") if video else None,
        audio_sample_rate=sample_rate,
        audio_channels=channels,
    )


def verify_video_probe(
    probe: MediaProbeInfo,
    ir: dict,
    *,
    will_transcode_prores: bool = False,
) -> tuple[list[str], list[str]]:
    """Return (errors, warnings) comparing a probed video track against DirectorTimeline IR."""
    errors: list[str] = []
    warnings: list[str] = []
    ir_fps = float(ir["fps"])
    ir_frames = compute_ir_total_frames(ir)

    if probe.fps is not None and abs(probe.fps - ir_fps) > 0.02:
        errors.append(
            f"FPS mismatch for {probe.path}: media is {probe.fps:.3f} fps, IR expects {ir_fps:.3f} fps"
        )
    if probe.frame_count is not None and ir_frames > 0 and probe.frame_count < ir_frames:
        errors.append(
            f"Duration mismatch for {probe.path}: media has {probe.frame_count} frames, "
            f"IR requires {ir_frames} frames (would cause Media Offline tail in Resolve)"
        )
    if probe.width is not None and probe.height is not None:
        if probe.width != int(ir["width"]) or probe.height != int(ir["height"]):
            warnings.append(
                f"Resolution mismatch for {probe.path}: media is {probe.width}x{probe.height}, "
                f"IR expects {ir['width']}x{ir['height']}"
            )
    if not will_transcode_prores and probe.codec_name and probe.codec_name != "prores":
        warnings.append(
            f"{probe.path} uses codec '{probe.codec_name}' ({probe.pix_fmt}); "
            "consider --transcode-prores or rendering ProRes 422 HQ for cleaner DaVinci Resolve grading."
        )
    return errors, warnings


def transcode_to_prores_422_hq(
    src: Path,
    dst: Path,
    *,
    keep_audio: bool,
    source_color_space: str | None = None,
) -> Path:
    """Transcode a video master into 10-bit BT.709 Apple ProRes 422 HQ (.mov).

    Converts BT.601 (`smpte170m`) sources properly to BT.709 matrix instead of re-tagging.
    """
    dst.parent.mkdir(parents=True, exist_ok=True)
    in_matrix = "bt601" if source_color_space in ("smpte170m", "bt470bg", "fcc") else "auto"
    vf = (
        f"scale=in_color_matrix={in_matrix}:out_color_matrix=bt709:out_range=tv,"
        "setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709:range=tv,"
        "format=yuv422p10le"
    )

    cmd = [
        "ffmpeg",
        "-y",
        "-i",
        str(src),
        "-vf",
        vf,
        "-c:v",
        "prores_ks",
        "-profile:v",
        "3",
        "-pix_fmt",
        "yuv422p10le",
        "-color_primaries",
        "bt709",
        "-color_trc",
        "bt709",
        "-colorspace",
        "bt709",
        "-color_range",
        "tv",
        "-vendor",
        "apl0",
    ]
    if keep_audio:
        cmd.extend(["-c:a", "pcm_s24le", "-ar", "48000"])
    else:
        cmd.append("-an")
    cmd.append(str(dst))

    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        raise RuntimeError(f"ffmpeg ProRes 422 HQ transcode failed: {proc.stderr.strip()}")
    return dst


def transcode_overlay_prores_4444_straight(src: Path, dst: Path) -> Path:
    """Normalize an external premultiplied alpha overlay into Straight Alpha ProRes 4444 (.mov).

    Do NOT enable this for overlays rendered directly by `fframes` with
    `prores_4444_alpha_encoder_options()`, as `fframes` already encodes Straight Alpha.
    """
    dst.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        "ffmpeg",
        "-y",
        "-i",
        str(src),
        "-vf",
        "unpremultiply=inplace=1,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709:range=tv",
        "-c:v",
        "prores_ks",
        "-profile:v",
        "4444",
        "-pix_fmt",
        "yuva444p10le",
        "-alpha_bits",
        "16",
        "-color_primaries",
        "bt709",
        "-color_trc",
        "bt709",
        "-colorspace",
        "bt709",
        "-color_range",
        "tv",
        "-vendor",
        "apl0",
        "-an",
        str(dst),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        raise RuntimeError(f"ffmpeg ProRes 4444 alpha transcode failed: {proc.stderr.strip()}")
    return dst


def _unique_media_name(base_name: str, role_prefix: str, used_names: set[str]) -> str:
    candidate = base_name
    if candidate not in used_names:
        used_names.add(candidate)
        return candidate
    safe_prefix = "".join(c if c.isalnum() or c in ("-", "_") else "_" for c in role_prefix.lower())
    candidate = f"{safe_prefix}_{base_name}"
    counter = 2
    while candidate in used_names:
        stem = Path(base_name).stem
        suffix = Path(base_name).suffix
        candidate = f"{safe_prefix}_{stem}_{counter}{suffix}"
        counter += 1
    used_names.add(candidate)
    return candidate


def _stage_media_file(
    src: Path,
    media_dir: Path,
    *,
    role_prefix: str,
    used_names: set[str],
    copy_media: bool,
) -> Path:
    media_dir.mkdir(parents=True, exist_ok=True)
    target_name = _unique_media_name(src.name, role_prefix, used_names)
    dst = media_dir / target_name
    if dst.resolve() == src.resolve():
        return dst
    if dst.exists():
        dst.unlink()
    if copy_media:
        shutil.copy2(src, dst)
    else:
        try:
            os.link(src, dst)
        except OSError:
            shutil.copy2(src, dst)
    return dst


def write_otioz_archive(bundle_dir: Path, otioz_path: Path) -> Path:
    """Pack an `.otiod` directory into a spec-compliant uncompressed (`ZIP_STORED`) `.otioz` archive."""
    otioz_path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(otioz_path, mode="w", compression=zipfile.ZIP_STORED) as zf:
        for file_path in sorted(bundle_dir.rglob("*")):
            if file_path.is_file():
                arcname = file_path.relative_to(bundle_dir).as_posix()
                zf.write(file_path, arcname=arcname)
    return otioz_path


def _director_cmd() -> list[str]:
    for candidate in (
        REPO_ROOT / "target" / "release" / "fframes-director",
        REPO_ROOT / "target" / "debug" / "fframes-director",
    ):
        if candidate.is_file():
            return [str(candidate)]
    return ["cargo", "run", "--quiet", "-p", "fframes-director", "--"]


def parse_audio_stems(raw_stems: list[str]) -> list[tuple[str, Path]]:
    stems: list[tuple[str, Path]] = []
    for item in raw_stems:
        if "=" not in item:
            raise ValueError(f"invalid --audio-stem '{item}', expected <TrackName>=<Path>")
        name, raw_path = item.split("=", 1)
        if not name.strip() or not raw_path.strip():
            raise ValueError(f"invalid --audio-stem '{item}', track name and path must be non-empty")
        stems.append((name.strip(), Path(raw_path.strip()).expanduser().resolve()))
    return stems


def package_resolve_handoff(
    *,
    ir_path: Path,
    out_dir: Path,
    video_master: Path | None = None,
    overlay_alpha: Path | None = None,
    audio_stems: list[tuple[str, Path]] | None = None,
    audio_stem_starts: dict[str, int] | None = None,
    emit_transitions: bool = False,
    split_by: str = "act",
    global_start_frame: int = 0,
    standalone_otio: bool = False,
    emit_otioz: bool = False,
    transcode_prores: bool = False,
    unpremultiply_overlay: bool = False,
    strip_video_audio: bool = False,
    copy_media: bool = False,
    prober: Callable[[Path], MediaProbeInfo] = probe_media,
) -> dict:
    """Validate media, assemble `.otiod` / `.otioz` / `.otio`, and return a structured report."""
    if standalone_otio and emit_otioz:
        raise ValueError("--standalone-otio and --otioz cannot be combined")

    ir = json.loads(ir_path.read_text(encoding="utf-8"))
    episode_id = ir["episode_id"]
    ir_fps = float(ir["fps"])
    out_dir.mkdir(parents=True, exist_ok=True)

    stems = list(audio_stems or [])
    warnings: list[str] = []
    errors: list[str] = []
    probes: dict[str, dict] = {}
    v1_frames: int | None = None
    v2_frames: int | None = None
    audio_stem_frames: dict[str, int] = {}

    bundle_dir = out_dir / f"{episode_id}.otiod"
    media_dir = bundle_dir / "media"

    resolved_v1 = video_master.resolve() if video_master else None
    resolved_v2 = overlay_alpha.resolve() if overlay_alpha else None

    v1_probe: MediaProbeInfo | None = None
    if resolved_v1 is not None:
        v1_probe = prober(resolved_v1)
        probes["V1"] = asdict(v1_probe)
        will_transcode_v1 = transcode_prores and v1_probe.codec_name != "prores"
        v1_errs, v1_warns = verify_video_probe(
            v1_probe, ir, will_transcode_prores=will_transcode_v1
        )
        errors.extend(v1_errs)
        warnings.extend(v1_warns)
        if v1_probe.frame_count:
            v1_frames = v1_probe.frame_count

    if resolved_v2 is not None:
        v2_probe = prober(resolved_v2)
        probes["V2"] = asdict(v2_probe)
        v2_errs, v2_warns = verify_video_probe(
            v2_probe, ir, will_transcode_prores=unpremultiply_overlay
        )
        errors.extend(v2_errs)
        warnings.extend(v2_warns)
        if v2_probe.frame_count:
            v2_frames = v2_probe.frame_count

    for track_name, stem_path in stems:
        stem_probe = prober(stem_path)
        probes[track_name] = asdict(stem_probe)
        if stem_probe.audio_sample_rate is not None and stem_probe.audio_sample_rate != 48000:
            warnings.append(
                f"Audio stem '{track_name}' sample rate is {stem_probe.audio_sample_rate} Hz (studio NLE target is 48000 Hz)."
            )
        if stem_probe.duration_s is not None and stem_probe.duration_s > 0:
            audio_stem_frames[track_name] = max(1, int(math.floor(stem_probe.duration_s * ir_fps)))

    if errors:
        raise ValueError("; ".join(errors))

    transcode_dest_dir = out_dir if standalone_otio else media_dir
    used_names: set[str] = set()

    staged_v1 = resolved_v1
    if resolved_v1 is not None:
        if transcode_prores and v1_probe is not None and v1_probe.codec_name != "prores":
            v1_name = _unique_media_name(
                f"{resolved_v1.stem}_prores422hq.mov", "v1", used_names
            )
            keep_audio = (len(stems) == 0) and (not strip_video_audio)
            staged_v1 = transcode_to_prores_422_hq(
                resolved_v1,
                transcode_dest_dir / v1_name,
                keep_audio=keep_audio,
                source_color_space=v1_probe.color_space,
            )
            v1_post_probe = prober(staged_v1)
            probes["V1_transcoded"] = asdict(v1_post_probe)
            if v1_post_probe.frame_count:
                v1_frames = v1_post_probe.frame_count
        elif not standalone_otio:
            staged_v1 = _stage_media_file(
                resolved_v1, media_dir, role_prefix="v1", used_names=used_names, copy_media=copy_media
            )

    staged_v2 = resolved_v2
    if resolved_v2 is not None:
        if unpremultiply_overlay:
            v2_name = _unique_media_name(
                f"{resolved_v2.stem}_prores4444_straight.mov", "v2", used_names
            )
            staged_v2 = transcode_overlay_prores_4444_straight(
                resolved_v2, transcode_dest_dir / v2_name
            )
            v2_post_probe = prober(staged_v2)
            probes["V2_transcoded"] = asdict(v2_post_probe)
            if v2_post_probe.frame_count:
                v2_frames = v2_post_probe.frame_count
        elif not standalone_otio:
            staged_v2 = _stage_media_file(
                resolved_v2, media_dir, role_prefix="v2", used_names=used_names, copy_media=copy_media
            )

    if not standalone_otio:
        bundle_dir.mkdir(parents=True, exist_ok=True)
        media_dir.mkdir(parents=True, exist_ok=True)
        (bundle_dir / "version.txt").write_text(f"{OTIOD_VERSION}\n", encoding="utf-8")
        staged_stems = [
            (
                track_name,
                _stage_media_file(
                    stem_path,
                    media_dir,
                    role_prefix=track_name,
                    used_names=used_names,
                    copy_media=copy_media,
                ),
            )
            for track_name, stem_path in stems
        ]
        otio_out = bundle_dir / "content.otio"
    else:
        staged_stems = list(stems)
        otio_out = out_dir / f"{episode_id}.otio"

    cmd = [
        *_director_cmd(),
        "export-otio",
        str(ir_path),
        "--out",
        str(otio_out),
        "--split-by",
        split_by,
        "--global-start-frame",
        str(global_start_frame),
    ]
    if standalone_otio:
        cmd.append("--file-urls")
    if v1_frames is not None:
        cmd.extend(["--media-frames", str(v1_frames)])
    if v2_frames is not None:
        cmd.extend(["--overlay-frames", str(v2_frames)])
    if staged_v1 is not None:
        cmd.extend(["--video-master", str(staged_v1)])
    if staged_v2 is not None:
        cmd.extend(["--overlay-alpha", str(staged_v2)])
    for track_name, stem_path in staged_stems:
        cmd.extend(["--audio-stem", f"{track_name}={stem_path}"])
        if track_name in audio_stem_frames:
            cmd.extend(["--audio-stem-frames", f"{track_name}={audio_stem_frames[track_name]}"])
        if audio_stem_starts and track_name in audio_stem_starts:
            cmd.extend(["--audio-stem-start", f"{track_name}={audio_stem_starts[track_name]}"])
    if emit_transitions:
        cmd.append("--emit-transitions")

    proc = subprocess.run(cmd, cwd=str(REPO_ROOT), capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        raise RuntimeError(
            f"fframes-director export-otio failed (exit {proc.returncode}): {proc.stderr.strip()}"
        )

    director_summary = json.loads(proc.stdout.strip().splitlines()[-1])

    otioz_path: Path | None = None
    if emit_otioz:
        otioz_path = write_otioz_archive(bundle_dir, out_dir / f"{episode_id}.otioz")

    fmt_name = "otio" if standalone_otio else ("otioz" if emit_otioz else "otiod")
    artifact_path = otio_out if standalone_otio else (otioz_path if otioz_path else bundle_dir)

    report = {
        "status": "OK",
        "episode_id": episode_id,
        "format": fmt_name,
        "artifact_path": str(artifact_path),
        "otiod_dir": None if standalone_otio else str(bundle_dir),
        "otioz_file": str(otioz_path) if otioz_path else None,
        "otio_file": str(otio_out),
        "split_by": split_by,
        "director_summary": director_summary,
        "probes": probes,
        "warnings": warnings,
    }
    report_path = out_dir / "handoff_report.json"
    report_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    report["report_path"] = str(report_path)
    return report


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        description="Package fframes renders and DirectorTimeline IR into a DaVinci Resolve .otiod/.otioz/.otio handoff."
    )
    p.add_argument("--ir", required=True, type=Path, help="Path to director_ir.json")
    p.add_argument("--out-dir", required=True, type=Path, help="Destination directory for bundle and report")
    p.add_argument("--video-master", type=Path, default=None, help="V1 clean plate or master video file")
    p.add_argument("--overlay-alpha", type=Path, default=None, help="Optional V2 alpha overlay video file")
    p.add_argument(
        "--audio-stem",
        action="append",
        default=[],
        help="Repeatable audio stem in <TrackName>=<Path> format (e.g. A1_Voice=vo.wav)",
    )
    p.add_argument(
        "--audio-stem-start",
        action="append",
        default=[],
        help="Repeatable audio stem start frame offset in <TrackName>=<Frame> format",
    )
    p.add_argument(
        "--emit-transitions",
        action="store_true",
        help="Emit Resolve-compatible SMPTE_Dissolve transitions on dissolve cuts",
    )
    p.add_argument("--split-by", choices=("act", "beat"), default="act", help="Video cut granularity (default: act)")
    p.add_argument("--global-start-frame", type=int, default=0, help="Timeline start offset in frames (default: 0)")
    p.add_argument(
        "--standalone-otio",
        action="store_true",
        help="Emit a standalone .otio file with file:// URIs instead of a portable .otiod bundle",
    )
    p.add_argument(
        "--otioz",
        action="store_true",
        help="Also pack the .otiod directory into a single uncompressed .otioz archive for one-click Resolve import",
    )
    p.add_argument(
        "--transcode-prores",
        action="store_true",
        help="Transcode non-ProRes V1 master to 10-bit BT.709 ProRes 422 HQ (converts BT.601 -> BT.709 cleanly)",
    )
    p.add_argument(
        "--unpremultiply-overlay",
        action="store_true",
        help="Convert external premultiplied V2 overlays to Straight Alpha ProRes 4444 (not needed for fframes ProRes 4444)",
    )
    p.add_argument(
        "--strip-video-audio",
        action="store_true",
        help="Strip embedded audio from V1 during --transcode-prores even when no --audio-stem is supplied",
    )
    p.add_argument("--copy-media", action="store_true", help="Copy media files instead of hardlinking")
    p.add_argument("--json", action="store_true", help="Print JSON report to stdout")
    return p


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        stems = parse_audio_stems(args.audio_stem)
        stem_starts: dict[str, int] = {}
        for item in args.audio_stem_start:
            if "=" not in item:
                raise ValueError(f"invalid --audio-stem-start '{item}', expected <TrackName>=<Frame>")
            k, v = item.split("=", 1)
            stem_starts[k.strip()] = int(v.strip())
        report = package_resolve_handoff(
            ir_path=args.ir.expanduser().resolve(),
            out_dir=args.out_dir.expanduser().resolve(),
            video_master=args.video_master.expanduser() if args.video_master else None,
            overlay_alpha=args.overlay_alpha.expanduser() if args.overlay_alpha else None,
            audio_stems=stems,
            audio_stem_starts=stem_starts or None,
            emit_transitions=args.emit_transitions,
            split_by=args.split_by,
            global_start_frame=args.global_start_frame,
            standalone_otio=args.standalone_otio,
            emit_otioz=args.otioz,
            transcode_prores=args.transcode_prores,
            unpremultiply_overlay=args.unpremultiply_overlay,
            strip_video_audio=args.strip_video_audio,
            copy_media=args.copy_media,
        )
    except Exception as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1

    if args.json:
        print(json.dumps(report, indent=2))
    else:
        print(f"Resolve handoff ready: {report['artifact_path']}")
        for w in report["warnings"]:
            print(f"  warning: {w}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
