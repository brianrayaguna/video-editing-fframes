# P2: SkSL Shader Suite, Color Science & Procedural/Audio-Reactive Graphics Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a verified SkSL GPU shader & color-science library inside `studio/fframes-studio-kit` (blue-noise/IGN dithering, film grain, ACES/AgX tone mapping, primary grading, `.cube` 3D LUTs, halation, bloom, radial CA, directional motion blur, SDF/noise, chroma/luma key with spill suppression), plus stateless $f(t)$ particles, audio-reactive precomputation (`studio/pipeline/audio_features.py`), and archival/footage prep (`studio/pipeline/media_prep.py`).

**Architecture:** All GPU shaders compile through `fframes::Shader::sksl(...)` and leverage `fframes-skia-renderer`'s native `uBackdrop` snapshot uniform—validated at test time via `fframes_skia_renderer::render::compile_shader` (zero modifications to core crates). Heavy temporal analysis (audio envelope/FFT/onsets, archival deinterlacing/retiming/optical-flow) runs offline in Python + FFmpeg + NumPy and emits deterministic JSON/video artifacts ingested by pure `render_frame`.

**Tech Stack:** Rust 2024 (`fframes`, `fframes-studio-kit`, optional feature `skia_tests` pulling `dep:fframes_skia_renderer` for SkSL compile tests so macOS `just check` never pulls unfeatured Skia), SkSL, Python 3 stdlib + NumPy + FFmpeg 9.0.2.

**Spec:** `docs/research/2026-12-06-studio-architecture-18-domains.md` (Domains 9, 11, 12, 13).

## Global Constraints

- Zero edits to core `fframes*` crates.
- Every SkSL shader in `studio/fframes-studio-kit/src/shaders/` MUST pass real `fframes_skia_renderer::render::compile_shader` compilation tests (no unverified shader strings).
- `render_frame`-side particle and audio-reactive evaluators MUST be strictly stateless $O(1)$ / $O(N)$ functions of `(frame, seed, precomputed_data)` with zero runtime file I/O.
- Python scripts under `studio/pipeline/` use only Python 3 stdlib + `numpy` + `ffmpeg`/`ffprobe` (no `scipy`/`librosa`/`cv2` dependency).

## Review Focus

- **SkSL runtime syntax incompatibilities:** SkSL forbids certain GLSL idioms (`texture2D`, `gl_FragCoord`, implicit int->float casts, non-constant loop bounds). Every shader must be compiled by Skia's `RuntimeEffect` compiler in unit tests.
- **Malformed `.cube` 3D LUT files:** LUT files with `#` comments, `TITLE`, `DOMAIN_MIN`/`DOMAIN_MAX`, `\r\n` line endings, or truncated entry counts must parse cleanly or return a typed `LutError` without panicking.
- **Silent or ultra-short audio tracks in `audio_features.py`:** All-zero audio or `< 1` frame audio must output finite zeroed arrays (`0.0`, no `NaN`/`-inf` dB or division-by-zero in FFT normalization).
- **Audio-reactive frame index out-of-bounds:** Querying `AudioReactiveTrack::sample(frame)` beyond the track's last frame must clamp to `0.0` (silent tail) rather than panicking.
- **Aspect-ratio conversion without distortion in `media_prep.py`:** Converting 4:3 archival footage into 16:9 or 9:16 must never stretch pixels; blur-pillarbox or center-crop filters must enforce integer even dimensions (`% 2 == 0`) for `yuv420p`.

---

## File Structure

- Create: `studio/fframes-studio-kit/src/shaders/mod.rs` — Shader catalog, uniform builders, and Skia compilation test suite.
- Create: `studio/fframes-studio-kit/src/shaders/post_fx.rs` — `uBackdrop` SkSL shaders: `ign_dither_shader` (8-bit banding prevention), `film_grain_shader`, `halation_shader`, `radial_ca_shader`, `vignette_shader`, `directional_blur_shader`, `heat_haze_shader`, `archival_texture_shader`.
- Create: `studio/fframes-studio-kit/src/shaders/color_grade.rs` — `uBackdrop` SkSL shaders: `primary_grade_shader` (exposure, contrast, pivot, lift/gamma/gain, saturation, ACES/AgX filmic shoulder/toe roll-off), `lut3d_backdrop_shader`, plus `.cube` parser (`CubeLut::parse`, `CubeLut::sample_trilinear`, `CubeLut::to_rgba_strip_png_bytes`).
- Create: `studio/fframes-studio-kit/src/shaders/procedural_sksl.rs` — Standalone/keying SkSL shaders: `sdf_shape_shader` (rounded box/circle/ring/smooth-min), `fbm_noise_shader` (Simplex/Worley/FBM + domain warping), `chroma_luma_key_shader` (HSV/YCbCr key + spill suppression + edge choke).
- Create: `studio/fframes-studio-kit/src/procedural.rs` — Stateless analytical particle system `ParticleEmitter` (`particles_at(time_s: f32) -> Vec<ParticleState>`), `PrecomputedTrajectory` (baked boids/ribbon JSON loader), `ParametricBatchRow` CSV/JSON ingestion.
- Create: `studio/fframes-studio-kit/src/audio_reactive.rs` — `AudioReactiveTrack` (`from_json_str`, `envelope_at`, `band_at`, `is_onset_near`, `smoothed_energy`).
- Create: `studio/pipeline/audio_features.py` — Offline FFmpeg + NumPy audio-reactive extractor (per-frame RMS envelope, 4-band FFT `sub`/`low`/`mid`/`high`, spectral-flux onset/beat detection -> deterministic JSON).
- Create: `studio/pipeline/media_prep.py` — Offline FFmpeg footage/archival prep (`cfr_retime`, `speed_ramp_optical_flow`, `restore_archival` [`bwdif`, `deflicker`, `hqdn3d`], `fit_aspect_no_stretch` [`pillarbox_blur` | `cover_crop`]).
- Create: `studio/pipeline/tests/test_p2_media_and_audio.py` — Unit tests for `audio_features.py` and `media_prep.py`.
- Modify: `studio/fframes-studio-kit/Cargo.toml` — Add optional `fframes_skia_renderer` behind feature `skia_tests = ["dep:fframes_skia_renderer"]` (mirroring `brands/geoverum/kit`'s `showcase` pattern so macOS `just check` never unifies Metal/Vulkan or compiles Skia from source) and `src/lib.rs` exports.

---

### Task 1: Core `uBackdrop` Post-FX Shaders (IGN Dither, Grain, Halation, CA, Vignette, Motion Blur, Haze)

**Files:**
- Create: `studio/fframes-studio-kit/src/shaders/mod.rs`
- Create: `studio/fframes-studio-kit/src/shaders/post_fx.rs`
- Modify: `studio/fframes-studio-kit/Cargo.toml`
- Modify: `studio/fframes-studio-kit/src/lib.rs`

**Interfaces:**
- Consumes: `fframes::{Shader, ShaderUniforms}`.
- Produces:
  - `ign_dither_shader(id: &str, strength_lsb: f32) -> Shader` (Jimenez Interleaved Gradient Noise `±0.5/255.0` animated per `iFrame`)
  - `film_grain_shader(id: &str, intensity: f32, size_px: f32, monochrome: bool) -> Shader`
  - `halation_shader(id: &str, threshold: f32, radius_px: f32, intensity: f32) -> Shader` (warm red-orange optical scatter around bright highlights)
  - `radial_ca_shader(id: &str, strength_px: f32) -> Shader` (edge-weighted R/G/B channel dispersion)
  - `vignette_shader(id: &str, falloff: f32, smoothness: f32) -> Shader`
  - `directional_blur_shader(id: &str, vx_px: f32, vy_px: f32, samples: i32) -> Shader` (180°-shutter 2D camera velocity blur over `uBackdrop`)
  - `heat_haze_shader(id: &str, amplitude_px: f32, freq: f32, speed: f32) -> Shader`
  - `archival_texture_shader(id: &str, paper_strength: f32, dust_density: f32) -> Shader`

- [ ] **Step 1: Write failing SkSL compile tests in `studio/fframes-studio-kit/src/shaders/mod.rs`**

Add `fframes_skia_renderer = { workspace = true, optional = true }` and `skia_tests = ["dep:fframes_skia_renderer"]` to `studio/fframes-studio-kit/Cargo.toml`. Gate Skia compiler tests with `#[cfg(feature = "skia_tests")]` (plus non-Skia uniform/source structural tests that always run):

```rust
#[cfg(feature = "skia_tests")]
#[test]
fn all_post_fx_sksl_shaders_compile_in_skia() {
    let shaders = [
        post_fx::ign_dither_shader("dither", 0.5),
        post_fx::film_grain_shader("grain", 0.04, 1.5, true),
        post_fx::halation_shader("halation", 0.78, 8.0, 0.35),
        post_fx::radial_ca_shader("ca", 2.0),
        post_fx::vignette_shader("vig", 0.18, 0.6),
        post_fx::directional_blur_shader("mblur", 14.0, 0.0, 8),
        post_fx::heat_haze_shader("haze", 3.0, 0.02, 1.5),
        post_fx::archival_texture_shader("paper", 0.08, 0.02),
    ];
    for shader in shaders {
        fframes_skia_renderer::render::compile_shader(&shader)
            .unwrap_or_else(|e| panic!("SkSL failed for {}: {e}", shader.id));
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-studio-kit --features skia_tests,fframes_skia_renderer/metal,fframes/videotoolbox --lib shaders` (macOS) or `cargo test -p fframes-studio-kit --features skia_tests --lib shaders` (Linux)
Expected: FAIL (modules do not exist).

- [ ] **Step 3: Implement `shaders/mod.rs` and `shaders/post_fx.rs`**

Write SkSL shaders using `uniform shader uBackdrop;`, explicit `float` literals, constant upper bounds in `for` loops (e.g. `for (int i = 0; i < 12; i++) { if (i >= uSamples) break; ... }`), and `uBackdrop.eval(coord)`.

- [ ] **Step 4: Run test to verify Skia compiles every shader cleanly**

Run: `cargo test -p fframes-studio-kit --features skia_tests,fframes_skia_renderer/metal,fframes/videotoolbox --lib shaders`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/fframes-studio-kit
git commit -m "feat(studio): add Skia-verified SkSL post-FX and IGN dithering shaders"
```

---

### Task 2: Color Science Shaders (Primary Grading, ACES/AgX Roll-Off, `.cube` 3D LUT) & Procedural/Keying Shaders

**Files:**
- Create: `studio/fframes-studio-kit/src/shaders/color_grade.rs`
- Create: `studio/fframes-studio-kit/src/shaders/procedural_sksl.rs`
- Modify: `studio/fframes-studio-kit/src/shaders/mod.rs`

**Interfaces:**
- Consumes: `fframes::{Shader, ShaderUniforms}`.
- Produces:
  - `ToneMapCurve::{None, AcesFitted, AgxPunchy}`
  - `PrimaryGrade { exposure_ev: f32, contrast: f32, pivot: f32, lift: [f32; 3], gamma: [f32; 3], gain: [f32; 3], offset: [f32; 3], saturation: f32, tone_map: ToneMapCurve, dither_lsb: f32 }`
  - `primary_grade_shader(id: &str, grade: PrimaryGrade) -> Shader`
  - `CubeLut { size: usize, domain_min: [f32; 3], domain_max: [f32; 3], entries: Vec<[f32; 3]> }` with `CubeLut::parse(src: &str) -> Result<Self, LutError>` and `CubeLut::sample_trilinear(&self, rgb: [f32; 3]) -> [f32; 3]`
  - `lut3d_backdrop_shader(id: &str, lut_strip_image: fframes::ImageData<'static>, lut_size: i32, intensity: f32) -> Shader`
  - `sdf_shape_shader(...) -> Shader`, `fbm_noise_shader(...) -> Shader`, `chroma_luma_key_shader(id: &str, key_rgb: [f32; 3], similarity: f32, smoothness: f32, spill_suppress: f32, edge_choke: f32) -> Shader`

- [ ] **Step 1: Write failing tests for `.cube` LUT parsing, trilinear sampling, and SkSL compilation**

```rust
#[test]
fn cube_lut_parses_comments_and_samples_identity() {
    let cube = "# test\nTITLE \"Id\"\nLUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    let lut = CubeLut::parse(cube).unwrap();
    let mid = lut.sample_trilinear([0.25, 0.5, 0.75]);
    assert!((mid[0] - 0.25).abs() < 1e-5 && (mid[1] - 0.5).abs() < 1e-5 && (mid[2] - 0.75).abs() < 1e-5);
    assert!(CubeLut::parse("LUT_3D_SIZE 2\n0 0 0\n").is_err());
}

#[cfg(feature = "skia_tests")]
#[test]
fn color_grade_and_procedural_shaders_compile_in_skia() {
    for shader in [
        color_grade::primary_grade_shader("grade", PrimaryGrade::default()),
        procedural_sksl::sdf_shape_shader("sdf", 0.2, 0.05),
        procedural_sksl::fbm_noise_shader("fbm", 4.0, 0.5, 1.0),
        procedural_sksl::chroma_luma_key_shader("key", [0.0, 1.0, 0.0], 0.35, 0.1, 0.6, 0.05),
    ] {
        fframes_skia_renderer::render::compile_shader(&shader)
            .unwrap_or_else(|e| panic!("SkSL failed for {}: {e}", shader.id));
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-studio-kit --features skia_tests,fframes_skia_renderer/metal,fframes/videotoolbox --lib shaders`
Expected: FAIL.

- [ ] **Step 3: Implement `color_grade.rs` and `procedural_sksl.rs`**

Implement sRGB <-> linear-light conversion inside `primary_grade_shader`, Narkowicz/Hill ACES fitted curve and Troy Sobotka AgX sigmoid inset/outset matrix approximation, strict `.cube` parser with `LutError` (`InvalidSize`, `EntryCountMismatch`, `ParseFloat`), 2D horizontal-slice 3D LUT sampler in `lut3d_backdrop_shader`, and spill-suppressed chroma/luma keying.

- [ ] **Step 4: Run test to verify pass**

Run: `cargo test -p fframes-studio-kit --features skia_tests,fframes_skia_renderer/metal,fframes/videotoolbox --lib shaders`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/fframes-studio-kit
git commit -m "feat(studio): add SkSL color grading, ACES/AgX, .cube 3D LUT, SDF, noise, and chroma key"
```

---

### Task 3: Stateless Analytical Particles, Audio-Reactive Rust Loader & Parametric Templates

**Files:**
- Create: `studio/fframes-studio-kit/src/procedural.rs`
- Create: `studio/fframes-studio-kit/src/audio_reactive.rs`
- Modify: `studio/fframes-studio-kit/src/lib.rs`

**Interfaces:**
- Consumes: `SplitMix64` from P1 Task 1; JSON schema produced by Task 4 (`audio_features.py`).
- Produces:
  - `ParticleSpec { count: usize, seed: u64, origin: (f32, f32), spread_x: f32, speed_min: f32, speed_max: f32, gravity_y: f32, life_s: f32, looping: bool }`
  - `ParticleState { x: f32, y: f32, vx: f32, vy: f32, age_norm: f32, radius: f32, alpha: f32 }`
  - `eval_particles_at(spec: &ParticleSpec, time_s: f32) -> Vec<ParticleState>`
  - `AudioReactiveTrack` (`fps: u32`, `frames: Vec<AudioFrameFeatures>`, `onset_frames: Vec<usize>`) with `from_json_str`, `envelope_at(frame: usize) -> f32`, `band_at(frame: usize, band: FreqBand) -> f32`, `is_onset_near(frame: usize, window_f: usize) -> bool`
  - `load_parametric_variants_json(raw: &str) -> Result<Vec<serde_json::Map<String, serde_json::Value>>, serde_json::Error>`

- [ ] **Step 1: Write failing unit tests in `procedural.rs` and `audio_reactive.rs`**

```rust
#[test]
fn stateless_particles_are_deterministic_and_frame_order_independent() {
    let spec = ParticleSpec { count: 24, seed: 7, origin: (540.0, 960.0), spread_x: 120.0, speed_min: 40.0, speed_max: 140.0, gravity_y: 90.0, life_s: 2.0, looping: true };
    let a = eval_particles_at(&spec, 1.35);
    let b = eval_particles_at(&spec, 1.35);
    assert_eq!(a.len(), 24);
    assert_eq!(a, b);
}

#[test]
fn audio_reactive_track_clamps_out_of_bounds_safely() {
    let raw = r#"{"fps":30,"onset_frames":[1],"frames":[{"rms":0.1,"sub":0.2,"low":0.3,"mid":0.4,"high":0.5},{"rms":0.9,"sub":0.8,"low":0.7,"mid":0.6,"high":0.5}]}"#;
    let track = AudioReactiveTrack::from_json_str(raw).unwrap();
    assert!((track.envelope_at(1) - 0.9).abs() < 1e-6);
    assert_eq!(track.envelope_at(999), 0.0);
    assert!(track.is_onset_near(2, 1));
    assert!(!track.is_onset_near(10, 1));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-studio-kit --lib`
Expected: FAIL.

- [ ] **Step 3: Implement `procedural.rs` and `audio_reactive.rs`**

Compute each particle $i$'s state purely analytically from `(seed ^ i, time_s)` using closed-form kinematics ($x = x_0 + v_x t$, $y = y_0 + v_y t + \frac{1}{2} g t^2$) with modular life wrap when `looping == true`.

- [ ] **Step 4: Run test to verify pass**

Run: `cargo test -p fframes-studio-kit --lib`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/fframes-studio-kit
git commit -m "feat(studio): add stateless analytical particles and audio-reactive loader"
```

---

### Task 4: Offline Audio-Reactive Feature Extractor (`audio_features.py`) & Archival Media Prep (`media_prep.py`)

**Files:**
- Create: `studio/pipeline/audio_features.py`
- Create: `studio/pipeline/media_prep.py`
- Create: `studio/pipeline/tests/test_p2_media_and_audio.py`

**Interfaces:**
- Consumes: Local `ffmpeg`/`ffprobe`, Python `numpy`.
- Produces:
  - `studio/pipeline/audio_features.py`: `extract_audio_features(audio_path: Path, fps: int = 30) -> dict` (matches `AudioReactiveTrack` JSON schema: `fps`, `frames[{rms, sub, low, mid, high}]`, `onset_frames`, `estimated_bpm`) + CLI `--audio <path> --fps 30 --out <json>`.
  - `studio/pipeline/media_prep.py`:
    - `build_cfr_retime_cmd(src: Path, dst: Path, fps: float, optical_flow: bool = False) -> list[str]`
    - `build_archival_restore_cmd(src: Path, dst: Path, *, deinterlace: bool = True, deflicker: bool = True, denoise: bool = True) -> list[str]`
    - `build_aspect_fit_cmd(src: Path, dst: Path, width: int, height: int, mode: str = "pillarbox_blur") -> list[str]` (`pillarbox_blur` | `cover_crop`, enforces even dimensions, zero stretch)
    - CLI subcommands: `retime`, `restore`, `fit-aspect`.

- [ ] **Step 1: Write failing unit tests in `studio/pipeline/tests/test_p2_media_and_audio.py`**

Generate a temporary 1.0 s WAV file with a 440 Hz burst at 0.5 s and a 0.5 s silent WAV file using Python `wave` + `struct` (no external media needed). Assert:
- `extract_audio_features(burst_wav, fps=30)` returns `30` frames, `onset_frames` contains a frame within `13..=17`, and `mid` energy peaks higher than `sub` at frame 15.
- `extract_audio_features(silent_wav, fps=30)` returns finite `0.0` values with zero `NaN` and empty `onset_frames`.
- `build_aspect_fit_cmd(..., 1080, 1920, "pillarbox_blur")` contains `force_original_aspect_ratio=decrease` and `boxblur`, never bare stretched `scale=1080:1920`.
- `build_archival_restore_cmd` emits `bwdif`, `deflicker`, `hqdn3d`, and `-color_primaries bt709`.

- [ ] **Step 2: Run test to verify it fails**

Run: `python3 -m unittest studio/pipeline/tests/test_p2_media_and_audio.py -v`
Expected: FAIL (`ModuleNotFoundError`).

- [ ] **Step 3: Implement `studio/pipeline/audio_features.py` and `studio/pipeline/media_prep.py`**

Decode mono 48 kHz `f32le` via FFmpeg pipe, apply Hann-windowed `np.fft.rfft` per frame window (`sub: 20-120`, `low: 120-300`, `mid: 300-3500`, `high: 3500-12000 Hz`), detect spectral-flux peaks above adaptive median threshold (`> 1.8x` local median with `>= 4`-frame refractory window). In `media_prep.py`, force `-vsync cfr`, `yuv420p` (or `yuv422p10le` when `.mov`), and explicit BT.709 color tags.

- [ ] **Step 4: Run test to verify pass**

Run: `python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/pipeline/audio_features.py studio/pipeline/media_prep.py studio/pipeline/tests/test_p2_media_and_audio.py
git commit -m "feat(studio): add offline audio-reactive feature extractor and archival media prep CLI"
```
