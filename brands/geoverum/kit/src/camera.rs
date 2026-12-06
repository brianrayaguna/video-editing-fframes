//! Deterministic easing, C1/C2 monotonic cubic Hermite splines, log-zoom, and 2.5D camera math.
//!
//! Generic camera primitives are re-exported from `fframes-studio-kit::camera`; Geoverum's
//! empirically calibrated 9-frame continuity wipe LUT remains scoped to this brand kit.

pub use fframes_studio_kit::camera::{
    CameraState, clamp01, ease_in_expo, ease_in_out_cubic, ease_out_cubic, ease_out_expo,
    eval_keyframes, eval_log_zoom_spline, eval_spline, lerp,
};

/// Calibrated 9-frame asymmetric late-peaking continuity wipe curve (peak velocity at u ≈ 0.72).
/// Directly interpolated from bit-identical 30 FPS divider tracking across multiple Geoverum wipes.
pub fn ease_continuity_wipe(t: f64) -> f64 {
    const LUT: [f64; 11] = [
        0.0, 0.0088, 0.0486, 0.1023, 0.1745, 0.2727, 0.4139, 0.6116, 0.8208, 0.9718, 1.0,
    ];
    let x = clamp01(t) * 10.0;
    let idx = (x.floor() as usize).min(9);
    let frac = x - idx as f64;
    lerp(LUT[idx], LUT[idx + 1], frac)
}
