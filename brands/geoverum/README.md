# Geoverum Brand Profile (`brands/geoverum/`)

Self-contained programmatic video brand profile for **Geoverum** (`1080×1920 @ 30 FPS` cartographic short-form storytelling), calibrated from **full 30 FPS FFmpeg + Apple Vision OCR + 30 Hz spectral analysis of 20 reference videos (43,744 frames)** and validated via closed-loop **1:1 `fframes` Skia Metal replication benchmarks**.

## Structure

- [brand.json](brand.json) — Master brand identity (`schema_version: 3`), canvas format, and kit mapping.
- `tokens/` — W3C DTCG design tokens ([foundation.tokens.json](tokens/foundation.tokens.json), [motion.tokens.json](tokens/motion.tokens.json), [camera.tokens.json](tokens/camera.tokens.json), [audio.tokens.json](tokens/audio.tokens.json)).
- `playbooks/` — 9 calibrated studio playbooks:
  - [AI_END_TO_END_CONCEPT_PIPELINE_PLAYBOOK.md](playbooks/AI_END_TO_END_CONCEPT_PIPELINE_PLAYBOOK.md) — 7-stage deterministic workflow from raw topic to verified 30 FPS render.
  - [PSYCHOLOGY_CREATIVITY_AND_VIRALITY_PLAYBOOK.md](playbooks/PSYCHOLOGY_CREATIVITY_AND_VIRALITY_PLAYBOOK.md) — 0–4s curiosity gap, Zeigarnik loops, `1.93s` pattern-interrupt cadence, and 5 operational creativity operators.
  - [STORYTELLING_COPYWRITING_AND_MINDSET_PLAYBOOK.md](playbooks/STORYTELLING_COPYWRITING_AND_MINDSET_PLAYBOOK.md) — 5 narrative archetypes, `192 WPM` / `3-word` copywriting, caption-to-visual sync, and 6-axis uniqueness.
  - [THREE_D_ASSETS_AND_VISUAL_GRAMMAR_PLAYBOOK.md](playbooks/THREE_D_ASSETS_AND_VISUAL_GRAMMAR_PLAYBOOK.md) — 5-modality decision matrix (3D map, 3D globe, 3D mountain oblique, 2D cross-section cutaway, live data radar) and asset craft standards.
  - [EDITORIAL_CRAFT_AND_ANTI_SLOP.md](playbooks/EDITORIAL_CRAFT_AND_ANTI_SLOP.md) — 9 hard editorial bans enforced by automated linters.
  - [VISUAL_AND_GLOW_PLAYBOOK.md](playbooks/VISUAL_AND_GLOW_PLAYBOOK.md) — Split-tone color grading (`luma 85.6`, `sat 0.56`, `14.3%` vignette), semantic color pairs, tonal-in-fill, and performance-aware 3-octave Deep Glow.
  - [TYPOGRAPHY_AND_MOTION_PLAYBOOK.md](playbooks/TYPOGRAPHY_AND_MOTION_PLAYBOOK.md) — Perceptual reasons behind each typographic style, 5-tier scale hierarchy (`2.7×` hero/sub ratio), and frame-exact entrance/exit timings.
  - [CAMERA_AND_TRANSITIONS_PLAYBOOK.md](playbooks/CAMERA_AND_TRANSITIONS_PLAYBOOK.md) — C1 Fritsch-Carlson `BakedCameraPath` (`<= 0.05 px/f²` hold jerk), `9f` swooshes, `15.9°/s` dynamic roll, and transition/cut matrix.
  - [AUDIO_AND_PACING_PLAYBOOK.md](playbooks/AUDIO_AND_PACING_PLAYBOOK.md) — `-18.6 LUFS`, `-20 dB` `120–300 Hz` music ducking, `-3.5f` (`-117 ms`) AV transition pre-lap, and 3-class SFX matrix.
- `exemplars/` — 14 visual 6-frame motion-strip exemplars (`manifest.json` v2.0.0) + retrieval helper (`retrieve_exemplars.py`).
- `memory/` — 14 scoped craft lessons (`lessons.json`) linked to compiled L2 rules.
- `schemas/` — JSON Schemas for sample analysis and episode specs (`uniqueness_signature` + `psychology_architecture`).
- `analysis/` — 30 FPS FFmpeg analyzer ([analyze_samples.py](analysis/analyze_samples.py)), Anti-AI-Slop linter ([lint_anti_slop.py](analysis/lint_anti_slop.py)), Spatio-Temporal Craft Verifier ([verify_craft.py](analysis/verify_craft.py)), and 20-sample corpus index ([corpus_manifest.json](analysis/corpus_manifest.json)).
- `kit/` — Reusable Rust crate (`fframes-geoverum-kit`) depending only on `fframes`.

## Adding More Sample Videos Incrementally

```bash
python3 brands/geoverum/analysis/analyze_samples.py \
  --input-dir "/path/to/reference-videos" \
  --out-dir /tmp/geoverum_analysis_cache \
  --skip-frame-dump
```
