//! Deterministic easing, C1/C2 monotonic cubic Hermite splines (no velocity stops!),
//! exponential log-zoom interpolation, and 2.5D perspective pitch + roll camera math.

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

/// Legacy piecewise smoothstep evaluator (kept for exact-stop transitions).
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
/// Produces silky-smooth continuous velocity (no start-stop hitching between waypoints)
/// and guarantees zero overshoot on plateaus or sharp direction changes.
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

    // Find segment index i where keys[i].0 <= frame <= keys[i+1].0
    let mut i = 0;
    while i + 1 < n && frame > keys[i + 1].0 {
        i += 1;
    }

    let secant = |k: usize| -> f64 {
        let dx = (keys[k + 1].0 - keys[k].0).max(1e-6);
        (keys[k + 1].1 - keys[k].1) / dx
    };

    // Monotonic tangent at knot k
    let tangent = |k: usize| -> f64 {
        if k == 0 {
            secant(0) * 0.5
        } else if k == n - 1 {
            secant(n - 2) * 0.5
        } else {
            let d0 = secant(k - 1);
            let d1 = secant(k);
            if d0 * d1 <= 0.0 {
                // Local extremum or plateau -> smooth zero slope (zero wobble!)
                0.0
            } else {
                // Weighted harmonic mean (Fritsch-Carlson) for C1 velocity continuity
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

/// Perceptually uniform logarithmic zoom spline: interpolates `ln(scale)` with C1 Hermite
/// continuity and exponentiates back so 2x zooms feel identical at every altitude.
pub fn eval_log_zoom_spline(frame: f64, keys: &[(f64, f64)]) -> f64 {
    let log_keys: Vec<(f64, f64)> = keys
        .iter()
        .map(|&(f, s)| (f, s.max(1e-4).ln()))
        .collect();
    eval_spline(frame, &log_keys).exp()
}

/// 2.5D aerial map camera state combining log-zoom, continuous roll, and vertical pitch foreshortening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraState {
    pub scale: f64,
    pub rot_deg: f64,
    /// Subtle aerial tilt in degrees (0 = top-down flat, 20-32 = cinematic 2.5D foreshortening).
    pub pitch_deg: f64,
    pub screen_cx: f64,
    pub screen_cy: f64,
}

impl CameraState {
    /// Build SVG transform anchoring `(focus_x, focus_y)` in map-space to `(screen_cx, screen_cy)`
    /// with 2.5D pitch foreshortening applied in screen vertical space.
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

    /// Project a map-space coordinate `(mx, my)` to upright screen-space `(sx, sy)` so UI badges,
    /// stat pills, and map pins track exact geography while staying horizontally upright.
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
