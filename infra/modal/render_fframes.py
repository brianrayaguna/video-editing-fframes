"""
Modal.com Cloud GPU & Parallel Distributed Chunk Renderer for `fframes`.

Supports two modes:
  1. Single-GPU Skia Vulkan render (`--mode gpu`, default):
     Compiles & renders the full video on a Modal L4 GPU with persistent Cargo/Skia cache.
  2. Parallel Distributed Chunk render (`--mode parallel --chunks 8`):
     Compiles the release binary once into a shared Modal Volume, renders the mastered
     stereo WAV once, fans out N frame chunks in parallel across N Modal L4 GPUs via `.map()`,
     and stitches all chunks + audio losslessly with `ffmpeg -c:v copy`.

Usage:
    modal run infra/modal/render_fframes.py \
        --package <episode-package> \
        --bin-name <episode-bin> \
        --mode gpu \
        --out productions/<episode>/output/<episode>-modal.mp4

    modal run infra/modal/render_fframes.py \
        --package <episode-package> \
        --bin-name <episode-bin> \
        --mode parallel \
        --chunks 8 \
        --out productions/<episode>/output/<episode>-modal.mp4
"""

from __future__ import annotations

import json
import math
import os
import shutil
import subprocess
import time
from pathlib import Path

import modal

APP_NAME = "fframes-cloud-renderer"
REPO_ROOT = Path(__file__).resolve().parents[2]
REMOTE_WORKSPACE = "/workspace"
CACHE_MOUNT = "/cache"

app = modal.App(APP_NAME)

# Persistent Volume keeps Cargo registry, compiled FFmpeg/Skia, and chunk artifacts
# across runs so incremental builds take seconds instead of minutes.
build_cache_vol = modal.Volume.from_name("fframes-cargo-cache", create_if_missing=True)

# Ignore heavy local artifacts / outputs when syncing workspace to Modal
IGNORE_PATTERNS = [
    ".git",
    "target",
    "node_modules",
    "test_render",
    "productions/*/output",
    "assets/maps/raster/*.tif",
    "assets/maps/raster/*.zip",
    "out.png",
]

# Ubuntu 22.04 + NVIDIA CUDA runtime (includes NVIDIA Vulkan ICD on Modal GPUs)
# + exact apt deps from .github/workflows/main.yml + Rust stable toolchain.
fframes_image = (
    modal.Image.from_registry(
        "nvidia/cuda:12.4.1-runtime-ubuntu22.04",
        add_python="3.11",
    )
    .apt_install(
        "build-essential",
        "ca-certificates",
        "clang",
        "cmake",
        "curl",
        "ffmpeg",
        "git",
        "libasound2-dev",
        "libclang-dev",
        "libfontconfig1-dev",
        "libfreetype6-dev",
        "libgl1",
        "libgl1-mesa-dev",
        "libgles2-mesa-dev",
        "libopus-dev",
        "libssl-dev",
        "libvpx-dev",
        "libvulkan1",
        "libvulkan-dev",
        "libwayland-dev",
        "libx264-dev",
        "libx265-dev",
        "llvm",
        "mesa-common-dev",
        "nasm",
        "ninja-build",
        "pkg-config",
        "vulkan-tools",
        "yasm",
    )
    .run_commands(
        "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable",
        "echo 'export PATH=$HOME/.cargo/bin:$PATH' >> /etc/profile",
    )
    .env(
        {
            "PATH": "/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
            "CARGO_HOME": f"{CACHE_MOUNT}/cargo",
            "CARGO_TARGET_DIR": f"{CACHE_MOUNT}/target",
            "CARGO_INCREMENTAL": "0",
            "NVIDIA_DRIVER_CAPABILITIES": "compute,utility,graphics,video",
        }
    )
    .add_local_dir(str(REPO_ROOT), remote_path=REMOTE_WORKSPACE, ignore=IGNORE_PATTERNS)
)


def _run(cmd: list[str], cwd: str = REMOTE_WORKSPACE, capture: bool = False) -> str:
    print(f"[modal] $ {' '.join(cmd)}", flush=True)
    res = subprocess.run(
        cmd,
        cwd=cwd,
        check=True,
        text=True,
        stdout=subprocess.PIPE if capture else None,
        stderr=subprocess.STDOUT if capture else None,
    )
    return res.stdout if capture else ""


def _pick_renderer(requested: str) -> str:
    """Use requested renderer; verify Vulkan availability when 'gpu' is chosen."""
    if requested != "gpu":
        return requested
    probe = subprocess.run(["vulkaninfo", "--summary"], capture_output=True, text=True)
    if probe.returncode == 0 and "NVIDIA" in probe.stdout:
        print("[modal] NVIDIA Vulkan GPU detected -> using --renderer gpu", flush=True)
        return "gpu"
    print("[modal] Vulkan ICD not detected -> falling back to --renderer skia-cpu", flush=True)
    return "skia-cpu"


def _cargo_build_cmd(package: str, bin_name: str) -> list[str]:
    ep_manifest = Path(REMOTE_WORKSPACE) / "productions" / package / "Cargo.toml"
    if ep_manifest.exists():
        return [
            "cargo",
            "build",
            "--release",
            "--manifest-path",
            str(ep_manifest),
            "--bin",
            bin_name,
        ]
    return ["cargo", "build", "--release", "-p", package, "--bin", bin_name]


def _binary_path(bin_name: str) -> str:
    return f"{CACHE_MOUNT}/target/release/{bin_name}"


@app.function(
    image=fframes_image,
    gpu="L4",
    cpu=8,
    memory=16384,
    timeout=1800,
    volumes={CACHE_MOUNT: build_cache_vol},
)
def build_and_render_single(
    package: str,
    bin_name: str,
    renderer: str = "gpu",
    render_pass: str = "full",
) -> bytes:
    """Compile (cached in Volume) and render the full video on a single Modal L4 GPU."""
    t0 = time.time()
    _run(_cargo_build_cmd(package, bin_name))
    build_cache_vol.commit()

    active_renderer = _pick_renderer(renderer)
    ext = "mov" if render_pass in ("clean_plate", "overlay_alpha") else "mp4"
    out_file = f"/tmp/{package}_{render_pass}.{ext}"
    env = dict(os.environ, FFRAMES_RENDER_PASS=render_pass)
    subprocess.run(
        [
            _binary_path(bin_name),
            "--renderer",
            active_renderer,
            "render",
            "-o",
            out_file,
        ],
        cwd=REMOTE_WORKSPACE,
        env=env,
        check=True,
    )
    elapsed = time.time() - t0
    print(f"[modal] Single-GPU render complete in {elapsed:.1f}s", flush=True)
    try:
        return Path(out_file).read_bytes()
    finally:
        Path(out_file).unlink(missing_ok=True)


@app.function(
    image=fframes_image,
    cpu=8,
    memory=16384,
    timeout=1800,
    volumes={CACHE_MOUNT: build_cache_vol},
)
def prepare_parallel_job(
    package: str,
    bin_name: str,
    job_id: str,
    render_pass: str = "full",
    allow_no_audio: bool = False,
) -> dict:
    """Build release binary once, inspect exact total frames, and optionally render mastered stereo WAV."""
    _run(_cargo_build_cmd(package, bin_name))

    job_dir = Path(f"{CACHE_MOUNT}/jobs/{job_id}")
    job_dir.mkdir(parents=True, exist_ok=True)

    tl_raw = _run([_binary_path(bin_name), "--json", "timeline"], capture=True)
    tl = json.loads(tl_raw)
    total_frames = int(tl.get("frames") or tl.get("total_frames") or tl["video"]["frames"])
    fps = float(tl.get("fps") or tl["video"]["fps"])

    audio_wav = ""
    if not allow_no_audio and render_pass == "full":
        audio_wav = str(job_dir / "master_audio.wav")
        _run([_binary_path(bin_name), "audio", "render", "-o", audio_wav])

    build_cache_vol.commit()
    return {
        "job_id": job_id,
        "total_frames": total_frames,
        "fps": fps,
        "audio_wav": audio_wav,
        "render_pass": render_pass,
    }


@app.function(
    image=fframes_image,
    gpu="L4",
    cpu=4,
    memory=8192,
    timeout=900,
    volumes={CACHE_MOUNT: build_cache_vol},
)
def render_frame_chunk(args: tuple[str, str, int, int, int, str, str]) -> str:
    """Render one contiguous frame slice `[start..end)` into the shared Modal Volume."""
    bin_name, job_id, chunk_idx, start_frame, end_frame, renderer, render_pass = args
    build_cache_vol.reload()

    active_renderer = _pick_renderer(renderer)
    ext = "mov" if render_pass in ("clean_plate", "overlay_alpha") else "mp4"
    chunk_out = f"{CACHE_MOUNT}/jobs/{job_id}/chunk_{chunk_idx:03d}.{ext}"
    frame_range = f"{start_frame}..{end_frame}"

    t0 = time.time()
    env = dict(os.environ, FFRAMES_RENDER_PASS=render_pass)
    subprocess.run(
        [
            _binary_path(bin_name),
            "--renderer",
            active_renderer,
            "render",
            frame_range,
            "-o",
            chunk_out,
        ],
        cwd=REMOTE_WORKSPACE,
        env=env,
        check=True,
    )
    build_cache_vol.commit()
    print(
        f"[modal] Chunk {chunk_idx:03d} ({frame_range}) finished in {time.time() - t0:.1f}s",
        flush=True,
    )
    return chunk_out


@app.function(
    image=fframes_image,
    cpu=4,
    memory=8192,
    timeout=600,
    volumes={CACHE_MOUNT: build_cache_vol},
)
def stitch_chunks(
    job_id: str,
    chunk_paths: list[str],
    audio_wav: str,
    render_pass: str = "full",
) -> bytes:
    """Losslessly concatenate rendered video chunks and optionally mux mastered stereo audio."""
    build_cache_vol.reload()
    job_dir = Path(f"{CACHE_MOUNT}/jobs/{job_id}")
    concat_list = job_dir / "concat.txt"
    concat_list.write_text(
        "\n".join(f"file '{p}'" for p in sorted(chunk_paths)) + "\n",
        encoding="utf-8",
    )

    ext = "mov" if render_pass in ("clean_plate", "overlay_alpha") else "mp4"
    final_out = str(job_dir / f"final.{ext}")
    if audio_wav and Path(audio_wav).exists():
        cmd = [
            "ffmpeg", "-y", "-f", "concat", "-safe", "0", "-i", str(concat_list),
            "-i", audio_wav, "-map", "0:v:0", "-map", "1:a:0",
            "-c:v", "copy", "-c:a", "aac", "-b:a", "256k", "-ar", "48000",
            "-movflags", "+faststart", "-shortest", final_out,
        ]
    else:
        cmd = [
            "ffmpeg", "-y", "-f", "concat", "-safe", "0", "-i", str(concat_list),
            "-map", "0:v:0", "-c:v", "copy", "-an", final_out,
        ]
    _run(cmd)
    try:
        return Path(final_out).read_bytes()
    finally:
        shutil.rmtree(job_dir, ignore_errors=True)
        build_cache_vol.commit()


@app.local_entrypoint()
def main(
    package: str,
    bin_name: str,
    mode: str = "gpu",
    chunks: int = 8,
    renderer: str = "gpu",
    out: str = "",
    render_pass: str = "full",
    allow_no_audio: bool = False,
) -> None:
    """Local CLI entrypoint invoked via `modal run infra/modal/render_fframes.py ...`."""
    t_start = time.time()
    ext = "mov" if render_pass in ("clean_plate", "overlay_alpha") else "mp4"
    out_path = Path(out) if out else REPO_ROOT / f"productions/{package}/output/{package}-{render_pass}-modal.{ext}"
    out_path.parent.mkdir(parents=True, exist_ok=True)

    if mode == "gpu":
        print(f"[local] Launching single-GPU Modal render for {package} ({bin_name}, pass={render_pass})...")
        video_bytes = build_and_render_single.remote(package, bin_name, renderer, render_pass)
    elif mode == "parallel":
        job_id = f"{package}-{int(time.time())}"
        print(f"[local] Preparing parallel job {job_id} ({chunks} Modal L4 workers, pass={render_pass})...")
        meta = prepare_parallel_job.remote(package, bin_name, job_id, render_pass, allow_no_audio)
        total = meta["total_frames"]
        step = math.ceil(total / max(chunks, 1))

        tasks = []
        for idx, start in enumerate(range(0, total, step)):
            end = min(start + step, total)
            tasks.append((bin_name, job_id, idx, start, end, renderer, render_pass))

        print(f"[local] Dispatching {len(tasks)} parallel chunks across {total} frames...")
        chunk_paths = list(render_frame_chunk.map(tasks))

        print("[local] Stitching chunks...")
        video_bytes = stitch_chunks.remote(job_id, chunk_paths, meta["audio_wav"], render_pass)
    else:
        raise ValueError(f"Unsupported --mode '{mode}'. Choose 'gpu' or 'parallel'.")

    out_path.write_bytes(video_bytes)
    size_mb = len(video_bytes) / (1024 * 1024)
    print(f"[local] Saved {out_path} ({size_mb:.1f} MB) in {time.time() - t_start:.1f}s total!")
