# P1: `fframes-studio-kit` Brand-Neutral Foundation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Create the brand-neutral Rust craft crate `studio/fframes-studio-kit` by promoting generic studio primitives out of `brands/geoverum/kit` (preserving backward-compatible re-exports) and adding reusable camera/optics, motion physics, transitions, multi-format safe zones, studio audio stem/DSP chains, 3-point lighting, and broadcast/Resolve delivery presets.

**Architecture:** `studio/fframes-studio-kit` is added to the root Cargo workspace as a sibling of `studio/fframes-director` depending solely on neutral `fframes` (with optional `three_d` feature forwarding `fframes/3d` and `fframes/wgpu`). `brands/geoverum/kit` depends on `fframes-studio-kit` and re-exports promoted modules (`resolve`, `camera`, `drone3d`) so existing examples and unit tests pass unchanged. Core `fframes*` crates are never modified.

**Tech Stack:** Rust 2024, `fframes` (`compile-time-svgtree`, optional `3d`/`wgpu`), `serde`/`serde_json`, `just` workspace runner.

**Spec:** `docs/research/2026-12-06-studio-architecture-18-domains.md` (Domains 4, 5, 6, 7, 8, 10, 14, 15, 17).

## Global Constraints

- Zero edits to upstream core engine crates (`fframes*`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, `cargo-fframes`).
- `render_frame`-callable functions are pure, deterministic, panic-free, and perform zero runtime disk or network I/O.
- All studio delivery encoder presets explicitly set `YuvMatrix::Bt709` (never relying on `fframes`'s `Bt601` default) and `sample_rate = 48_000`.
- macOS checks run via `just check` (never unifying `metal` and `vulkan` features).
- Every existing test in `cargo test -p fframes-geoverum-kit --lib` continues to pass without breaking public imports.

## Review Focus

- **Zero-duration or negative-duration animations/transitions:** Calling spring, stagger, or transition evaluators with `duration <= 0.0` or `t` outside `[0.0, 1.0]` must clamp cleanly without NaN, division by zero, or panic.
- **Degenerate optical/framing inputs:** `dolly_zoom_fov_deg` with zero/negative distance or `fov_deg` outside `(1.0, 175.0)` must clamp safely rather than returning `NaN`/`inf`.
- **Aspect-ratio reframing on extreme/custom dimensions:** `SafeZone::for_aspect` and `AspectProfile::reframe_rect` must keep inner safe rectangles strictly inside `(0..width, 0..height)` even on small preview resolutions (e.g. `360x640`).
- **Audio DSP parameter sanitization:** Passing zero/negative frequency or `q <= 0.0` to vocal/music chain helpers or extreme seed values to `SfxVariant::seeded` must produce bounded, finite dB and rate multipliers (`rate` within `0.05..=20.0`).
- **Colorblind WCAG contrast & empty strings:** `contrast_ratio` / `is_colorblind_safe` and `rag_wrap_lines` must handle identical colors (ratio `1.0`), empty strings, and single tokens longer than max width without panicking or looping infinitely.

---

## File Structure

- Create: `studio/fframes-studio-kit/Cargo.toml` — Workspace crate manifest (`fframes-studio-kit`, optional `three_d` feature).
- Create: `studio/fframes-studio-kit/src/lib.rs` — Public module exports and shared deterministic PRNG (`SplitMix64`).
- Create: `studio/fframes-studio-kit/src/delivery.rs` — Promoted `RenderPass` + `prores_422_hq`, `prores_4444_alpha`, plus `h264_master_bt709`, `hevc_master_bt709`, `av1_master_bt709` (closed GOP, 48 kHz), `DeliveryProfile`, and `render_burn_in_overlay` (timecode + shot ID).
- Create: `studio/fframes-studio-kit/src/camera.rs` — Promoted splines/log-zoom/`CameraState` + `ShotSize`, `CameraAngle`, `focal_length_to_vfov_deg`, `dolly_zoom_fov_deg`, `perlin_handheld_drift`, `render_composition_guides` (Rule of Thirds, Golden Ratio).
- Create: `studio/fframes-studio-kit/src/drone3d.rs` — Promoted `Drone3dRig`, `BakedCameraPath`, `LivingCameraDrift`, plus `Quat::slerp` camera orientation interpolation and `LightingRatio` (`1:1`..`16:1`) 3-point lighting preset builder (feature-gated `three_d`).
- Create: `studio/fframes-studio-kit/src/motion.rs` — Calibrated spring presets (`SPRING_CRITICAL`, `SPRING_EDITORIAL`, `SPRING_HERO`), `stagger_progress`, `posterize_frame`, `BezierCubic2D` (`sample`, `tangent_angle_deg`, `morph_paths`), `stroke_draw_on_attrs`.
- Create: `studio/fframes-studio-kit/src/transitions.rs` — Brand-neutral transition evaluators & SVG wrappers (`cross_dissolve_opacities`, `dip_to_black_opacity`, `alpha_wipe_clip`, `luma_wipe_mask`, `parallax_slide_offsets`, `push_through_scale_opacity`, `mask_reveal_clip`).
- Create: `studio/fframes-studio-kit/src/layout.rs` — `AspectProfile` (`Landscape16x9`, `Portrait9x16`, `Square1x1`, `Portrait4x5`), `SafeZone` (title-safe, action-safe, platform UI dead zones), `ModularGrid`, `reframe_normalized_point`, `FrameTrace` & `LabelTrace` telemetry structs.
- Create: `studio/fframes-studio-kit/src/typography.rs` — `contrast_ratio`, `simulate_cvd` (Brettel/Viénot matrix for Deuteranopia/Protanopia/Tritanopia), `is_palette_colorblind_safe`, `rag_wrap_lines` (balanced ragged-right breaking), `i18n_expanded_width` (+30% localization buffer), `render_gradient_scrim`, `kinetic_baseline_reveal`.
- Create: `studio/fframes-studio-kit/src/audio.rs` — `LoudnessStandard` (`Netflix`, `AtscA85`, `EbuR128`, `SocialYoutube`, `BroadcastCustom`), `StemKind` (`Dialogue`, `Music`, `Sfx`, `Ambience`), `apply_vocal_chain`, `apply_music_bed_carve`, `master_mix_options_for`, `SfxVariant::seeded` (deterministic pitch/rate & gain jitter), `micro_crossfade_s`.
- Create: `studio/fframes-studio-kit/src/cartography.rs` — `douglas_peucker_simplify` (GeoJSON polygon/polyline LOD) and progressive-disclosure bar/line scale-honesty layout helpers (`DataAxis::zero_based`).
- Modify: `Cargo.toml` — Register `"studio/fframes-studio-kit"` in `[workspace].members` and `[workspace.dependencies]`.
- Modify: `brands/geoverum/kit/Cargo.toml` & `brands/geoverum/kit/src/{resolve,camera,drone3d}.rs` — Depend on `fframes-studio-kit` and re-export promoted types/functions cleanly.
- Modify: `justfile` — Add `cargo test -p fframes-studio-kit` to `test` and `studio-test`.

---

### Task 1: Scaffold `studio/fframes-studio-kit` and Promote `delivery` (`resolve.rs`) + Broadcast Encoders

**Files:**
- Create: `studio/fframes-studio-kit/Cargo.toml`
- Create: `studio/fframes-studio-kit/src/lib.rs`
- Create: `studio/fframes-studio-kit/src/delivery.rs`
- Modify: `Cargo.toml:3-18,60-70`
- Modify: `brands/geoverum/kit/Cargo.toml`
- Modify: `brands/geoverum/kit/src/resolve.rs:1-106`
- Modify: `justfile:22-45,62-70`

**Interfaces:**
- Consumes: `fframes::{AVPixelFormat, EncoderOptions, YuvMatrix, ffmpeg_sys_fframes::AVCodecID}`.
- Produces:
  - `SplitMix64::new(seed: u64) -> Self`, `.next_u64() -> u64`, `.next_f32() -> f32` (in `[0.0, 1.0)`), `.range_f32(min: f32, max: f32) -> f32`
  - `RenderPass::{Full, CleanPlate, OverlayAlpha}` (with `parse`, `from_env`, `includes_background`, `includes_overlays`, `default_extension`)
  - `DeliveryCodec::{ProRes422Hq, ProRes4444Alpha, H264High, H265Main10, Av1}`
  - `encoder_options_for_codec(codec: DeliveryCodec, fps: usize) -> EncoderOptions<'static>` (video stream options)
  - `audio_encoder_options_48khz(pcm_24bit: bool) -> EncoderOptions<'static>` (audio stream options: `sample_rate = 48_000`, `pcm_s24le` for `.mov` masters or `aac` 256 kbps for `.mp4`)
  - `prores_422_hq_encoder_options()`, `prores_4444_alpha_encoder_options()`, `encoder_options_for_pass(pass: RenderPass)`
  - `format_smpte_timecode(frame: usize, fps: usize) -> String`
  - `render_burn_in_overlay(frame: usize, fps: usize, shot_id: &str, width: u32, height: u32) -> String`

- [ ] **Step 1: Scaffold crate and write failing unit tests in `studio/fframes-studio-kit/src/delivery.rs`**

Add `studio/fframes-studio-kit` to root `Cargo.toml` and create `studio/fframes-studio-kit/Cargo.toml` with deps `fframes`, `serde`, `serde_json` and feature `three_d = ["fframes/3d", "fframes/wgpu"]`. Add tests in `delivery.rs`:

```rust
#[test]
fn delivery_presets_enforce_bt709_closed_gop_and_48khz() {
    let h264 = encoder_options_for_codec(DeliveryCodec::H264High, 30);
    assert_eq!(h264.color_matrix, YuvMatrix::Bt709);
    assert_eq!(h264.gop_size, 60);

    let hevc = encoder_options_for_codec(DeliveryCodec::H265Main10, 24);
    assert_eq!(hevc.pixel_format, AVPixelFormat::AV_PIX_FMT_YUV420P10LE);
    assert_eq!(hevc.gop_size, 48);

    let av1 = encoder_options_for_codec(DeliveryCodec::Av1, 30);
    assert_eq!(av1.preferred_encoder, Some("libsvtav1"));
    assert_eq!(av1.color_matrix, YuvMatrix::Bt709);

    let pcm = audio_encoder_options_48khz(true);
    assert_eq!(pcm.sample_rate, 48_000);
    assert_eq!(pcm.preferred_encoder, Some("pcm_s24le"));
    let aac = audio_encoder_options_48khz(false);
    assert_eq!(aac.sample_rate, 48_000);
    assert_eq!(aac.bitrate, Some(256_000));

    assert_eq!(format_smpte_timecode(90, 30), "00:00:03:00");
    assert_eq!(format_smpte_timecode(0, 0), "00:00:00:00");
    let svg = render_burn_in_overlay(45, 30, "S02_B04", 1920, 1080);
    assert!(svg.contains("00:00:01:15") && svg.contains("S02_B04"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-studio-kit --lib`
Expected: FAIL (functions/types not yet implemented).

- [ ] **Step 3: Implement `SplitMix64` in `src/lib.rs`, `delivery.rs`, and re-export from `brands/geoverum/kit/src/resolve.rs`**

Move `RenderPass`, `prores_422_hq_encoder_options`, `prores_4444_alpha_encoder_options`, and `encoder_options_for_pass` into `studio/fframes-studio-kit/src/delivery.rs`. Add `encoder_options_for_codec` with `color_matrix: YuvMatrix::Bt709` and `gop_size: (fps.max(1) * 2) as i32` (`H264High`: `libx264` + `crf=18`, `H265Main10`: `libx265` + `yuv420p10le` + `tag: Some(fframes::MKTAG!('h', 'v', 'c', '1'))`, `Av1`: `libsvtav1` + `crf=24`), plus `audio_encoder_options_48khz` setting `sample_rate: 48_000`. Replace `brands/geoverum/kit/src/resolve.rs` body with `pub use fframes_studio_kit::delivery::{...};` keeping its real-encode integration test. Wire `fframes-studio-kit` into `justfile`.

- [ ] **Step 4: Run tests to verify both crates pass**

Run: `cargo test -p fframes-studio-kit --lib && cargo test -p fframes-geoverum-kit --lib resolve`
Expected: PASS (0 failures).

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml justfile studio/fframes-studio-kit brands/geoverum/kit
git commit -m "feat(studio): scaffold fframes-studio-kit and promote delivery presets"
```

---

### Task 2: Promote `camera` & `drone3d` with Optics, Handheld Drift, Quaternions & 3-Point Lighting

**Files:**
- Create: `studio/fframes-studio-kit/src/camera.rs`
- Create: `studio/fframes-studio-kit/src/drone3d.rs`
- Modify: `studio/fframes-studio-kit/src/lib.rs`
- Modify: `brands/geoverum/kit/src/camera.rs`
- Modify: `brands/geoverum/kit/src/drone3d.rs`

**Interfaces:**
- Consumes: `SplitMix64` from Task 1; `fframes::three_d` (under `#[cfg(feature = "three_d")]`).
- Produces:
  - All promoted `camera` items (`clamp01`, `lerp`, easings, `eval_keyframes`, `eval_spline`, `eval_log_zoom_spline`, `CameraState`) plus:
    - `ShotSize::{Ews, Ws, Ms, Cu, Ecu, Insert}` with `.default_subject_height_ratio() -> f32`
    - `CameraAngle::{EyeLevel, Low, High, TopDown, Dutch(f32)}` with `.pitch_roll_deg() -> (f32, f32)`
    - `focal_length_to_vfov_deg(focal_mm: f32, sensor_height_mm: f32) -> f32`
    - `dolly_zoom_fov_deg(base_fov_deg: f32, base_dist: f32, current_dist: f32) -> f32`
    - `perlin_handheld_drift(time_s: f32, freq_hz: f32, amp_px: f32, amp_roll_deg: f32, seed: u64) -> (f32, f32, f32)`
    - `render_composition_guides(width: u32, height: u32, golden_ratio: bool) -> String`
  - All promoted `drone3d` items (`PacingUrgency`, `Drone3dWaypoint`, `Drone3dPose`, `spring_damp_step`, `BakedCameraPath`, `LivingCameraDrift`, `Drone3dRig`) plus:
    - `Quat { w: f32, x: f32, y: f32, z: f32 }` with `from_euler_yxz(yaw, pitch, roll)`, `slerp(self, other: Self, t: f32) -> Self`, `to_euler_yxz(self) -> (f32, f32, f32)`
    - `LightingRatio::{Flat1To1, HighKey2To1, Drama4To1, LowKey8To1, Noir16To1}` with `.fill_intensity(key_intensity: f32) -> f32` and `#[cfg(feature = "three_d")] ThreePointRig::add_to_scene(...)`

- [ ] **Step 1: Write failing unit tests in `studio/fframes-studio-kit/src/camera.rs` and `drone3d.rs`**

```rust
#[test]
fn optics_dolly_zoom_handheld_and_degenerate_clamping() {
    let fov50 = focal_length_to_vfov_deg(50.0, 24.0);
    assert!((fov50 - 26.99).abs() < 0.2);
    // Dolly out 2x must narrow FOV so subject frustum height stays constant
    let dz = dolly_zoom_fov_deg(40.0, 10.0, 20.0);
    assert!(dz > 18.0 && dz < 22.0);
    assert!(dolly_zoom_fov_deg(40.0, 0.0, -5.0).is_finite());

    let (dx1, dy1, r1) = perlin_handheld_drift(1.25, 0.35, 4.0, 0.4, 42);
    let (dx2, dy2, r2) = perlin_handheld_drift(1.25, 0.35, 4.0, 0.4, 42);
    assert_eq!((dx1, dy1, r1), (dx2, dy2, r2));
    assert!(dx1.abs() <= 4.01 && dy1.abs() <= 4.01 && r1.abs() <= 0.41);
}

#[test]
fn quat_slerp_and_lighting_ratios_match_stops() {
    let a = Quat::from_euler_yxz(0.0, 0.0, 0.0);
    let b = Quat::from_euler_yxz(std::f32::consts::FRAC_PI_2, 0.0, 0.0);
    let mid = a.slerp(b, 0.5);
    let (yaw, _, _) = mid.to_euler_yxz();
    assert!((yaw - std::f32::consts::FRAC_PI_4).abs() < 1e-4);
    assert!((LightingRatio::Drama4To1.fill_intensity(1.0) - 0.25).abs() < 1e-6);
    assert!((LightingRatio::LowKey8To1.fill_intensity(2.0) - 0.25).abs() < 1e-6);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-studio-kit --lib`
Expected: FAIL (modules not created).

- [ ] **Step 3: Implement `camera.rs` and `drone3d.rs` and wire re-exports in `brands/geoverum/kit`**

Promote generic camera spline/log-zoom math and `Drone3dRig` into `fframes-studio-kit`. Keep Geoverum's `ease_continuity_wipe` LUT inside `brands/geoverum/kit/src/camera.rs` alongside `pub use fframes_studio_kit::camera::*;`. Use 1D value/gradient smoothstep noise for deterministic `perlin_handheld_drift` with octave blending and zero heap allocation. Clamp `dolly_zoom_fov_deg` distances to `>= 1e-3` and FOV to `1.0..=175.0`.

- [ ] **Step 4: Run tests across both kits (including `three_d` feature)**

Run: `cargo test -p fframes-studio-kit --lib && cargo test -p fframes-studio-kit --features three_d --lib && cargo test -p fframes-geoverum-kit --lib`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/fframes-studio-kit brands/geoverum/kit
git commit -m "feat(studio): promote camera/drone3d and add optics, handheld drift, slerp, and 3-point lighting"
```

---

### Task 3: Motion Physics, Bezier Morphing, Transitions & Parametric Safe-Zone Layout

**Files:**
- Create: `studio/fframes-studio-kit/src/motion.rs`
- Create: `studio/fframes-studio-kit/src/transitions.rs`
- Create: `studio/fframes-studio-kit/src/layout.rs`
- Modify: `studio/fframes-studio-kit/src/lib.rs`

**Interfaces:**
- Consumes: `fframes::Easing`; `clamp01`/`lerp` from `camera`.
- Produces:
  - `SPRING_CRITICAL: Easing` ($\zeta \approx 1.0$, `stiffness: 180.0, damping: 26.83, mass: 1.0`), `SPRING_EDITORIAL: Easing` ($\zeta \approx 0.85$), `SPRING_HERO: Easing` ($\zeta \approx 0.70$)
  - `stagger_progress(t_s: f32, index: usize, delay_s: f32, duration_s: f32) -> f32`
  - `posterize_frame(frame: usize, source_fps: usize, target_fps: usize) -> usize`
  - `BezierCubic2D { p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32) }` with `sample(t: f32)`, `tangent_angle_deg(t: f32)`, `morph_cubic_chains(a: &[BezierCubic2D], b: &[BezierCubic2D], t: f32) -> String`
  - `stroke_draw_on_attrs(path_len: f32, progress: f32) -> (f32, f32)` (`(dasharray, dashoffset)`)
  - `cross_dissolve_opacities(t: f32) -> (f32, f32)`, `dip_to_black_opacity(t: f32) -> (f32, f32, f32)`, `parallax_slide_offsets(t: f32, width: f32, fg_mult: f32, bg_mult: f32) -> (f32, f32)`, `push_through_scale_opacity(t: f32, max_scale: f32) -> (f32, f32)`, `mask_reveal_clip(id: &str, x: f32, y: f32, w: f32, h: f32, t: f32) -> String`
  - `AspectProfile::{Landscape16x9, Portrait9x16, Square1x1, Portrait4x5}`
  - `SafeZone { left: f32, top: f32, right: f32, bottom: f32, lower_right_rail_x: Option<f32>, lower_right_rail_y: Option<f32> }` with `SafeZone::for_aspect(profile: AspectProfile, width: u32, height: u32) -> Self` and `.contains_rect(x: f32, y: f32, w: f32, h: f32) -> bool`
  - `ModularGrid::new(safe: SafeZone, cols: usize, rows: usize, gutter: f32)` with `.cell(col: usize, row: usize) -> (f32, f32, f32, f32)`
  - `LabelTrace` & `FrameTrace` (matching `verify_craft.py` JSONL schema)

- [ ] **Step 1: Write failing unit tests in `motion.rs`, `transitions.rs`, and `layout.rs`**

```rust
#[test]
fn motion_stagger_posterize_bezier_and_zero_duration_safety() {
    assert_eq!(stagger_progress(0.5, 2, 0.1, 0.0), 1.0);
    assert_eq!(stagger_progress(0.15, 2, 0.1, 0.2), 0.0);
    assert!((stagger_progress(0.3, 2, 0.1, 0.2) - 0.5).abs() < 1e-6);
    assert_eq!(posterize_frame(7, 30, 12), 5);
    assert_eq!(posterize_frame(7, 30, 0), 7);

    let seg = BezierCubic2D { p0: (0.0, 0.0), p1: (10.0, 0.0), p2: (20.0, 0.0), p3: (30.0, 0.0) };
    assert!((seg.sample(0.5).0 - 15.0).abs() < 1e-5);
    assert!((seg.tangent_angle_deg(0.5) - 0.0).abs() < 1e-4);
    assert_eq!(stroke_draw_on_attrs(100.0, 0.25), (100.0, 75.0));
}

#[test]
fn safe_zones_cover_broadcast_16x9_and_social_9x16_dead_zones() {
    let sz16 = SafeZone::for_aspect(AspectProfile::Landscape16x9, 1920, 1080);
    assert!((sz16.left - 192.0).abs() < 1.0 && (sz16.top - 108.0).abs() < 1.0); // 10% title-safe
    let sz9 = SafeZone::for_aspect(AspectProfile::Portrait9x16, 1080, 1920);
    assert!(!sz9.contains_rect(900.0, 1000.0, 100.0, 60.0)); // Reels/TikTok right-rail dead zone
    let tiny = SafeZone::for_aspect(AspectProfile::Portrait9x16, 360, 640);
    assert!(tiny.left < tiny.right && tiny.top < tiny.bottom);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-studio-kit --lib`
Expected: FAIL.

- [ ] **Step 3: Implement `motion.rs`, `transitions.rs`, and `layout.rs`**

Implement calibrated easing/spring constants, clamped stagger/posterize/Bezier helpers, brand-neutral SVG transition helpers, parametric `SafeZone` (`Landscape16x9`: 10% title-safe / 5% action-safe; `Portrait9x16`: scaled social organic bounds matching `brands/geoverum/tokens/foundation.tokens.json`; `Square1x1` & `Portrait4x5`: 8% margins), `ModularGrid`, and `FrameTrace`/`LabelTrace` with `serde::Serialize` + `to_json_line()`.

- [ ] **Step 4: Run tests to verify pass**

Run: `cargo test -p fframes-studio-kit --lib`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/fframes-studio-kit
git commit -m "feat(studio): add motion physics, transitions, and multi-aspect safe-zone layout"
```

---

### Task 4: Kinetic Typography, Colorblind Safety, Studio Audio DSP Chains & Cartographic LOD

**Files:**
- Create: `studio/fframes-studio-kit/src/typography.rs`
- Create: `studio/fframes-studio-kit/src/audio.rs`
- Create: `studio/fframes-studio-kit/src/cartography.rs`
- Modify: `studio/fframes-studio-kit/src/lib.rs`

**Interfaces:**
- Consumes: `fframes::{AudioMixOptions, AudioTrack, Compressor, Ducking, FadeCurve, Limiter}`; `SplitMix64` from Task 1.
- Produces:
  - `contrast_ratio(rgb_a: (u8, u8, u8), rgb_b: (u8, u8, u8)) -> f32` (WCAG 2.1 relative luminance)
  - `CvdKind::{Deuteranopia, Protanopia, Tritanopia}`, `simulate_cvd(rgb: (u8, u8, u8), kind: CvdKind) -> (u8, u8, u8)`, `is_palette_colorblind_safe(palette: &[(u8, u8, u8)], min_delta_e: f32) -> bool`
  - `rag_wrap_lines(text: &str, max_chars: usize, max_lines: usize) -> Vec<String>` (balanced dynamic-programming rag control)
  - `i18n_expanded_width(base_width_px: f32) -> f32` (`base_width_px * 1.30`)
  - `render_gradient_scrim(id: &str, x: f32, y: f32, w: f32, h: f32, max_opacity: f32, top_to_bottom: bool) -> String`
  - `LoudnessStandard::{Netflix, AtscA85, EbuR128, SocialYoutube, Custom { target_lufs: f32, true_peak_db: f32 }}`
  - `apply_vocal_chain<'a>(track: AudioTrack<'a>, standard: LoudnessStandard) -> AudioTrack<'a>` (80 Hz HPF -> 250 Hz mud dip -> 3 kHz presence shelf/peak -> 3:1 soft-knee compressor -> `normalize_lufs`)
  - `apply_music_bed_carve<'a>(track: AudioTrack<'a>, duck_depth_db: f32) -> AudioTrack<'a>` (carves 1–4 kHz vocal pocket + `duck_under_voice` with `Ducking`)
  - `master_mix_options_for(standard: LoudnessStandard) -> AudioMixOptions`
  - `SfxVariant { gain_db: f32, rate: f32 }` with `SfxVariant::seeded(seed: u64, gain_jitter_db: f32, pitch_jitter_pct: f32) -> Self`
  - `douglas_peucker_simplify(points: &[(f64, f64)], epsilon: f64) -> Vec<(f64, f64)>`
  - `DataAxis::zero_based(max_value: f64, tick_count: usize) -> Self`

- [ ] **Step 1: Write failing unit tests in `typography.rs`, `audio.rs`, and `cartography.rs`**

```rust
#[test]
fn wcag_contrast_cvd_and_rag_wrap_edge_cases() {
    assert!((contrast_ratio((255, 255, 255), (0, 0, 0)) - 21.0).abs() < 0.01);
    assert!((contrast_ratio((120, 120, 120), (120, 120, 120)) - 1.0).abs() < 1e-4);
    assert!(!is_palette_colorblind_safe(&[(220, 40, 40), (40, 180, 40)], 15.0)); // red vs green fails deuteranopia
    assert!(is_palette_colorblind_safe(&[(0, 114, 178), (230, 159, 0)], 15.0)); // Okabe-Ito blue/orange passes

    assert_eq!(rag_wrap_lines("", 20, 2), Vec::<String>::new());
    let wrapped = rag_wrap_lines("This sentence balances cleanly across two lines", 28, 2);
    assert_eq!(wrapped.len(), 2);
    assert!((wrapped[0].len() as isize - wrapped[1].len() as isize).abs() <= 8);
    assert!((i18n_expanded_width(200.0) - 260.0).abs() < 1e-4);
}

#[test]
fn audio_profiles_sfx_jitter_and_douglas_peucker() {
    assert_eq!(LoudnessStandard::Netflix.target_lufs(), -27.0);
    assert_eq!(LoudnessStandard::EbuR128.true_peak_db(), -1.0);
    let mix = master_mix_options_for(LoudnessStandard::AtscA85);
    assert_eq!(mix.limiter.unwrap().ceiling_db, -2.0);

    let v = SfxVariant::seeded(99, 2.0, 0.05);
    assert!(v.gain_db.abs() <= 2.0 && v.rate >= 0.95 && v.rate <= 1.05);

    let pts = vec![(0.0, 0.0), (1.0, 0.05), (2.0, 0.0), (3.0, 2.0), (4.0, 0.0)];
    let simp = douglas_peucker_simplify(&pts, 0.2);
    assert_eq!(simp, vec![(0.0, 0.0), (2.0, 0.0), (3.0, 2.0), (4.0, 0.0)]);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-studio-kit --lib`
Expected: FAIL.

- [ ] **Step 3: Implement `typography.rs`, `audio.rs`, and `cartography.rs`**

Wire `apply_vocal_chain` and `apply_music_bed_carve` directly onto `fframes::AudioTrack`'s existing `.highpass()`, `.peak()`, `.compress()`, `.normalize_lufs()`, and `.duck()` methods. Clamp `SfxVariant::seeded` rate to `0.05..=20.0`. Implement Viénot 1999 sRGB-linearized CVD simulation matrices and Euclidean Lab/RGB perceptual delta check in `typography.rs`.

- [ ] **Step 4: Run full workspace checks and tests**

Run: `just check && just test`
Expected: PASS across all crates with zero Clippy/compiler warnings.

- [ ] **Step 5: Commit**

```bash
git add studio/fframes-studio-kit
git commit -m "feat(studio): add typography/cvd, studio audio DSP chains, and cartography LOD"
```
