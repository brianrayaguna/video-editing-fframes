# Geoverum Brand Profile (`brands/geoverum/`)

Self-contained programmatic video brand profile for **Geoverum** (`1080×1920 @ 30 FPS` cartographic short-form storytelling) built on `fframes` Skia Metal rendering.

## Structure

- [brand.json](brand.json) — Master brand identity, canvas format, and kit mapping.
- `tokens/` — W3C DTCG design tokens ([foundation.tokens.json](tokens/foundation.tokens.json), [motion.tokens.json](tokens/motion.tokens.json), [camera.tokens.json](tokens/camera.tokens.json), [audio.tokens.json](tokens/audio.tokens.json)).
- `playbooks/` — 9 studio playbooks:
  - [AI_END_TO_END_CONCEPT_PIPELINE_PLAYBOOK.md](playbooks/AI_END_TO_END_CONCEPT_PIPELINE_PLAYBOOK.md) — 7-stage deterministic workflow from raw topic to verified 30 FPS render.
  - [PSYCHOLOGY_CREATIVITY_AND_VIRALITY_PLAYBOOK.md](playbooks/PSYCHOLOGY_CREATIVITY_AND_VIRALITY_PLAYBOOK.md) — 0–4s curiosity gap, Zeigarnik loops, `1.935s` pattern-interrupt cadence, and 7 operational creativity operators.
  - [STORYTELLING_COPYWRITING_AND_MINDSET_PLAYBOOK.md](playbooks/STORYTELLING_COPYWRITING_AND_MINDSET_PLAYBOOK.md) — 6 narrative archetypes, `195 WPM` / `3-word` copywriting, caption-to-visual sync, and 6-axis uniqueness.
  - [THREE_D_ASSETS_AND_VISUAL_GRAMMAR_PLAYBOOK.md](playbooks/THREE_D_ASSETS_AND_VISUAL_GRAMMAR_PLAYBOOK.md) — 7-modality visual decision matrix (3D map, 3D globe, 3D mountain oblique, 2D cross-section cutaway, cobalt blueprint fact-sheet, scientific/reality cuts, tactile physical props) and asset craft standards.
  - [EDITORIAL_CRAFT_AND_ANTI_SLOP.md](playbooks/EDITORIAL_CRAFT_AND_ANTI_SLOP.md) — 11 hard editorial standards enforced by automated linters.
  - [VISUAL_AND_GLOW_PLAYBOOK.md](playbooks/VISUAL_AND_GLOW_PLAYBOOK.md) — Split-tone color grading (`luma 89.7`, `sat 0.574`, `16.5%` vignette), 13 visual worlds, 6-region choropleth palette, tonal-in-fill, and performance-aware 3-octave Deep Glow.
  - [TYPOGRAPHY_AND_MOTION_PLAYBOOK.md](playbooks/TYPOGRAPHY_AND_MOTION_PLAYBOOK.md) — Perceptual typography rules, 5-tier scale hierarchy + handwritten annotations, `Y = 71.44%` subtitle invariant, and frame-exact entrance/exit/mechanic timings.
  - [CAMERA_AND_TRANSITIONS_PLAYBOOK.md](playbooks/CAMERA_AND_TRANSITIONS_PLAYBOOK.md) — C1 Fritsch-Carlson `BakedCameraPath` (`<= 0.05 px/f²` hold jerk), motivated optical/dimensional morphs (3D-horizon-to-2D cutaway, DoF rack-focus prop wipes, 35mm film gates, 3D book page curls), and transition decision matrix.
  - [AUDIO_AND_PACING_PLAYBOOK.md](playbooks/AUDIO_AND_PACING_PLAYBOOK.md) — `-18.6 LUFS` broadcast / `-14.5 LUFS` hot-social profiles, `-20 dB` `120–300 Hz` music ducking, `-3.5..-4f` (`-117..-133 ms`) AV transition pre-lap, diegetic world foley switching, and 3-class SFX matrix.
- `exemplars/` — 34 visual 6-frame motion-strip exemplars ([manifest.json](exemplars/manifest.json)) + retrieval helper (`retrieve_exemplars.py`).
- `memory/` — 28 scoped craft lessons ([lessons.json](memory/lessons.json)) linked to compiled rules and kit primitives.
- `schemas/` — JSON Schemas for sample analysis and episode specs (`uniqueness_signature` + `psychology_architecture`).
- `analysis/` — 30 FPS FFmpeg analyzer ([analyze_samples.py](analysis/analyze_samples.py)), Anti-AI-Slop linter ([lint_anti_slop.py](analysis/lint_anti_slop.py)), Spatio-Temporal Craft Verifier ([verify_craft.py](analysis/verify_craft.py)), corpus index ([corpus_manifest.json](analysis/corpus_manifest.json)), and telemetry benchmark ([calibration_report.json](analysis/calibration_report.json)).
- `kit/` — Reusable Rust crate (`fframes-geoverum-kit`) depending only on `fframes`.

## Adding More Sample Videos Incrementally

```bash
python3 brands/geoverum/analysis/analyze_samples.py \
  --input-dir "/path/to/reference-videos" \
  --out-dir /tmp/geoverum_analysis_cache \
  --skip-frame-dump
```
