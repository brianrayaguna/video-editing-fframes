//! True-3D Cinematic Drone Camera Rig (`Drone3dRig`) & Precomputed `BakedCameraPath`
//! for Geoverum (`fframes::three_d`).
//!
//! Combines four cinema-grade physics layers:
//! 1. **C1 Fritsch-Carlson Spline Guide** — continuous velocity across multi-waypoint flights
//!    with zero start-stop hitching at intermediate beats.
//! 2. **Critically-Damped Spring-Damper Inertia** — smooth blended `spring_omega` across urgency
//!    regimes plus velocity-coupled automatic banking roll (`auto_bank_roll`).
//! 3. **Logarithmic Zoom & Dynamic Focal Length** — perceptually uniform `ln(distance)` scaling,
//!    speed-coupled FOV breathing, and distance-coupled Depth of Field.
//! 4. **O(1) Precomputed Path (`BakedCameraPath`)** — bakes all frames once for deterministic
//!    constant-time frame evaluation and hold-jerk verification (`<= 0.05 px/f^2`).

use crate::camera::{clamp01, eval_spline, lerp};

/// Narrative pacing preset governing tracking responsiveness, inertia, and lens breathing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacingUrgency {
    /// Slow orbital contemplation & closing thesis holds (heavy inertia, calm telephoto).
    Contemplative,
    /// Smooth continuous coastline/border tracking glide (minimal jerk, steady flow).
    Gliding,
    /// Standard documentary explanation glide (balanced inertia & subtle FOV breathing).
    Narrative,
    /// High-energy data reveal or geographic climb (snappy tracking, crisp bank roll).
    Urgent,
    /// Fast ocean/region whip-swoop between hooks (rapid spring response + wide flight FOV).
    WhipCut,
}

impl PacingUrgency {
    /// Natural angular frequency `omega` (rad/s) for the critically-damped spring-damper.
    #[inline]
    pub const fn spring_omega(self) -> f64 {
        match self {
            Self::Contemplative => 2.6,
            Self::Gliding => 3.4,
            Self::Narrative => 4.2,
            Self::Urgent => 6.4,
            Self::WhipCut => 9.5,
        }
    }

    /// Automatic dynamic FOV boost (degrees) added proportionally to flight speed.
    #[inline]
    pub const fn speed_fov_boost_deg(self) -> f64 {
        match self {
            Self::Contemplative => 1.5,
            Self::Gliding => 2.5,
            Self::Narrative => 3.5,
            Self::Urgent => 6.0,
            Self::WhipCut => 9.5,
        }
    }

    /// Mid-transition aerial Y-axis altitude arch factor (`0.0..0.5`).
    #[inline]
    pub const fn transit_arch_factor(self) -> f64 {
        match self {
            Self::Contemplative => 0.04,
            Self::Gliding => 0.08,
            Self::Narrative => 0.14,
            Self::Urgent => 0.24,
            Self::WhipCut => 0.38,
        }
    }
}

/// Declarative 3D aerial waypoint around a geographic target in world meters (`100 px = 1.0 m`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drone3dWaypoint {
    /// 1-indexed frame at which this beat becomes the active camera target.
    pub frame: f64,
    /// Ground / 3D subject target `[x, y, z]` in meters.
    pub target: [f64; 3],
    /// Orbital distance from `target` in meters.
    pub distance: f64,
    /// Full 360° horizontal orbit angle around `+Y` in degrees (`0° = +Z south`, `90° = +X east`).
    pub azimuth_deg: f64,
    /// Vertical elevation angle above the ground plane in degrees (`10° = low swoop`, `80° = top-down`).
    pub elevation_deg: f64,
    /// Base vertical field-of-view in degrees (`24°–32°` telephoto compression, `38°–48°` wide flight).
    pub fov_deg: f64,
    /// Explicit artistic banking roll in degrees (summed with automatic velocity banking).
    pub roll_deg: f64,
    /// Depth-of-field far blur radius in pixels at 1080p (`0.0` disables `DoF`).
    pub focus_blur: f64,
    /// Narration urgency driving inertial dampening & dynamic FOV into this waypoint.
    pub urgency: PacingUrgency,
}

/// Resolved frame-ready 3D camera pose (directly compatible with `fframes::three_d::Camera`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drone3dPose {
    pub position: [f32; 3],
    pub target: [f32; 3],
    pub fov_deg: f32,
    pub roll_rad: f32,
    pub focus_distance: f32,
    pub focus_blur: f32,
    /// Instantaneous horizontal/3D ground tracking speed (meters/sec), useful for syncing whoosh SFX.
    pub speed_mps: f32,
    /// Instantaneous 3D eye-position speed (meters/sec), capturing zoom, orbit, tilt, and pan.
    pub camera_speed_mps: f32,
    /// Directional shutter blur hint (pixels at 1080p) active only during fast whip-swoops (`0.0` on holds).
    pub shutter_blur_px: f32,
}

impl Drone3dPose {
    /// Convert directly into an `fframes::three_d::Camera` when the `three_d` feature is enabled.
    #[cfg(feature = "three_d")]
    pub fn to_three_d_camera(&self) -> fframes::three_d::Camera {
        let pos = fframes::three_d::vec3(self.position[0], self.position[1], self.position[2]);
        let tgt = fframes::three_d::vec3(self.target[0], self.target[1], self.target[2]);
        let cam = fframes::three_d::Camera::perspective(self.fov_deg)
            .position(pos)
            .look_at(tgt)
            .roll(self.roll_rad);
        if self.focus_blur > 0.05 {
            cam.focus(self.focus_distance, self.focus_blur)
        } else {
            cam
        }
    }
}

/// Critically-damped spring-damper 1D step (exact analytical solution, unconditionally stable at any dt).
#[inline]
pub fn spring_damp_step(current: f64, velocity: f64, target: f64, omega: f64, dt: f64) -> (f64, f64) {
    let x0 = current - target;
    let exp = (-omega * dt).exp();
    let c1 = x0;
    let c2 = velocity + omega * x0;
    let next_x = target + (c1 + c2 * dt) * exp;
    let next_v = (c2 - omega * (c1 + c2 * dt)) * exp;
    (next_x, next_v)
}

#[inline]
fn smootherstep01(t: f64) -> f64 {
    let x = clamp01(t);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

struct GuideCurves {
    tx: Vec<(f64, f64)>,
    ty: Vec<(f64, f64)>,
    tz: Vec<(f64, f64)>,
    ln_dist: Vec<(f64, f64)>,
    az: Vec<(f64, f64)>,
    el: Vec<(f64, f64)>,
    fov: Vec<(f64, f64)>,
    roll: Vec<(f64, f64)>,
    blur: Vec<(f64, f64)>,
}

impl GuideCurves {
    fn from_waypoints(wps: &[Drone3dWaypoint]) -> Self {
        let mut tx = Vec::with_capacity(wps.len());
        let mut ty = Vec::with_capacity(wps.len());
        let mut tz = Vec::with_capacity(wps.len());
        let mut ln_dist = Vec::with_capacity(wps.len());
        let mut az = Vec::with_capacity(wps.len());
        let mut el = Vec::with_capacity(wps.len());
        let mut fov = Vec::with_capacity(wps.len());
        let mut roll = Vec::with_capacity(wps.len());
        let mut blur = Vec::with_capacity(wps.len());
        for wp in wps {
            tx.push((wp.frame, wp.target[0]));
            ty.push((wp.frame, wp.target[1]));
            tz.push((wp.frame, wp.target[2]));
            ln_dist.push((wp.frame, wp.distance.max(0.1).ln()));
            az.push((wp.frame, wp.azimuth_deg));
            el.push((wp.frame, wp.elevation_deg));
            fov.push((wp.frame, wp.fov_deg));
            roll.push((wp.frame, wp.roll_deg));
            blur.push((wp.frame, wp.focus_blur));
        }
        Self {
            tx,
            ty,
            tz,
            ln_dist,
            az,
            el,
            fov,
            roll,
            blur,
        }
    }

    fn sample(&self, wps: &[Drone3dWaypoint], f: f64) -> (Drone3dWaypoint, f64, f64, f64) {
        if wps.is_empty() {
            let def = Drone3dWaypoint {
                frame: 1.0,
                target: [0.0, 0.0, 0.0],
                distance: 8.0,
                azimuth_deg: 0.0,
                elevation_deg: 35.0,
                fov_deg: 38.0,
                roll_deg: 0.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Narrative,
            };
            return (def, 0.0, def.urgency.spring_omega(), def.urgency.speed_fov_boost_deg());
        }
        if wps.len() == 1 || f <= wps[0].frame {
            let w0 = wps[0];
            return (w0, 0.0, w0.urgency.spring_omega(), w0.urgency.speed_fov_boost_deg());
        }
        let last = wps[wps.len() - 1];
        if f >= last.frame {
            return (last, 0.0, last.urgency.spring_omega(), last.urgency.speed_fov_boost_deg());
        }

        // Locate active segment for smooth omega/arch blending
        let mut seg_idx = 0usize;
        while seg_idx + 1 < wps.len() && f > wps[seg_idx + 1].frame {
            seg_idx += 1;
        }
        let a = wps[seg_idx];
        let b = wps[(seg_idx + 1).min(wps.len() - 1)];
        let t = clamp01((f - a.frame) / (b.frame - a.frame).max(1e-6));
        let s = smootherstep01(t);

        let omega = lerp(a.urgency.spring_omega(), b.urgency.spring_omega(), s);
        let fov_boost = lerp(a.urgency.speed_fov_boost_deg(), b.urgency.speed_fov_boost_deg(), s);
        let arch_factor = lerp(a.urgency.transit_arch_factor(), b.urgency.transit_arch_factor(), s);

        let lateral = (b.target[0] - a.target[0]).hypot(b.target[2] - a.target[2]);
        let zoom_ratio = (b.distance.max(0.1) / a.distance.max(0.1)).ln().abs();
        let lateral_weight = if zoom_ratio > 0.35 {
            0.0
        } else {
            ((lateral - 2.5) / 8.0).clamp(0.0, 1.0)
        };
        let arch_bump = (t * std::f64::consts::PI).sin() * lateral_weight;

        let base_dist = eval_spline(f, &self.ln_dist).exp();
        let arch_dist = base_dist * (1.0 + arch_factor * arch_bump);

        let wp = Drone3dWaypoint {
            frame: f,
            target: [
                eval_spline(f, &self.tx),
                eval_spline(f, &self.ty),
                eval_spline(f, &self.tz),
            ],
            distance: arch_dist,
            azimuth_deg: eval_spline(f, &self.az),
            elevation_deg: eval_spline(f, &self.el),
            fov_deg: eval_spline(f, &self.fov),
            roll_deg: eval_spline(f, &self.roll),
            focus_blur: eval_spline(f, &self.blur).max(0.0),
            urgency: b.urgency,
        };
        (wp, arch_bump, omega, fov_boost)
    }
}

/// Precomputed O(1) per-frame camera trajectory baked once from `Drone3dRig`.
#[derive(Debug, Clone)]
pub struct BakedCameraPath {
    poses: Vec<Drone3dPose>,
}

impl BakedCameraPath {
    /// Constant-time lookup for 1-indexed frame `frame_1idx`.
    #[inline]
    pub fn pose(&self, frame_1idx: usize) -> Drone3dPose {
        if self.poses.is_empty() {
            return Drone3dPose {
                position: [0.0, 4.6, 6.5],
                target: [0.0, 0.0, 0.0],
                fov_deg: 38.0,
                roll_rad: 0.0,
                focus_distance: 8.0,
                focus_blur: 0.0,
                speed_mps: 0.0,
                camera_speed_mps: 0.0,
                shutter_blur_px: 0.0,
            };
        }
        let idx = frame_1idx.saturating_sub(1).min(self.poses.len() - 1);
        self.poses[idx]
    }

    pub fn len(&self) -> usize {
        self.poses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.poses.is_empty()
    }

    /// Maximum second-difference jerk (m/s per frame^2) across calm reading hold frames (`speed_mps < 0.4`).
    pub fn max_hold_jerk(&self) -> f64 {
        if self.poses.len() < 3 {
            return 0.0;
        }
        let mut max_j = 0.0_f64;
        for w in self.poses.windows(3) {
            if w[0].speed_mps < 0.4 && w[1].speed_mps < 0.4 && w[2].speed_mps < 0.4 {
                let a0 = f64::from(w[1].speed_mps - w[0].speed_mps);
                let a1 = f64::from(w[2].speed_mps - w[1].speed_mps);
                max_j = max_j.max((a1 - a0).abs());
            }
        }
        max_j
    }
}

/// Continuous C-infinity harmonic living-camera motion layered smoothly onto `Drone3dRig` so
/// 3D map cameras never freeze to a dead static frame while preserving `hold_jerk <= 0.05 px/f^2`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LivingCameraDrift {
    /// Subtle logarithmic zoom breathing amplitude (e.g. `0.018` = +/-1.8% slow zoom breath).
    pub zoom_amp_ratio: f64,
    /// Continuous horizontal orbital azimuth sweep amplitude in degrees (quadrature-phased vs zoom).
    pub az_amp_deg: f64,
    /// Continuous vertical elevation tilt breathing amplitude in degrees.
    pub el_amp_deg: f64,
    /// Gentle aerial roll drift amplitude in degrees.
    pub roll_amp_deg: f64,
    /// Base harmonic cycle period in seconds (`9.0..14.0s` for calm documentary flight).
    pub period_s: f64,
}

impl LivingCameraDrift {
    /// Documentary living-camera default: always gracefully alive on every frame without dizziness.
    pub const fn documentary_gentle() -> Self {
        Self {
            zoom_amp_ratio: 0.020,
            az_amp_deg: 2.4,
            el_amp_deg: 1.5,
            roll_amp_deg: 0.9,
            period_s: 11.0,
        }
    }
}

/// Deterministic, pure 3D Drone Camera Rig with C1 Fritsch-Carlson spline guide, smooth
/// spring-damper inertia, auto-bank roll, dynamic focal length (FOV), and O(1) path baking.
#[derive(Debug, Clone)]
pub struct Drone3dRig {
    pub waypoints: Vec<Drone3dWaypoint>,
    pub fps: f64,
    /// Degrees of automatic banking roll per unit lateral acceleration (clamped safely to `±8°`).
    pub auto_bank_gain: f64,
    /// Optional continuous C-infinity living camera drift so no reading beat ever stalls static.
    pub living_drift: Option<LivingCameraDrift>,
}

impl Drone3dRig {
    pub fn new(waypoints: Vec<Drone3dWaypoint>, fps: f64) -> Self {
        Self {
            waypoints,
            fps: fps.max(1.0),
            auto_bank_gain: 0.45,
            living_drift: None,
        }
    }

    /// Enable continuous C-infinity living camera drift (slow zoom breath + gentle 3D orbit/tilt).
    pub fn with_living_drift(mut self, drift: LivingCameraDrift) -> Self {
        self.living_drift = Some(drift);
        self
    }

    /// Bake all frames `1..=total_frames` in a single linear pass for `O(1)` lookup inside `render_frame`.
    pub fn precompute(&self, total_frames: usize) -> BakedCameraPath {
        let count = total_frames.max(1);
        let curves = GuideCurves::from_waypoints(&self.waypoints);
        let dt = 1.0 / self.fps;
        let (init, _, _, _) = curves.sample(&self.waypoints, 1.0);

        let mut tx = init.target[0];
        let mut ty = init.target[1];
        let mut tz = init.target[2];
        let mut vtx = 0.0;
        let mut vty = 0.0;
        let mut vtz = 0.0;

        let mut ln_dist = init.distance.max(0.1).ln();
        let mut v_ln_dist = 0.0;

        let mut az = init.azimuth_deg;
        let mut v_az = 0.0;

        let mut el = init.elevation_deg;
        let mut v_el = 0.0;

        let mut fov = init.fov_deg;
        let mut v_fov = 0.0;

        let mut roll = init.roll_deg;
        let mut v_roll = 0.0;

        let mut blur = init.focus_blur;
        let mut v_blur = 0.0;

        let mut poses = Vec::with_capacity(count);
        let mut prev_pos: Option<[f64; 3]> = None;
        for step in 1..=count {
            let (mut guide, arch_bump, omega, fov_boost) = curves.sample(&self.waypoints, step as f64);

            // Quadrature-phased harmonic drift ensures strictly non-zero smooth 3D velocity at all times
            if let Some(d) = self.living_drift {
                let t_s = (step - 1) as f64 * dt;
                let w = std::f64::consts::TAU / d.period_s.max(2.0);
                let zoom_mul = (d.zoom_amp_ratio * (w * t_s).cos()).exp();
                guide.distance = (guide.distance * zoom_mul).max(0.2);
                guide.azimuth_deg += d.az_amp_deg * (w * t_s).sin();
                guide.elevation_deg = (guide.elevation_deg + d.el_amp_deg * (w * 0.73 * t_s + 0.6).sin()).clamp(8.0, 86.0);
                guide.roll_deg += d.roll_amp_deg * (w * 0.59 * t_s + 1.1).cos();
            }

            (tx, vtx) = spring_damp_step(tx, vtx, guide.target[0], omega, dt);
            (ty, vty) = spring_damp_step(ty, vty, guide.target[1], omega, dt);
            (tz, vtz) = spring_damp_step(tz, vtz, guide.target[2], omega, dt);

            (ln_dist, v_ln_dist) =
                spring_damp_step(ln_dist, v_ln_dist, guide.distance.max(0.1).ln(), omega * 0.92, dt);

            (az, v_az) = spring_damp_step(az, v_az, guide.azimuth_deg, omega * 0.88, dt);
            (el, v_el) = spring_damp_step(el, v_el, guide.elevation_deg, omega * 0.90, dt);

            let speed_xz = (vtx * vtx + vtz * vtz).sqrt();
            let speed_norm = clamp01(speed_xz / 14.0);
            let dyn_fov_target = (guide.fov_deg
                + fov_boost * (0.65 * speed_norm + 0.35 * arch_bump))
                .clamp(18.0, 62.0);
            (fov, v_fov) = spring_damp_step(fov, v_fov, dyn_fov_target, omega * 0.78, dt);

            let auto_bank = (-vtx * self.auto_bank_gain - v_az * 0.06).clamp(-8.0, 8.0);
            (roll, v_roll) = spring_damp_step(roll, v_roll, guide.roll_deg + auto_bank, omega * 0.72, dt);

            (blur, v_blur) = spring_damp_step(blur, v_blur, guide.focus_blur, omega * 0.85, dt);

            let dist = ln_dist.exp();
            let az_r = az.to_radians();
            let el_r = el.clamp(4.0, 88.0).to_radians();
            let px = tx + az_r.sin() * el_r.cos() * dist;
            let py = ty + el_r.sin() * dist;
            let pz = tz + az_r.cos() * el_r.cos() * dist;
            let speed_mps = (vtx * vtx + vty * vty + vtz * vtz).sqrt();
            let camera_speed_mps = prev_pos.map_or(speed_mps, |p0| {
                let dx = px - p0[0];
                let dy = py - p0[1];
                let dz = pz - p0[2];
                (dx * dx + dy * dy + dz * dz).sqrt() * self.fps
            });
            prev_pos = Some([px, py, pz]);
            let shutter_blur_px = if speed_mps > 3.0 {
                ((speed_mps - 3.0) * 1.4).min(16.0)
            } else {
                0.0
            };

            poses.push(Drone3dPose {
                position: [px as f32, py as f32, pz as f32],
                target: [tx as f32, ty as f32, tz as f32],
                fov_deg: fov as f32,
                roll_rad: (roll.to_radians()) as f32,
                focus_distance: dist as f32,
                focus_blur: blur.max(0.0) as f32,
                speed_mps: speed_mps as f32,
                camera_speed_mps: camera_speed_mps as f32,
                shutter_blur_px: shutter_blur_px as f32,
            });
        }
        BakedCameraPath { poses }
    }

    /// Deterministically integrate the C1 critically-damped inertial camera state up to `frame_1idx`.
    /// For multi-frame video rendering, prefer `precompute(total_frames).pose(frame_1idx)`.
    pub fn evaluate(&self, frame_1idx: usize) -> Drone3dPose {
        self.precompute(frame_1idx.max(1)).pose(frame_1idx.max(1))
    }
}
