# Mastering, Broadcast QC, Resolve Handoff & Orchestration

Use this reference for final encoding, automated broadcast QC, visual scopes, DaVinci Resolve
OTIO handoff, cloud GPU rendering, and the studio critic-loop orchestrator.

## 1. Multi-Pass & Codec Delivery (`fframes_studio_kit::delivery`)

- `RenderPass::from_env()` reads `FFRAMES_RENDER_PASS`:
  - `full`: complete composite (`H264High`, `H265Main10`, or `Av1`).
  - `clean_plate`: textless 10-bit BT.709 ProRes 422 HQ (`.mov`) for grading and localization.
  - `overlay_alpha`: Straight Alpha ProRes 4444 (`.mov`) for titles/HUD overlays in Resolve.
- `encoder_options_for_codec(DeliveryCodec::{H264High, H265Main10, Av1, ProRes422Hq, ProRes4444Alpha}, fps)`:
  explicit `YuvMatrix::Bt709`, closed GOPs (`2 * fps`), top-level `profile=main10` for HEVC, and `prores_ks` vendor tags.
- `audio_encoder_options_48khz(pcm_24bit)`: 48 kHz PCM 24-bit (`.mov`) or 256k AAC (`.mp4`).
- `format_smpte_timecode(frame, fps)` + `render_burn_in_overlay(...)`: review/WIP burn-in HUD.

## 2. Studio Broadcast QC (`studio/pipeline/studio_qc.py`)

Runs brand-neutral technical, safety, loudness, perceptual, and diagnostic checks:

```bash
python3 studio/pipeline/studio_qc.py productions/<ep>/output/final.mp4 \
  --audio-profile social_youtube \
  --scopes-dir productions/<ep>/output/scopes \
  --json-out productions/<ep>/output/studio_qc.json
```

Checks included:
- **Photosensitive Epilepsy (ITU-R BT.1702 / Harding):** detects `> 3 Hz` luminance flashes
  (`>= 20 cd/m²` delta) and saturated red flashes as hard failures.
- **Visual defect scan:** `blackdetect`, `freezedetect`, and `signalstats` luma range check.
- **Container/stream compliance:** verifies BT.709 primaries/transfer/matrix, CFR frame rate,
  and 48 kHz audio (unless `--allow-no-audio`).
- **Multi-profile BS.1770 loudness:** `--audio-profile {netflix,atsc_a85,ebu_r128,social_youtube,geoverum}`,
  plus optional `--stem <wav>` multi-stem headroom validation.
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

## 4. Studio Orchestrator, Critic Loop & Cloud GPU

- **DAG Orchestrator (`studio/pipeline/orchestrator.py`):** brand-neutral via `--brand studio-default`
  (or `--brand geoverum`). Supports `--studio-qc`, `--audio-profile`, `--rights-manifest`,
  `--resolve-handoff`, `--prev-report` (beat-freeze continuity across critic iterations),
  `--vlm-backend cmd --vlm-cmd '...'`, and `--dry-run`.
- **Critic Loop (`studio/pipeline/critic_loop.py`):** ingests craft, visual, audio, `studio_qc`,
  `rights_audit`, and VLM reports; freezes passing beats (`<= 3` iterations max) and routes
  act-level faults to all non-frozen beats in that act.
- **Cloud GPU (`infra/modal/render_fframes.py`):** supports `--mode gpu|parallel`,
  `--render-pass full|clean_plate|overlay_alpha`, and `--allow-no-audio`.
