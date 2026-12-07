# Mastering, Broadcast QC, Resolve Handoff & Orchestration

Use this reference for final encoding, automated broadcast QC, visual scopes, DaVinci Resolve
OTIO handoff, cloud GPU rendering, and the studio critic-loop orchestrator.

## 1. Multi-Pass & Codec Delivery (`fframes_studio_kit::delivery`)

- `RenderPass::from_env()` reads `FFRAMES_RENDER_PASS`:
  - `full`: complete composite (`H264High`, `H265Main10`, or `Av1`).
  - `clean_plate`: textless 10-bit BT.709 ProRes 422 HQ (`.mov`) for grading and localization.
  - `overlay_alpha`: Straight Alpha ProRes 4444 (`.mov`) for titles/HUD overlays in Resolve.
- `encoder_options_for_codec(DeliveryCodec::{H264High, H264VideoToolbox, H265Main10, Av1, ProRes422Hq, ProRes4444Alpha}, fps)`:
  explicit `YuvMatrix::Bt709`, closed GOPs (`2 * fps`), top-level `profile=main10` for HEVC, hardware
  12 Mbps `h264_videotoolbox` on macOS, and `prores_ks` vendor tags.
- `audio_encoder_options_48khz(pcm_24bit)`: 48 kHz PCM 24-bit (`.mov`) or 256k AAC (`.mp4`). Configure
  `master_mix_options_for(LoudnessStandard::Custom { target_lufs: -14.0, true_peak_db: -1.5 })` to keep
  `0.5 dB` inter-sample headroom strictly below `-1.0 dBTP` after lossy AAC encoding.
- `format_smpte_timecode(frame, fps)` + `render_burn_in_overlay(...)`: review/WIP burn-in HUD.

## 2. Studio Broadcast QC (`studio/pipeline/studio_qc.py`)

Runs brand-neutral technical, safety, format, loudness, perceptual, and diagnostic checks
parameterized declaratively via `studio/pipeline/brand.py` (`BrandGuardrails`):

```bash
python3 studio/pipeline/studio_qc.py productions/<ep>/output/final.mp4 \
  --brand studio-default \
  --scopes-dir productions/<ep>/output/scopes \
  --json-out productions/<ep>/output/studio_qc.json
```

Checks included:
- **Declarative Brand corridors (`--brand <brand-id>`):** validates output `width`, `height`, and
  `fps` against `brands/<brand-id>/brand.json` (when branded) and resolves the active
  `LoudnessSpec` from either the **Brand**'s named preset or `custom_loudness` corridor. Pass
  `--audio-profile {netflix,atsc_a85,ebu_r128,social_youtube,social_tiktok_reels}` to override
  per run.
- **Photosensitive Epilepsy (ITU-R BT.1702 / Harding):** detects `> 3 Hz` luminance flashes
  (`>= 20 cd/m²` delta) and saturated red flashes as hard failures.
- **Visual defect scan:** `blackdetect`, `freezedetect`, and `signalstats` luma range check.
- **Container/stream compliance:** verifies BT.709 primaries/transfer/matrix, CFR frame rate,
  and 48 kHz audio (unless `--allow-no-audio`).
- **Multi-stem headroom:** optional `--stem <wav>` checks alongside integrated BS.1770 loudness.
- **Perceptual quality & diagnostics:** `--reference <ref.mp4>` computes SSIM, PSNR, and
  auto-detected `libvmaf`; `--scopes-dir` writes a 4-panel `scopes.png` (Waveform, RGB Parade,
  Vectorscope, Histogram); `--split-screen-out` renders a side-by-side A/B comparison MP4.

## 3. DaVinci Resolve OTIO Handoff (`studio/pipeline/resolve_handoff.py`)

Packages validated `director_ir.json`, ProRes masters, and 48 kHz audio stems into `.otiod` /
uncompressed `.otioz` / standalone `.otio`:

```bash
python3 studio/pipeline/resolve_handoff.py \
  --ir output/director_ir.json \
  --out-dir output/resolve_handoff \
  --video-master output/clean_plate.mov \
  --overlay-alpha output/overlay_alpha.mov \
  --audio-stem A1_Voice=output/vo_48k.wav \
  --audio-stem-start A1_Voice=12 \
  --emit-transitions --otioz
```

Warns when any audio stem is not 48 kHz and clamps clip/transition handles safely against actual
probed media durations.

## 4. Studio Orchestrator, Critic Loop, Domain Tools & Cloud GPU

- **Uniform DAG Orchestrator (`studio/pipeline/orchestrator.py`):** executes one uniform
  multi-stage DAG parameterized declaratively by `BrandGuardrails` (`--brand studio-default` or
  any registered `--brand <brand-id>`) with zero per-**Brand** Python validator branches:
  Stage 0 (optional, non-blocking) `visual_ledger.py check` -> Stage 1 (parallel)
  `fframes-director from-spec` || `voice_align.py` -> Stage 2 `fframes-director validate` ->
  Stage 3 trace + contact strip -> Stage 4 (parallel) `studio_qc.py --brand <id>` ||
  `rights_audit.py` -> Stage 5 `critic_loop.py` -> optional Stage 6 `resolve_handoff.py`.
  Supports `--studio-qc`, `--skip-studio-qc`, `--audio-profile`, `--rights-manifest`,
  `--resolve-handoff`, `--prev-report` (beat-freeze continuity), `--vlm-backend cmd --vlm-cmd '...'`,
  and `--dry-run`.
- **Critic Loop (`studio/pipeline/critic_loop.py`):** normalizes `fframes-director`,
  `voice_align.py`, `studio_qc.py`, `rights_audit.py`, optional `--findings`, and VLM reports into
  a canonical finding envelope before applying priority fault routing
  (`F_retrieval > F_script > F_layout > F_timing`), freezing passing beats (`<= 3` iterations max),
  and routing act-level faults to non-frozen beats in that act. Ingests `--ledger-report` strictly
  as non-blocking advisories without mutating pass/fail status or beat freezes.
- **Studio Domain Tools (`studio/tools/`):**
  - Cartography: `just fetch-map ...` (`studio/tools/cartography/fetch_hd_map.py`) fetches
    commercial-safe satellite, DEM, and boundary assets with deterministic `*.credits.json` and
    `map_bounds.json` sidecars; `fframes-map-baker` (`studio/tools/cartography/map_baker/`,
    standalone excluded crate) bakes offline GPU editorial vector basemaps (`editorial_paper`,
    `editorial_dark`, `editorial_night`).
  - Telemetry: `just analyze-reference ...` (`studio/tools/telemetry/analyze_samples.py`) extracts
    30 FPS reference-video visual cadence, camera motion, and loudness telemetry, or evaluates a
    rendered clip via `--gate-mp4` with optional declarative `--guardrails <json>`.
  - Offline Whisper alignment: when running `uv run --offline --with faster-whisper`, decode audio
    via `ffmpeg -ar 16000 -ac 1 -f f32le -` into a float32 NumPy array before calling
    `model.transcribe()` to avoid PyAV `metadata_errors` crashes.
- **Cloud GPU (`infra/modal/render_fframes.py`):** supports `--mode gpu|parallel`,
  `--render-pass full|clean_plate|overlay_alpha`, and `--allow-no-audio`.
