# Studio-Grade `fframes` Video Architecture: 18-Domain Audit & Target Design

Technical gap analysis and target system architecture mapping the 18-domain *Master Checklist Editing & Produksi Video fframes (Standar Studio)* onto the current `video-editing-fframes` repository while preserving 1:1 upstream neutrality of `fframes` core crates.

---

## 1. Architectural Invariants & Layer Topology

The repository enforces a strict unidirectional dependency boundary so upstream `dmtrKovalenko/fframes` updates merge cleanly and independent brands coexist without coupling:

```text
productions/<episode> (Standalone or Branded)
        │
        ├──► brands/<brand-id>/kit      (Brand tokens, palettes, signature mechanics)
        │           │
        │           ▼
        ├──► studio/fframes-studio-kit  (Brand-neutral Rust craft, SkSL post-FX, audio chains, delivery)
        ├──► studio/fframes-director    (Brand-neutral RationalTime IR, editorial grammar, OTIO v0.18)
        ├──► studio/pipeline            (Brand-neutral Python alignment, audio-reactive, QC, rights, critic)
        │           │
        │           ▼
        └──► fframes*                   (1:1 upstream neutral core engine — zero brand/studio edits)
```

### Non-Negotiable Constraints

1. **Zero Core Engine Modifications:** `fframes`, `fframes-media`, `fframes-skia-renderer`, `fframes-native-player`, `fframes-three-d`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, and `cargo-fframes` remain untouched and brand-agnostic.
2. **Pure Deterministic `render_frame`:** Zero runtime disk/network I/O inside `render_frame`; seeded PRNG only; precompute heavy geometry, DEMs, camera paths, and audio-reactive features before frame rendering.
3. **Reuse Existing Native Capabilities First:** Build on existing `fframes` primitives (`AudioTrack` `Effect` DSP chain, `Shader::sksl` + `uBackdrop`, `YuvMatrix::Bt709`, `prores_ks`, `fframes::three_d` DoF/motion blur/ACES/glTF) and local FFmpeg 9.0.2 (`blackdetect`, `freezedetect`, `ebur128`, `signalstats`, `ssim`, `psnr`, `lut3d`, `prores_ks`, `libx264`, `libx265`, `libsvtav1`; `libvmaf` optional/auto-detected).
4. **Backward Compatibility for `brands/geoverum/`:** Modules promoted from `brands/geoverum/kit` (`resolve`, `camera`, `drone3d`) are re-exported under their existing paths in `fframes-geoverum-kit` so `just test` and `just studio-test` never regress.
5. **macOS Feature Isolation:** Workspace checks on macOS never unify `metal` and `vulkan` features (matching `just check`).

---

## 2. Repository Baseline & 18-Domain Coverage Matrix

| # | Studio Domain | Current State | Existing Local Assets | Target Subsystem |
|---|---|---:|---|---|
| 1 | Pre-Production & Blueprinting | Partial (Geoverum-only) | `brands/geoverum/schemas/episode_spec.schema.json`, `validate_spec.py` | **P3** (`studio/schemas/studio_blueprint.schema.json`, `fframes-director from-spec`) |
| 2 | Storytelling, Narrative & Psychology | Strong (IR + Geoverum) | `fframes-director/ir.rs` (`NarrativeValueShift`), `episode_spec.schema.json` | **P3** (enforce `min_interval_s`, turning-point bounds, retention curve, causality fields) |
| 3 | Film Editing Grammar & Continuity | Partial | `ir.rs` (`audio_prelap_f`, `visual_anticipation_lead_f`, `transition_out`) | **P3** (`EditGrammar`: cut kind, J/L post-lap, 180° axis side, 30° rule, shot size, eye-trace anchor) |
| 4 | Transitions & Scene Choreography | Partial (Geoverum-only) | `fframes` `Overlap`, Geoverum wipes/flythroughs | **P1** (brand-neutral transition primitives) + **P3** (OTIO `Transition.1` `SMPTE_Dissolve`) |
| 5 | Cinematography, Framing & Virtual Camera | Strong (trapped in Geoverum) | `drone3d.rs`, `camera.rs`, `fframes-three-d` DoF/motion blur | **P1** (promote `camera`/`drone3d`; add shot sizes, FOV/dolly-zoom, Perlin handheld, composition guides) |
| 6 | Motion Design, Timing & Physics | Strong | `fframes` `CubicBezier`/`Spring`, `camera.rs` splines | **P1** (`motion.rs`: $\zeta$-calibrated springs, cascade/stagger, 12fps posterized step, orient-to-path) |
| 7 | Composition, Layout & Visual Hierarchy | Partial (9:16 only) | `geoverum` `safe_zone`, `verify_craft.py`, `lint_anti_slop.py` | **P1** (parametric 16:9/9:16/1:1/4:5 safe zones & grids) + **P4** (eye-trace & brand-neutral linter) |
| 8 | Kinetic Typography, Titles & Subtitles | Partial | `fframes` `Captions`, `voice_align.py`, Geoverum typography | **P1** (kinetic reveals, scrims, rag control) + **P4** (`voice_align.py` `--subtitle`, 17–20 CPS, 2-line cap, shot-change snapping) |
| 9 | 2D Vector, Compositing & SkSL Shaders | Engine Ready / Kit Missing | `fframes-skia-renderer` (`uBackdrop`, 16 blend modes, SVG filters) | **P2** (`studio/fframes-studio-kit/src/shaders/`: IGN/blue-noise dither, film grain, halation, bloom, CA, directional blur, SDF, noise, displacement, shadows) |
| 10 | 3D Motion, Lighting & Cartographic Viz | Strong (trapped in Geoverum) | `fframes-three-d`, `hd_terrain`, `globe3d`, `airliner3d`, `biome3d` | **P1** (3-point lighting ratio presets 2:1–16:1, quaternion/SLERP rig, Douglas-Peucker LOD, data-viz primitives) |
| 11 | Footage, Archival Media & Hybrid Compositing | Basic | `fframes` `Clip`, video-frame `Shader` | **P2** (`studio/pipeline/media_prep.py` restoration/CFR/optical-flow/4:3-safe + SkSL chroma/luma key with spill suppression) |
| 12 | Procedural, Parametric & Audio-Reactive | Missing | `fframes` `audio_analysis.rs`, `three_d::Particles` | **P2** (stateless $f(t)$ particles, seeded PRNG, `audio_features.py` envelope/FFT/onset JSON + Rust loader, parametric CSV/JSON batch runner) |
| 13 | Color Science, Grading & Look Dev | Partial / Gap | `YuvMatrix::Bt709` (non-default!), `ToneMapping::{Aces, Neutral}` | **P2** (SkSL primary grade, ACES/AgX roll-off, `.cube` 3D LUT loader/shader, dither) + **P4** (FFmpeg scopes PNG) |
| 14 | Studio Audio Post-Production & Mixing | Engine Strong / Unwrapped | `fframes/src/audio_effects.rs` (biquads, compressor, NormalizeLufs, width) | **P1** (`audio.rs`: DX/MX/FX/Ambience stems, Netflix/ATSC/EBU/Social loudness profiles, vocal chain, seeded SFX variation) |
| 15 | Multi-Format, Localization & Accessibility | Minimal | `RenderPass::CleanPlate` (in Geoverum) | **P1** (`AspectProfile` reframing, clean-feed flag, i18n +30% buffer, colorblind safety) + **P4** (SDH cue preservation) |
| 16 | Rights, Licensing, Provenance & Fact-Check | Partial (Asset manifests only) | `assets/fonts/MANIFEST.json`, `assets/maps/CREDITS.json` | **P4** (`rights_manifest.schema.json`, `rights_audit.py`, fix missing `ne_10m_admin_0_map_subunits.geojson`) |
| 17 | Mastering, FFmpeg Delivery & Studio QC | Partial (ProRes + Geoverum MP4) | `resolve.rs`, `resolve_handoff.py`, `analyze_samples.py`, `infra/modal/` | **P1** (H.264/HEVC/AV1/ProRes Bt.709 closed-GOP 48kHz presets + burn-in TC) + **P4** (`studio_qc.py`: ITU-R BT.1702 PSE, black/freeze/clip, SSIM/PSNR/VMAF, multi-profile audio QC, stem sum, A/B split, Modal pass support) |
| 18 | AI Editing & Self-Critique Intelligence | Strong (Geoverum-coupled) | `critic_loop.py`, `orchestrator.py`, `.agents/skills/fframes-video/` | **P4** (decouple `studio/pipeline/` via `brand_profile.py`, wire VLM/advisories/handoff) + **P5** (upgrade `.agents/skills/fframes-video/`, fix Geoverum schema/token/lesson drifts) |

---

## 3. Verified Technical & Broadcast Standards

1. **ITU-R BT.1702-3 Photosensitive Epilepsy (PSE) Flash Gate:** Flag any rolling 1.0 s window containing `> 3` opposing luminance flashes (`>= 20%` luminance delta with darker state `< 0.80` normalized) or saturated red transitions (`R/(R+G+B) >= 0.80` & `R - max(G,B) >= 0.25`) affecting `>= 25%` of total frame pixel area.
2. **Netflix Timed Text Style Guide (Broadcast Subtitle Mode):** Max 2 lines per cue, max 42 characters per line (Latin), reading speed `17–20 CPS` (adult) / `13–17 CPS` (kids), duration `20f..=7.0s` (at 24 fps, scaled by FPS), minimum `2`-frame gap between consecutive cues, and shot-change snapping avoiding the 1–7 frame crossing zone (snap to cut if `<= 7f`, or extend to `12f` if `8–11f`).
3. **ITU-R BS.1770-4 / Multi-Platform Loudness Profiles (48 kHz / 24-bit PCM master):**
   - `netflix`: `-27.0 LKFS` (±2.0 LU), `<= -2.0 dBTP`
   - `atsc_a85`: `-24.0 LKFS` (±2.0 LU), `<= -2.0 dBTP`
   - `ebu_r128`: `-23.0 LUFS` (±0.5 LU), `<= -1.0 dBTP`
   - `social_youtube`: `-14.0 LUFS` (±1.5 LU), `<= -1.0 dBTP`
   - `geoverum`: `-18.6 LUFS` (`[-21.0, -16.0]` hard / `[-19.2, -18.0]` target), `<= -1.5 dBTP`
4. **OpenTimelineIO (`OTIO v0.18`) DaVinci Resolve Interop:** Use exact `"SMPTE_Dissolve"` for `Transition.1`, match `in_offset`/`out_offset` `RationalTime` rates to timeline FPS, never place two transitions adjacent or at track ends, and verify adjacent clips carry sufficient source media handles.
5. **Color & Banding Mitigation on 8-Bit Skia Surfaces:** Because `fframes-skia-renderer` renders to 8-bit `RGBA8888` without native `Paint::set_dither` and `fframes` `EncoderOptions` defaults to `YuvMatrix::Bt601` / `44100 Hz`, all studio presets explicitly set `YuvMatrix::Bt709`, `sample_rate = 48000`, closed GOP (`2 * fps`), and pair gradient-heavy compositions with an SkSL `uBackdrop` Interleaved Gradient Noise (IGN) / blue-noise dithering pass (`±0.5 LSB`).

---

## 4. Five-Subsystem Execution Roadmap

Each subsystem has its own standalone implementation plan under `docs/superpowers/plans/` and ships working, independently tested software:

| Plan | Subsystem | Primary Crate / Directory | Depends On |
|---|---|---|---|
| **P1** | `2026-12-06-p1-fframes-studio-kit-foundation.md` | `studio/fframes-studio-kit` + `brands/geoverum/kit` re-exports | None |
| **P2** | `2026-12-06-p2-sksl-color-and-procedural.md` | `studio/fframes-studio-kit` (`shaders`, `color`, `procedural`, `audio_reactive`) + `studio/pipeline/{audio_features,media_prep}.py` | P1 |
| **P3** | `2026-12-06-p3-director-ir-blueprint-and-otio.md` | `studio/fframes-director` + `studio/schemas/` | None (parallel with P1) |
| **P4** | `2026-12-06-p4-brand-neutral-qc-rights-and-pipeline.md` | `studio/pipeline/` (`brand_profile`, `voice_align`, `studio_qc`, `rights_audit`, `critic_loop`, `orchestrator`, `resolve_handoff`) + `infra/modal/` | P3 (soft) |
| **P5** | `2026-12-06-p5-skills-and-brand-hygiene.md` | `.agents/skills/fframes-video/` + `brands/geoverum/` drift fixes + `assets/maps/CREDITS.json` + `justfile`/`README.md`/`AGENTS.md` | P1–P4 |
