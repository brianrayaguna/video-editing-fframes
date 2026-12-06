# SkSL Post-FX Shaders, Color Science & Media Prep

Use this reference for GPU look development, filmic finishing, 3D LUT grading, deterministic
particles, and offline archival media preparation.

## 1. Screen-Space Post-FX (`fframes_studio_kit::shaders::post_fx`)

All post-FX builders return a `StudioShader` (`pub shader: Shader`, `pub uniforms: ShaderUniforms`)
cached via `OnceLock<Shader>` and reading already-rendered frame pixels via Skia's `uBackdrop`:

```rust
use fframes_studio_kit::shaders::{post_fx, color_grade::{self, PrimaryGrade, ToneMapCurve}};

let grade = color_grade::primary_grade(PrimaryGrade {
    exposure_ev: 0.15,
    contrast: 1.08,
    gain: [1.02, 1.0, 0.98],
    saturation: 1.04,
    tone_map: ToneMapCurve::AgxPunchy,
    ..PrimaryGrade::default()
});
let finish = post_fx::ign_dither(1.0); // call last to eliminate 8-bit gradient banding
let graded_img = grade.draw(&frame);
let dithered_img = finish.draw(&frame);
```

Available `post_fx` presets:
- `ign_dither(strength_lsb)` — Interleaved Gradient Noise dithering (apply as final pass).
- `film_grain(intensity, size_px, monochrome)` — deterministic frame-seeded film grain.
- `halation(threshold, radius_px, intensity)` — warm highlight halation bloom.
- `radial_ca(strength_px)` — subtle radial chromatic aberration at frame corners.
- `vignette(falloff, smoothness)` — optical lens falloff.
- `directional_blur(vx_px, vy_px, samples)` — motion-vector directional blur for whip pans.
- `heat_haze(amplitude_px, freq, speed)` — sinusoidal atmospheric refraction.
- `archival_texture(paper_strength, dust_density)` — deterministic paper grain and dust specks.

## 2. Color Grading & `.cube` 3D LUTs (`fframes_studio_kit::shaders::color_grade`)

- `PrimaryGrade`: `exposure_ev`, `contrast`, `pivot`, `lift`, `gamma`, `gain`, `offset`,
  `saturation`, `dither_lsb`, and selectable `ToneMapCurve::{None, AcesFitted, AgxPunchy}`.
- `CubeLut::parse(text)` parses standard Adobe/DaVinci `.cube` 3D LUTs (supports `LUT_3D_SIZE`,
  `DOMAIN_MIN`/`DOMAIN_MAX`), evaluates `sample_trilinear([r, g, b])` on CPU, or packs a 2D
  unwrapped strip via `to_rgba_strip()` for GPU grading with `lut3d_backdrop(&strip, size, intensity)`.
- Always set `YuvMatrix::Bt709` on HD/UHD exports (`fframes_studio_kit::delivery::encoder_options_for_codec`)
  so graded colors do not shift against `fframes`'s `Bt601` default.

## 3. Procedural SkSL, Particles & Parametric Variants

- `shaders::procedural_sksl`: `sdf_rounded_box(corner_radius, feather)`, `fbm_noise(scale, warp_strength, speed)`,
  and `chroma_luma_key(key_rgb, similarity, smoothness, spill_suppress, edge_choke)` for keying.
- `fframes_studio_kit::procedural`: closed-form stateless `eval_particles_at(&ParticleSpec, time_s)`
  (seeded with `SplitMix64`, safe for out-of-order multi-threaded `render_frame`),
  `PrecomputedTrajectory` for baked physics curves, and `load_parametric_variants_json` for
  data-driven batch renders.
- Verify custom SkSL shaders compile with `fframes_skia_renderer::render::compile_shader(&shader)`
  (requires Skia GPU or `SkiaCpuCtx`; tiny-skia CPU backend skips shaders).

## 4. Offline Media Prep (`studio/pipeline/media_prep.py`)

Preprocess raw/archival clips into edit-ready CFR BT.709 intermediates before importing into `media/`:

```bash
# Convert VFR / speed-ramp footage to clean CFR BT.709 (syncs audio via atempo when speed != 1.0)
python3 studio/pipeline/media_prep.py retime raw.mp4 media/clip_cfr.mp4 --fps 30 --speed 1.0
# Deinterlace (bwdif), deflicker, and denoise (hqdn3d) archival footage (all on by default; disable via --no-*)
python3 studio/pipeline/media_prep.py restore archival.mov media/archival_clean.mp4
# Zero-stretch aspect fitting (mode: pillarbox_blur or cover_crop; normalizes non-square SAR first)
python3 studio/pipeline/media_prep.py fit-aspect source_16x9.mp4 media/vertical_fit.mp4 --width 1080 --height 1920 --mode pillarbox_blur
```

Add `--dry-run` to print the FFmpeg command without executing. Or run via `just media-prep <subcommand> <args...>`.
