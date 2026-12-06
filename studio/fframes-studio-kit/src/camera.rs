//! Deterministic easing, C1 Fritsch-Carlson monotonic Hermite splines, log-zoom,
//! optical lens/dolly-zoom math, organic Perlin handheld drift, and composition guides.

use crate::SplitMix64;

#[inline]
pub fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

#[inline]
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[inline]
pub fn ease_out_cubic(t: f64) -> f64 {
    let u = 1.0 - clamp01(t);
    1.0 - u * u * u
}

#[inline]
pub fn ease_in_out_cubic(t: f64) -> f64 {
    let x = clamp01(t);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}

#[inline]
pub fn ease_out_expo(t: f64) -> f64 {
    let x = clamp01(t);
    if x >= 1.0 {
        1.0
    } else {
        1.0 - 2.0_f64.powf(-10.0 * x)
    }
}

#[inline]
pub fn ease_in_expo(t: f64) -> f64 {
    let x = clamp01(t);
    if x <= 0.0 {
        0.0
    } else {
        2.0_f64.powf(10.0 * (x - 1.0))
    }
}

/// Piecewise smoothstep evaluator across `(frame, value)` keyframes.
pub fn eval_keyframes(frame: f64, keys: &[(f64, f64)]) -> f64 {
    if keys.is_empty() {
        return 0.0;
    }
    if frame <= keys[0].0 {
        return keys[0].1;
    }
    for win in keys.windows(2) {
        let (f0, v0) = win[0];
        let (f1, v1) = win[1];
        if frame <= f1 {
            let t = (frame - f0) / (f1 - f0).max(1e-6);
            let s = t * t * (3.0 - 2.0 * t);
            return lerp(v0, v1, s);
        }
    }
    keys[keys.len() - 1].1
}

/// Fritsch-Carlson monotonic cubic Hermite spline across `(frame, value)` keyframes.
/// Guarantees C1 velocity continuity and zero overshoot on plateaus or local extrema.
pub fn eval_spline(frame: f64, keys: &[(f64, f64)]) -> f64 {
    let n = keys.len();
    if n == 0 {
        return 0.0;
    }
    if n == 1 || frame <= keys[0].0 {
        return keys[0].1;
    }
    if frame >= keys[n - 1].0 {
        return keys[n - 1].1;
    }

    let mut i = 0;
    while i + 1 < n && frame > keys[i + 1].0 {
        i += 1;
    }

    let secant = |k: usize| -> f64 {
        let dx = (keys[k + 1].0 - keys[k].0).max(1e-6);
        (keys[k + 1].1 - keys[k].1) / dx
    };

    let tangent = |k: usize| -> f64 {
        if k == 0 {
            secant(0) * 0.5
        } else if k == n - 1 {
            secant(n - 2) * 0.5
        } else {
            let d0 = secant(k - 1);
            let d1 = secant(k);
            if d0 * d1 <= 0.0 {
                0.0
            } else {
                let h0 = (keys[k].0 - keys[k - 1].0).max(1e-6);
                let h1 = (keys[k + 1].0 - keys[k].0).max(1e-6);
                let w1 = 2.0 * h1 + h0;
                let w2 = h1 + 2.0 * h0;
                (w1 + w2) / (w1 / d0 + w2 / d1)
            }
        }
    };

    let x0 = keys[i].0;
    let x1 = keys[i + 1].0;
    let y0 = keys[i].1;
    let y1 = keys[i + 1].1;
    let h = (x1 - x0).max(1e-6);
    let t = ((frame - x0) / h).clamp(0.0, 1.0);
    let m0 = tangent(i);
    let m1 = tangent(i + 1);

    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;

    h00 * y0 + h10 * h * m0 + h01 * y1 + h11 * h * m1
}

/// Perceptually uniform logarithmic zoom spline: interpolates `ln(scale)` and exponentiates back.
pub fn eval_log_zoom_spline(frame: f64, keys: &[(f64, f64)]) -> f64 {
    let log_keys: Vec<(f64, f64)> = keys
        .iter()
        .map(|&(f, s)| (f, s.max(1e-4).ln()))
        .collect();
    eval_spline(frame, &log_keys).exp()
}

/// 2.5D aerial camera state combining log-zoom, continuous roll, and vertical pitch foreshortening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraState {
    pub scale: f64,
    pub rot_deg: f64,
    pub pitch_deg: f64,
    pub screen_cx: f64,
    pub screen_cy: f64,
}

impl CameraState {
    pub fn svg_transform(&self, focus_x: f64, focus_y: f64) -> String {
        let pitch_y = self.pitch_deg.clamp(0.0, 55.0).to_radians().cos();
        format!(
            "translate({sx:.2} {sy:.2}) scale(1.0 {py:.5}) rotate({rot:.3}) scale({sc:.5}) translate({ox:.2} {oy:.2})",
            sx = self.screen_cx,
            sy = self.screen_cy,
            py = pitch_y,
            rot = self.rot_deg,
            sc = self.scale,
            ox = -focus_x,
            oy = -focus_y
        )
    }

    pub fn project_to_screen(&self, focus_x: f64, focus_y: f64, mx: f64, my: f64) -> (f64, f64) {
        let dx = (mx - focus_x) * self.scale;
        let dy = (my - focus_y) * self.scale;
        let rad = self.rot_deg.to_radians();
        let (sin_r, cos_r) = rad.sin_cos();
        let rx = dx * cos_r - dy * sin_r;
        let ry = dx * sin_r + dy * cos_r;
        let pitch_y = self.pitch_deg.clamp(0.0, 55.0).to_radians().cos();
        (self.screen_cx + rx, self.screen_cy + ry * pitch_y)
    }
}

/// Standard cinematographic shot size taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShotSize {
    Ews,
    Ws,
    Ms,
    Cu,
    Ecu,
    Insert,
}

impl ShotSize {
    /// Typical vertical subject-to-frame height ratio for framing calculations.
    #[inline]
    pub const fn default_subject_height_ratio(self) -> f32 {
        match self {
            Self::Ews => 0.12,
            Self::Ws => 0.35,
            Self::Ms => 0.58,
            Self::Cu => 0.78,
            Self::Ecu => 0.94,
            Self::Insert => 0.65,
        }
    }
}

/// Standard cinematographic camera angle presets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraAngle {
    EyeLevel,
    Low,
    High,
    TopDown,
    Dutch(f32),
}

impl CameraAngle {
    /// Returns `(pitch_deg, roll_deg)` for camera rigging.
    #[inline]
    pub fn pitch_roll_deg(self) -> (f32, f32) {
        match self {
            Self::EyeLevel => (0.0, 0.0),
            Self::Low => (-14.0, 0.0),
            Self::High => (22.0, 0.0),
            Self::TopDown => (88.0, 0.0),
            Self::Dutch(deg) => (0.0, deg.clamp(-45.0, 45.0)),
        }
    }
}

/// Converts focal length (mm) and vertical sensor height (mm; 24.0 for full-frame 35mm) to vertical FOV degrees.
#[inline]
pub fn focal_length_to_vfov_deg(focal_mm: f32, sensor_height_mm: f32) -> f32 {
    let f = focal_mm.max(1.0);
    let h = sensor_height_mm.max(1.0);
    (2.0 * (h / (2.0 * f)).atan()).to_degrees().clamp(1.0, 175.0)
}

/// Computes compensated vertical FOV (degrees) for a Dolly Zoom (Vertigo effect) preserving subject frustum height.
#[inline]
pub fn dolly_zoom_fov_deg(base_fov_deg: f32, base_dist: f32, current_dist: f32) -> f32 {
    let clamped_fov = base_fov_deg.clamp(1.0, 175.0);
    let d0 = base_dist.max(1e-3);
    let d1 = current_dist.max(1e-3);
    let half_h = d0 * (clamped_fov.to_radians() * 0.5).tan();
    (2.0 * (half_h / d1).atan()).to_degrees().clamp(1.0, 175.0)
}

#[inline]
fn hash_grad_1d(ix: i64, seed: u64) -> f32 {
    let mixed = (ix as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ seed;
    let mut rng = SplitMix64::new(mixed);
    rng.next_f32() * 2.0 - 1.0
}

#[inline]
fn value_noise_1d(x: f32, seed: u64) -> f32 {
    let xi = x.floor() as i64;
    let xf = x - (xi as f32);
    let u = xf * xf * xf * (xf * (xf * 6.0 - 15.0) + 10.0);
    let a = hash_grad_1d(xi, seed);
    let b = hash_grad_1d(xi + 1, seed);
    a + (b - a) * u
}

/// Deterministic 2-octave low-frequency organic handheld micro-drift returning `(dx_px, dy_px, roll_deg)`.
pub fn perlin_handheld_drift(
    time_s: f32,
    freq_hz: f32,
    amp_px: f32,
    amp_roll_deg: f32,
    seed: u64,
) -> (f32, f32, f32) {
    let t = time_s * freq_hz.max(0.0);
    let fbm = |s: u64| -> f32 {
        let o1 = value_noise_1d(t, s);
        let o2 = value_noise_1d(t * 2.13 + 7.3, s.wrapping_add(0x517C_C1B7));
        ((o1 * 0.72 + o2 * 0.28) / 1.0).clamp(-1.0, 1.0)
    };
    let dx = fbm(seed ^ 0xA1A1_1001) * amp_px.max(0.0);
    let dy = fbm(seed ^ 0xB2B2_2002) * amp_px.max(0.0);
    let roll = fbm(seed ^ 0xC3C3_3003) * amp_roll_deg.max(0.0);
    (dx, dy, roll)
}

/// Renders non-destructive SVG composition guides (Rule of Thirds or Golden Ratio `phi` lines).
pub fn render_composition_guides(width: u32, height: u32, golden_ratio: bool) -> String {
    let w = width as f32;
    let h = height as f32;
    let (r1, r2) = if golden_ratio {
        (0.381_966_f32, 0.618_034_f32)
    } else {
        (1.0 / 3.0, 2.0 / 3.0)
    };
    let x1 = w * r1;
    let x2 = w * r2;
    let y1 = h * r1;
    let y2 = h * r2;
    format!(
        r##"<g id="studio-composition-guides" stroke="#FFFFFF" stroke-opacity="0.35" stroke-width="1.5" stroke-dasharray="6 6"><line x1="{x1:.1}" y1="0" x2="{x1:.1}" y2="{h:.1}" /><line x1="{x2:.1}" y1="0" x2="{x2:.1}" y2="{h:.1}" /><line x1="0" y1="{y1:.1}" x2="{w:.1}" y2="{y1:.1}" /><line x1="0" y1="{y2:.1}" x2="{w:.1}" y2="{y2:.1}" /></g>"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optics_dolly_zoom_handheld_and_degenerate_clamping() {
        let fov50 = focal_length_to_vfov_deg(50.0, 24.0);
        assert!((fov50 - 26.99).abs() < 0.2);
        let dz = dolly_zoom_fov_deg(40.0, 10.0, 20.0);
        assert!(dz > 18.0 && dz < 22.0);
        assert!(dolly_zoom_fov_deg(40.0, 0.0, -5.0).is_finite());

        let (dx1, dy1, r1) = perlin_handheld_drift(1.25, 0.35, 4.0, 0.4, 42);
        let (dx2, dy2, r2) = perlin_handheld_drift(1.25, 0.35, 4.0, 0.4, 42);
        assert_eq!((dx1, dy1, r1), (dx2, dy2, r2));
        assert!(dx1.abs() <= 4.01 && dy1.abs() <= 4.01 && r1.abs() <= 0.41);

        let guides = render_composition_guides(1920, 1080, true);
        assert!(guides.contains("studio-composition-guides") && guides.contains("<line"));
        assert!(ShotSize::Ecu.default_subject_height_ratio() > ShotSize::Ws.default_subject_height_ratio());
        assert_eq!(CameraAngle::Dutch(90.0).pitch_roll_deg(), (0.0, 45.0));
    }
}
