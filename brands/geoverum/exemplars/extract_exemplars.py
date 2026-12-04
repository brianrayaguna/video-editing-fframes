#!/usr/bin/env python3
"""Extract 6-frame visual motion strips from 30 FPS Geoverum reference videos into brands/geoverum/exemplars/strips/."""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import tempfile
from pathlib import Path


def extract_strip(video_path: Path, frames: list[int], out_path: Path) -> None:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        frame_files: list[str] = []
        for idx, f_num in enumerate(frames):
            ts = max(0.0, (f_num - 1) / 30.0)
            f_out = tmp_dir / f"f_{idx:02d}.png"
            subprocess.run(
                [
                    "ffmpeg",
                    "-y",
                    "-v",
                    "error",
                    "-ss",
                    f"{ts:.4f}",
                    "-i",
                    str(video_path),
                    "-frames:v",
                    "1",
                    "-vf",
                    "scale=270:480",
                    str(f_out),
                ],
                check=True,
            )
            frame_files.append(str(f_out))

        cmd = ["ffmpeg", "-y", "-v", "error"]
        for ff in frame_files:
            cmd.extend(["-i", ff])
        cmd.extend(
            [
                "-filter_complex",
                f"hstack=inputs={len(frame_files)}",
                "-q:v",
                "3",
                str(out_path),
            ]
        )
        subprocess.run(cmd, check=True)


def main() -> None:
    parser = argparse.ArgumentParser(description="Extract 6-frame motion strips for the Geoverum Exemplar Bank.")
    parser.add_argument(
        "--video-dir",
        type=Path,
        default=Path(os.environ.get("GEOVERUM_VIDEO_DIR", "reference_videos")),
        help="Directory containing the 30 FPS Geoverum reference MP4 corpus (or set GEOVERUM_VIDEO_DIR).",
    )
    parser.add_argument(
        "--manifest",
        type=Path,
        default=Path("brands/geoverum/exemplars/manifest.json"),
        help="Path to exemplars/manifest.json.",
    )
    args = parser.parse_args()

    data = json.loads(args.manifest.read_text(encoding="utf-8"))
    extracted = 0
    missing = 0
    for ex in data["exemplars"]:
        src = args.video_dir / ex["source_file"]
        out = Path(ex["strip_path"])
        if not src.exists():
            print(f"SKIP missing source: {src}")
            missing += 1
            continue
        extract_strip(src, ex["frames_30fps"], out)
        print(f"OK   {ex['id']} -> {out} ({len(ex['frames_30fps'])} frames)")
        extracted += 1
    print(f"Done: {extracted} strips extracted, {missing} skipped.")


if __name__ == "__main__":
    main()
