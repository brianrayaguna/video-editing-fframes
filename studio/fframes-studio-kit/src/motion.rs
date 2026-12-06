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
        let morphed = morph_cubic_chains(&[seg], &[seg], 0.5);
        assert!(morphed.starts_with("M 0.00 0.00 C "));
    }
}
