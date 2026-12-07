//! Calibrated spring physics presets, stagger choreography, posterized timing,
//! cubic Bezier path animation/morphing, and stroke draw-on helpers.

use fframes::animation::Easing;
use std::fmt::Write as _;

/// Critically damped spring ($\zeta \approx 1.0$, zero bounce) for typography, opacity, and cameras.
pub const SPRING_CRITICAL: Easing = Easing::Spring {
    mass: 1.0,
    stiffness: 180.0,
    damping: 26.8328,
};

/// Studio editorial spring ($\zeta \approx 0.85$, subtle 1-2% organic settle) for objects & cards.
pub const SPRING_EDITORIAL: Easing = Easing::Spring {
    mass: 1.0,
    stiffness: 200.0,
    damping: 24.0416,
};

/// Lively hero hit spring ($\zeta \approx 0.70$) for deliberate graphic accents.
pub const SPRING_HERO: Easing = Easing::Spring {
    mass: 1.0,
    stiffness: 220.0,
    damping: 20.7654,
};

/// Calibrated entrance ease (`cubic-bezier(0.16, 1, 0.3, 1)` — fast attack, long settle).
pub const EASE_ENTRANCE: Easing = Easing::CubicBezier(0.16, 1.0, 0.3, 1.0);
/// Calibrated exit ease (`cubic-bezier(0.3, 0, 0.8, 0.15)` — crisp exit).
pub const EASE_EXIT: Easing = Easing::CubicBezier(0.3, 0.0, 0.8, 0.15);
/// Calibrated repositioning ease (`cubic-bezier(0.65, 0, 0.35, 1)`).
pub const EASE_REPOSITION: Easing = Easing::CubicBezier(0.65, 0.0, 0.35, 1.0);

/// Computes clamped `[0.0, 1.0]` stagger progress for element `index` in a cascade.
/// Handles zero/negative durations safely without NaN or division by zero.
#[inline]
pub fn stagger_progress(t_s: f32, index: usize, delay_s: f32, duration_s: f32) -> f32 {
    let start = (index as f32) * delay_s.max(0.0);
    if duration_s <= 0.0 {
        return if t_s >= start { 1.0 } else { 0.0 };
    }
    ((t_s - start) / duration_s).clamp(0.0, 1.0)
}

/// Posterizes a source frame index to a lower stylistic cadence (e.g. 12 fps on a 30 fps timeline).
#[inline]
pub fn posterize_frame(frame: usize, source_fps: usize, target_fps: usize) -> usize {
    if source_fps == 0 || target_fps == 0 || target_fps >= source_fps {
        return frame;
    }
    let step = (source_fps as f64) / (target_fps as f64);
    let bucket = ((frame as f64) / step).floor();
    (bucket * step).floor() as usize
}

/// 2D cubic Bezier segment supporting sampling, orient-to-path tangent angles, and SVG path morphing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BezierCubic2D {
    pub p0: (f32, f32),
    pub p1: (f32, f32),
    pub p2: (f32, f32),
    pub p3: (f32, f32),
}

impl BezierCubic2D {
    #[inline]
    pub fn sample(self, t: f32) -> (f32, f32) {
        let u = t.clamp(0.0, 1.0);
        let inv = 1.0 - u;
        let b0 = inv * inv * inv;
        let b1 = 3.0 * inv * inv * u;
        let b2 = 3.0 * inv * u * u;
        let b3 = u * u * u;
        (
            b0 * self.p0.0 + b1 * self.p1.0 + b2 * self.p2.0 + b3 * self.p3.0,
            b0 * self.p0.1 + b1 * self.p1.1 + b2 * self.p2.1 + b3 * self.p3.1,
        )
    }

    /// Tangent orientation angle in degrees for orient-to-path animation.
    #[inline]
    pub fn tangent_angle_deg(self, t: f32) -> f32 {
        let u = t.clamp(0.0, 1.0);
        let inv = 1.0 - u;
        let dx = 3.0 * inv * inv * (self.p1.0 - self.p0.0)
            + 6.0 * inv * u * (self.p2.0 - self.p1.0)
            + 3.0 * u * u * (self.p3.0 - self.p2.0);
        let dy = 3.0 * inv * inv * (self.p1.1 - self.p0.1)
            + 6.0 * inv * u * (self.p2.1 - self.p1.1)
            + 3.0 * u * u * (self.p3.1 - self.p2.1);
        dy.atan2(dx).to_degrees()
    }

    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let u = t.clamp(0.0, 1.0);
        let lp = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
        Self {
            p0: lp(self.p0, other.p0),
            p1: lp(self.p1, other.p1),
            p2: lp(self.p2, other.p2),
            p3: lp(self.p3, other.p3),
        }
    }
}

/// Morphs two topology-matched cubic Bezier chains into an SVG `d` path string at progress `t`.
pub fn morph_cubic_chains(a: &[BezierCubic2D], b: &[BezierCubic2D], t: f32) -> String {
    let n = a.len().min(b.len());
    if n == 0 {
        return String::new();
    }
    let u = t.clamp(0.0, 1.0);
    let first = a[0].lerp(b[0], u);
    let mut out = format!(
        "M {:.2} {:.2} C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
        first.p0.0, first.p0.1, first.p1.0, first.p1.1, first.p2.0, first.p2.1, first.p3.0,
        first.p3.1
    );
    for i in 1..n {
        let seg = a[i].lerp(b[i], u);
        let _ = write!(
            out,
            " C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
            seg.p1.0, seg.p1.1, seg.p2.0, seg.p2.1, seg.p3.0, seg.p3.1
        );
    }
    out
}

/// Returns `(stroke_dasharray, stroke_dashoffset)` for deterministic SVG stroke draw-on reveals.
#[inline]
pub fn stroke_draw_on_attrs(path_len: f32, progress: f32) -> (f32, f32) {
    let len = path_len.max(0.0);
    let p = progress.clamp(0.0, 1.0);
    (len, len * (1.0 - p))
}

/// Returns how many UTF-8 characters are visible at `t_s` for a deterministic typewriter reveal.
#[inline]
pub fn typewriter_visible_chars(
    t_s: f32,
    start_s: f32,
    char_interval_s: f32,
    total_chars: usize,
) -> usize {
    if t_s < start_s || total_chars == 0 {
        return 0;
    }
    if char_interval_s <= 0.0 {
        return total_chars;
    }
    let count = (((t_s - start_s) / char_interval_s).floor() as usize).saturating_add(1);
    count.min(total_chars)
}

/// Returns `(scale, opacity, impact_shake_px)` for a physical rubber-stamp slam reveal.
#[inline]
pub fn stamp_slam_state(t_s: f32, start_s: f32, slam_dur_s: f32, start_scale: f32) -> (f32, f32, f32) {
    if t_s < start_s {
        return (start_scale.max(1.0), 0.0, 0.0);
    }
    let dur = slam_dur_s.max(1e-3);
    let elapsed = t_s - start_s;
    let s0 = start_scale.max(1.0);
    if elapsed < dur {
        let u = (elapsed / dur).clamp(0.0, 1.0);
        // Accelerating impact curve (ease-in cubic)
        let ease = u * u * u;
        let scale = s0 + (1.0 - s0) * ease;
        let opacity = (u * 2.5).clamp(0.0, 1.0);
        (scale, opacity, 0.0)
    } else {
        let post = elapsed - dur;
        let shake = if post < 0.22 {
            (post * 58.0).sin() * (-post * 16.0).exp() * 8.0
        } else {
            0.0
        };
        (1.0, 1.0, shake)
    }
}

/// Returns `[0.0, 1.0]` red-alert pulse intensity across `cycles` sinusoidal blinks.
#[inline]
pub fn warning_pulse_mix(t_s: f32, start_s: f32, cycles: usize, cycle_dur_s: f32) -> f32 {
    if t_s < start_s || cycles == 0 || cycle_dur_s <= 0.0 {
        return 0.0;
    }
    let elapsed = t_s - start_s;
    let total = (cycles as f32) * cycle_dur_s;
    if elapsed >= total {
        return 0.0;
    }
    let phase = (elapsed % cycle_dur_s) / cycle_dur_s;
    (phase * std::f32::consts::PI).sin().clamp(0.0, 1.0)
}

/// Samples a 2D quadratic Bezier curve returning `((x, y), tangent_angle_deg)` for flight/export routes.
#[inline]
pub fn quadratic_bezier_point_and_angle(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    t: f32,
) -> ((f32, f32), f32) {
    let u = t.clamp(0.0, 1.0);
    let inv = 1.0 - u;
    let x = inv * inv * p0.0 + 2.0 * inv * u * p1.0 + u * u * p2.0;
    let y = inv * inv * p0.1 + 2.0 * inv * u * p1.1 + u * u * p2.1;
    let dx = 2.0 * inv * (p1.0 - p0.0) + 2.0 * u * (p2.0 - p1.0);
    let dy = 2.0 * inv * (p1.1 - p0.1) + 2.0 * u * (p2.1 - p1.1);
    ((x, y), dy.atan2(dx).to_degrees())
}

/// Evaluates an ease-out rolling year odometer (`from_year -> to_year`) for historical anchor reveals.
#[inline]
pub fn odometer_year_value(
    t_s: f32,
    start_s: f32,
    dur_s: f32,
    from_year: i32,
    to_year: i32,
) -> i32 {
    if t_s <= start_s {
        return from_year;
    }
    let dur = dur_s.max(1e-4);
    let u = ((t_s - start_s) / dur).clamp(0.0, 1.0);
    let inv = 1.0 - u;
    let eased = 1.0 - inv * inv * inv;
    let val = (from_year as f32) + ((to_year - from_year) as f32) * eased;
    val.round() as i32
}

/// Evaluates an expanding concentric radar-ping ring `(radius, stroke_width, opacity)` from `start_s`.
#[inline]
pub fn radar_pulse_ring(
    t_s: f32,
    start_s: f32,
    dur_s: f32,
    max_radius: f32,
    start_stroke: f32,
) -> (f32, f32, f32) {
    if t_s < start_s || dur_s <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let u = ((t_s - start_s) / dur_s).clamp(0.0, 1.0);
    if u >= 1.0 {
        return (max_radius.max(0.0), 0.0, 0.0);
    }
    let inv = 1.0 - u;
    let eased = 1.0 - inv * inv * inv;
    let radius = max_radius.max(0.0) * eased;
    let stroke = start_stroke.max(1.0) * (1.0 - u * 0.85);
    let opacity = (1.0 - u).powf(1.25).clamp(0.0, 1.0);
    (radius, stroke, opacity)
}

/// Evaluates `(white_flash_mix, region_tint_opacity)` for a cartographic territory highlight:
/// peaks bright white during `flash_dur_s` (e.g. 5 frames = `0.167s`), then settles smoothly
/// into a translucent region tint over `settle_dur_s` (e.g. 10 frames = `0.333s`).
#[inline]
pub fn country_flash_tint_state(
    t_s: f32,
    start_s: f32,
    flash_dur_s: f32,
    settle_dur_s: f32,
    target_tint_opacity: f32,
) -> (f32, f32) {
    if t_s < start_s {
        return (0.0, 0.0);
    }
    let elapsed = t_s - start_s;
    let fd = flash_dur_s.max(1e-3);
    let sd = settle_dur_s.max(1e-3);
    let target = target_tint_opacity.clamp(0.0, 1.0);
    if elapsed < fd {
        let u = (elapsed / fd).clamp(0.0, 1.0);
        let flash = 1.0 - (1.0 - u) * (1.0 - u);
        (flash, target * u * 0.35)
    } else if elapsed < fd + sd {
        let u = ((elapsed - fd) / sd).clamp(0.0, 1.0);
        let ease = u * u * (3.0 - 2.0 * u);
        let flash = (1.0 - ease).clamp(0.0, 1.0);
        let tint = target * (0.35 + 0.65 * ease);
        (flash, tint)
    } else {
        (0.0, target)
    }
}

/// Evaluates `(letter_spacing_px, scale, opacity)` for a wide-to-tight tracking collapse title
/// entrance and optional reverse tracking-expand exit.
#[inline]
pub fn tracking_collapse_state(
    t_s: f32,
    in_start_s: f32,
    in_dur_s: f32,
    out_start_s: Option<f32>,
    out_dur_s: f32,
    max_tracking_px: f32,
) -> (f32, f32, f32) {
    if t_s < in_start_s {
        return (max_tracking_px, 0.86, 0.0);
    }
    let id = in_dur_s.max(1e-3);
    let u_in = ((t_s - in_start_s) / id).clamp(0.0, 1.0);
    let inv = 1.0 - u_in;
    let e_in = 1.0 - inv * inv * inv;
    let mut spacing = max_tracking_px * (1.0 - e_in);
    let mut scale = 0.86 + 0.14 * e_in;
    let mut opacity = (u_in * 1.35).clamp(0.0, 1.0);

    if let Some(os) = out_start_s
        && t_s >= os
    {
        let od = out_dur_s.max(1e-3);
        let u_out = ((t_s - os) / od).clamp(0.0, 1.0);
        let e_out = u_out * u_out;
        spacing = max_tracking_px * 0.72 * e_out;
        scale = 1.0 + 0.06 * e_out;
        opacity *= (1.0 - u_out).clamp(0.0, 1.0);
    }
    (spacing, scale, opacity)
}

/// Evaluates smooth circular radial iris reveal radius (`0.0 -> max_radius`) for seamless
/// world-to-world transitions (e.g., 3D blueprint grid revealing live satellite cartography).
#[inline]
pub fn radial_iris_radius(t_s: f32, start_s: f32, dur_s: f32, max_radius: f32) -> f32 {
    if t_s <= start_s || dur_s <= 0.0 {
        return 0.0;
    }
    let u = ((t_s - start_s) / dur_s).clamp(0.0, 1.0);
    let ease = u * u * (3.0 - 2.0 * u);
    max_radius.max(0.0) * ease
}

/// Evaluates optical rack-focus blur radius (px) ramping up for a foreground callout and back to 0.
#[inline]
pub fn rack_focus_blur_px(
    t_s: f32,
    in_start_s: f32,
    in_dur_s: f32,
    out_start_s: f32,
    out_dur_s: f32,
    peak_blur_px: f32,
) -> f32 {
    let peak = peak_blur_px.max(0.0);
    if t_s <= in_start_s || peak <= 1e-4 {
        return 0.0;
    }
    let in_u = ((t_s - in_start_s) / in_dur_s.max(1e-3)).clamp(0.0, 1.0);
    let in_e = in_u * in_u * (3.0 - 2.0 * in_u);
    let out_e = if t_s >= out_start_s {
        let out_u = ((t_s - out_start_s) / out_dur_s.max(1e-3)).clamp(0.0, 1.0);
        1.0 - out_u * out_u * (3.0 - 2.0 * out_u)
    } else {
        1.0
    };
    peak * in_e * out_e
}

/// Evaluates horizontal pixel coordinate of a vertical split-screen wipe divider sliding in from
/// the right edge (`width_px`) to `width_px * target_norm_x`, holding, and optionally sliding back out.
#[inline]
pub fn split_wipe_divider_x(
    t_s: f32,
    in_start_s: f32,
    in_dur_s: f32,
    out_start_s: Option<f32>,
    out_dur_s: f32,
    width_px: f32,
    target_norm_x: f32,
) -> f32 {
    let w = width_px.max(1.0);
    let target_x = w * target_norm_x.clamp(0.05, 0.95);
    if t_s <= in_start_s {
        return w;
    }
    let u_in = ((t_s - in_start_s) / in_dur_s.max(1e-3)).clamp(0.0, 1.0);
    let e_in = u_in * u_in * (3.0 - 2.0 * u_in);
    let mut x = w + (target_x - w) * e_in;
    if let Some(os) = out_start_s
        && t_s >= os
    {
        let u_out = ((t_s - os) / out_dur_s.max(1e-3)).clamp(0.0, 1.0);
        let e_out = u_out * u_out * (3.0 - 2.0 * u_out);
        x = target_x + (w - target_x) * e_out;
    }
    x
}

/// Exponential/logarithmic zoom interpolation so multi-order-of-magnitude dives or pull-outs
/// maintain perceptually uniform zoom speed instead of rushing at tight framing.
#[inline]
pub fn log_zoom_scale(start_scale: f32, end_scale: f32, progress: f32) -> f32 {
    let s0 = start_scale.max(1e-4);
    let s1 = end_scale.max(1e-4);
    let u = progress.clamp(0.0, 1.0);
    let ease = u * u * (3.0 - 2.0 * u);
    s0 * (s1 / s0).powf(ease)
}

/// Smooth 3-stop sRGB color morph returning an uppercase `#RRGGBB` hex string (e.g. warning red
/// through violet transition to unified cyan-blue).
pub fn semantic_color_morph_hex(
    from_rgb: [u8; 3],
    mid_rgb: [u8; 3],
    to_rgb: [u8; 3],
    progress: f32,
) -> String {
    let u = progress.clamp(0.0, 1.0);
    let (a, b, f) = if u < 0.5 {
        (from_rgb, mid_rgb, u * 2.0)
    } else {
        (mid_rgb, to_rgb, (u - 0.5) * 2.0)
    };
    let lerp = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * f)
            .round()
            .clamp(0.0, 255.0) as u8
    };
        format!(
        "#{:02X}{:02X}{:02X}",
        lerp(a[0], b[0]),
        lerp(a[1], b[1]),
        lerp(a[2], b[2])
    )
}

/// Evaluates animated `stroke-dashoffset` for flowing streamlines (wind, ocean currents, energy).
/// Positive `direction` flows forward along path order; `-1.0` reverses flow direction.
#[inline]
pub fn flow_streamline_dash(t_s: f32, speed_px_per_s: f32, cycle_len: f32, direction: f32) -> f32 {
    let cycle = cycle_len.max(1.0);
    let dir = if direction < 0.0 { -1.0 } else { 1.0 };
    (t_s * speed_px_per_s * dir).rem_euclid(cycle)
}

/// Evaluates `(sweep_norm_x, cover_opacity)` for a fast dark curved shadow wipe transition.
/// `sweep_norm_x` glides from `1.25` (right offscreen) to `-0.25` (left offscreen), crossing full
/// screen cover right at `u = 0.5` where scene state can swap cleanly without a visible pop.
#[inline]
pub fn curved_shadow_wipe_state(t_s: f32, start_s: f32, dur_s: f32) -> (f32, f32) {
    let d = dur_s.max(1e-3);
    if t_s < start_s || t_s > start_s + d {
        return (1.25, 0.0);
    }
    let u = ((t_s - start_s) / d).clamp(0.0, 1.0);
    let ease = u * u * (3.0 - 2.0 * u);
    let sweep_x = 1.25 - 1.50 * ease;
    let cover = (1.0 - ((u - 0.5).abs() * 2.0)).clamp(0.0, 1.0);
    (sweep_x, cover)
}

/// Evaluates `(scroll_y_px, blur_strength, sprocket_opacity)` for a 35mm archival vertical
/// film-strip rewind transition (`sprockets slide in -> high-speed vertical reel scroll -> settle`).
#[inline]
pub fn film_strip_rewind_state(
    t_s: f32,
    start_s: f32,
    dur_s: f32,
    reel_speed_px_per_s: f32,
) -> (f32, f32, f32) {
    let d = dur_s.max(1e-3);
    if t_s < start_s || t_s > start_s + d {
        return (0.0, 0.0, 0.0);
    }
    let u = ((t_s - start_s) / d).clamp(0.0, 1.0);
    let in_op = (u / 0.14).clamp(0.0, 1.0);
    let out_op = ((1.0 - u) / 0.18).clamp(0.0, 1.0);
    let sprocket_op = in_op.min(out_op);
    let bell = (std::f32::consts::PI * ((u - 0.12) / 0.72).clamp(0.0, 1.0)).sin();
    let scroll_y = (t_s - start_s) * reel_speed_px_per_s * (0.25 + 0.75 * bell);
    (scroll_y, bell.clamp(0.0, 1.0), sprocket_op)
}

/// Evaluates `(fill_ratio, value, hex_color)` for a smooth cubic ease-out rising gauge
/// morphing across three caller-supplied sRGB stops (`low -> mid -> high`).
pub fn meter_rise_state(
    t_s: f32,
    start_s: f32,
    dur_s: f32,
    target_val: f32,
    max_scale: f32,
    stops: [[u8; 3]; 3],
) -> (f32, f32, String) {
    let u = ((t_s - start_s) / dur_s.max(1e-3)).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
    let val = target_val.max(0.0) * ease;
    let fill = (val / max_scale.max(0.1)).clamp(0.08, 1.0);
    let color = semantic_color_morph_hex(stops[0], stops[1], stops[2], ease);
    (fill, val, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_stagger_posterize_bezier_and_zero_duration_safety() {
        assert_eq!(stagger_progress(0.5, 2, 0.1, 0.0), 1.0);
        assert_eq!(stagger_progress(0.15, 2, 0.1, 0.2), 0.0);
        assert!((stagger_progress(0.3, 2, 0.1, 0.2) - 0.5).abs() < 1e-6);
        assert_eq!(posterize_frame(7, 30, 12), 5);
        assert_eq!(posterize_frame(7, 30, 0), 7);

        let seg = BezierCubic2D {
            p0: (0.0, 0.0),
            p1: (10.0, 0.0),
            p2: (20.0, 0.0),
            p3: (30.0, 0.0),
        };
        assert!((seg.sample(0.5).0 - 15.0).abs() < 1e-5);
        assert!((seg.tangent_angle_deg(0.5) - 0.0).abs() < 1e-4);
        assert_eq!(stroke_draw_on_attrs(100.0, 0.25), (100.0, 75.0));
        assert_eq!(typewriter_visible_chars(0.0, 0.5, 0.05, 5), 0);
        assert_eq!(typewriter_visible_chars(0.62, 0.5, 0.05, 5), 3);
        assert_eq!(typewriter_visible_chars(2.0, 0.5, 0.05, 5), 5);
        let (sc_pre, op_pre, _) = stamp_slam_state(0.0, 1.0, 0.16, 2.6);
        let (sc_post, op_post, _) = stamp_slam_state(1.5, 1.0, 0.16, 2.6);
        assert!(sc_pre > 2.5 && op_pre == 0.0 && (sc_post - 1.0).abs() < 1e-5 && op_post == 1.0);
        assert!(warning_pulse_mix(0.15, 0.0, 3, 0.3) > 0.9);
        let ((qx, qy), ang) = quadratic_bezier_point_and_angle((0.0, 0.0), (50.0, -50.0), (100.0, 0.0), 0.5);
        assert!((qx - 50.0).abs() < 1e-4 && (qy + 25.0).abs() < 1e-4 && ang.abs() < 1e-3);
        assert_eq!(odometer_year_value(0.0, 1.0, 0.8, 100, 1493), 100);
        assert_eq!(odometer_year_value(2.0, 1.0, 0.8, 100, 1493), 1493);
        let (rr, rs, ro) = radar_pulse_ring(1.5, 1.0, 1.0, 200.0, 24.0);
        assert!(rr > 100.0 && rs > 4.0 && ro > 0.2 && ro < 0.7);
        let morphed = morph_cubic_chains(&[seg], &[seg], 0.5);
        assert!(morphed.starts_with("M 0.00 0.00 C "));
        assert!((split_wipe_divider_x(0.0, 1.0, 0.5, Some(3.0), 0.5, 1080.0, 0.5) - 1080.0).abs() < 1e-3);
        assert!((split_wipe_divider_x(2.0, 1.0, 0.5, Some(3.0), 0.5, 1080.0, 0.5) - 540.0).abs() < 1e-3);
        assert!((split_wipe_divider_x(4.0, 1.0, 0.5, Some(3.0), 0.5, 1080.0, 0.5) - 1080.0).abs() < 1e-3);
        assert!((log_zoom_scale(16.0, 1.0, 0.5) - 4.0).abs() < 1e-3);
        assert_eq!(semantic_color_morph_hex([255, 0, 0], [128, 0, 128], [0, 170, 255], 0.0), "#FF0000");
        assert_eq!(semantic_color_morph_hex([255, 0, 0], [128, 0, 128], [0, 170, 255], 1.0), "#00AAFF");
        assert!((flow_streamline_dash(1.0, 60.0, 100.0, 1.0) - 60.0).abs() < 1e-3);
        let (wx, wc) = curved_shadow_wipe_state(1.1, 1.0, 0.2);
        assert!((wx - 0.5).abs() < 1e-3 && (wc - 1.0).abs() < 1e-3);
        let (sy, bl, sp) = film_strip_rewind_state(1.5, 1.0, 1.0, 1200.0);
        assert!(sy > 100.0 && bl > 0.8 && sp > 0.9);
        let (mf, mv, mc) = meter_rise_state(
            3.0,
            1.0,
            1.5,
            3.4,
            3.6,
            [[16, 185, 129], [245, 158, 11], [220, 38, 38]],
        );
        assert!(mf > 0.9 && (mv - 3.4).abs() < 1e-3 && mc == "#DC2626");
    }
}
