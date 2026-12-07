//! Brand-neutral 3D Cinematic Drone Camera Rig (`Drone3dRig`), `BakedCameraPath`,
//! unit quaternion SLERP orientation interpolation, and studio 3-point lighting ratios.

use crate::camera::{clamp01, eval_spline, lerp};

/// Narrative pacing preset governing tracking responsiveness, inertia, and lens breathing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacingUrgency {
    Contemplative,
    Gliding,
    Narrative,
    Urgent,
    WhipCut,
}

impl PacingUrgency {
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

/// Declarative 3D aerial waypoint around a target in world meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drone3dWaypoint {
    pub frame: f64,
    pub target: [f64; 3],
    pub distance: f64,
    pub azimuth_deg: f64,
    pub elevation_deg: f64,
    pub fov_deg: f64,
    pub roll_deg: f64,
    pub focus_blur: f64,
    pub urgency: PacingUrgency,
}

/// Resolved frame-ready 3D camera pose compatible with `fframes::three_d::Camera`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drone3dPose {
    pub position: [f32; 3],
    pub target: [f32; 3],
    pub fov_deg: f32,
    pub roll_rad: f32,
    pub focus_distance: f32,
    pub focus_blur: f32,
    pub speed_mps: f32,
    pub camera_speed_mps: f32,
    pub shutter_blur_px: f32,
}

impl Drone3dPose {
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

/// Critically-damped spring-damper 1D step (exact analytical solution).
#[inline]
pub fn spring_damp_step(
    current: f64,
    velocity: f64,
    target: f64,
    omega: f64,
    dt: f64,
) -> (f64, f64) {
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
            return (
                def,
                0.0,
                def.urgency.spring_omega(),
                def.urgency.speed_fov_boost_deg(),
            );
        }
        if wps.len() == 1 || f <= wps[0].frame {
            let w0 = wps[0];
            return (
                w0,
                0.0,
                w0.urgency.spring_omega(),
                w0.urgency.speed_fov_boost_deg(),
            );
        }
        let last = wps[wps.len() - 1];
        if f >= last.frame {
            return (
                last,
                0.0,
                last.urgency.spring_omega(),
                last.urgency.speed_fov_boost_deg(),
            );
        }

        let mut seg_idx = 0usize;
        while seg_idx + 1 < wps.len() && f > wps[seg_idx + 1].frame {
            seg_idx += 1;
        }
        let a = wps[seg_idx];
        let b = wps[(seg_idx + 1).min(wps.len() - 1)];
        let t = clamp01((f - a.frame) / (b.frame - a.frame).max(1e-6));
        let s = smootherstep01(t);

        let omega = lerp(a.urgency.spring_omega(), b.urgency.spring_omega(), s);
        let fov_boost = lerp(
            a.urgency.speed_fov_boost_deg(),
            b.urgency.speed_fov_boost_deg(),
            s,
        );
        let arch_factor = lerp(
            a.urgency.transit_arch_factor(),
            b.urgency.transit_arch_factor(),
            s,
        );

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

/// Continuous C-infinity harmonic living-camera motion layered smoothly onto `Drone3dRig`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LivingCameraDrift {
    pub zoom_amp_ratio: f64,
    pub az_amp_deg: f64,
    pub el_amp_deg: f64,
    pub roll_amp_deg: f64,
    pub period_s: f64,
}

impl LivingCameraDrift {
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

/// Deterministic 3D Drone Camera Rig with C1 spline guide, spring-damper inertia, and O(1) baking.
#[derive(Debug, Clone)]
pub struct Drone3dRig {
    pub waypoints: Vec<Drone3dWaypoint>,
    pub fps: f64,
    pub auto_bank_gain: f64,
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

    pub fn with_living_drift(mut self, drift: LivingCameraDrift) -> Self {
        self.living_drift = Some(drift);
        self
    }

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
            let (mut guide, arch_bump, omega, fov_boost) =
                curves.sample(&self.waypoints, step as f64);

            if let Some(d) = self.living_drift {
                let t_s = (step - 1) as f64 * dt;
                let w = std::f64::consts::TAU / d.period_s.max(2.0);
                let zoom_mul = (d.zoom_amp_ratio * (w * t_s).cos()).exp();
                guide.distance = (guide.distance * zoom_mul).max(0.2);
                guide.azimuth_deg += d.az_amp_deg * (w * t_s).sin();
                guide.elevation_deg =
                    (guide.elevation_deg + d.el_amp_deg * (w * 0.73 * t_s + 0.6).sin())
                        .clamp(8.0, 86.0);
                guide.roll_deg += d.roll_amp_deg * (w * 0.59 * t_s + 1.1).cos();
            }

            (tx, vtx) = spring_damp_step(tx, vtx, guide.target[0], omega, dt);
            (ty, vty) = spring_damp_step(ty, vty, guide.target[1], omega, dt);
            (tz, vtz) = spring_damp_step(tz, vtz, guide.target[2], omega, dt);
            (ln_dist, v_ln_dist) = spring_damp_step(
                ln_dist,
                v_ln_dist,
                guide.distance.max(0.1).ln(),
                omega * 0.92,
                dt,
            );
            (az, v_az) = spring_damp_step(az, v_az, guide.azimuth_deg, omega * 0.88, dt);
            (el, v_el) = spring_damp_step(el, v_el, guide.elevation_deg, omega * 0.90, dt);

            let speed_xz = (vtx * vtx + vtz * vtz).sqrt();
            let speed_norm = clamp01(speed_xz / 14.0);
            let dyn_fov_target = (guide.fov_deg
                + fov_boost * (0.65 * speed_norm + 0.35 * arch_bump))
                .clamp(18.0, 62.0);
            (fov, v_fov) = spring_damp_step(fov, v_fov, dyn_fov_target, omega * 0.78, dt);

            let auto_bank = (-vtx * self.auto_bank_gain - v_az * 0.06).clamp(-8.0, 8.0);
            (roll, v_roll) =
                spring_damp_step(roll, v_roll, guide.roll_deg + auto_bank, omega * 0.72, dt);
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

    pub fn evaluate(&self, frame_1idx: usize) -> Drone3dPose {
        self.precompute(frame_1idx.max(1)).pose(frame_1idx.max(1))
    }

    /// Builds a parameterized tilted 3D plane-sweep rig with three orbital waypoints and optional
    /// living camera drift for rankings, tables, or spatial infographic planes.
    pub fn tilted_plane_sweep(cfg: TiltedPlaneSweepConfig) -> Self {
        let mid_frame = cfg.start_frame + (cfg.end_frame - cfg.start_frame) * cfg.mid_ratio.clamp(0.1, 0.9);
        let waypoints = vec![
            Drone3dWaypoint {
                frame: cfg.start_frame,
                target: cfg.targets[0],
                distance: cfg.start_dist.max(1.0),
                azimuth_deg: cfg.azimuth_deg[0],
                elevation_deg: cfg.elevation_deg[0],
                fov_deg: cfg.fov_deg,
                roll_deg: cfg.roll_deg[0],
                focus_blur: 0.0,
                urgency: PacingUrgency::Narrative,
            },
            Drone3dWaypoint {
                frame: mid_frame,
                target: cfg.targets[1],
                distance: cfg.end_dist.max(1.0),
                azimuth_deg: cfg.azimuth_deg[1],
                elevation_deg: cfg.elevation_deg[1],
                fov_deg: cfg.fov_deg,
                roll_deg: cfg.roll_deg[1],
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
            Drone3dWaypoint {
                frame: cfg.end_frame.max(cfg.start_frame + 1.0),
                target: cfg.targets[2],
                distance: cfg.end_dist.max(1.0) * cfg.tail_dist_factor.max(0.1),
                azimuth_deg: cfg.azimuth_deg[2],
                elevation_deg: cfg.elevation_deg[2],
                fov_deg: cfg.fov_deg,
                roll_deg: cfg.roll_deg[2],
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
        ];
        let rig = Self::new(waypoints, cfg.fps);
        match cfg.living_drift {
            Some(drift) => rig.with_living_drift(drift),
            None => rig,
        }
    }
}

/// Brand-neutral configuration for [`Drone3dRig::tilted_plane_sweep`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TiltedPlaneSweepConfig {
    pub fps: f64,
    pub start_frame: f64,
    pub end_frame: f64,
    pub mid_ratio: f64,
    pub start_dist: f64,
    pub end_dist: f64,
    pub tail_dist_factor: f64,
    pub fov_deg: f64,
    pub targets: [[f64; 3]; 3],
    pub azimuth_deg: [f64; 3],
    pub elevation_deg: [f64; 3],
    pub roll_deg: [f64; 3],
    pub living_drift: Option<LivingCameraDrift>,
}

impl Default for TiltedPlaneSweepConfig {
    fn default() -> Self {
        Self {
            fps: 30.0,
            start_frame: 0.0,
            end_frame: 90.0,
            mid_ratio: 0.5,
            start_dist: 12.0,
            end_dist: 9.0,
            tail_dist_factor: 1.0,
            fov_deg: 40.0,
            targets: [[0.0, 0.0, -1.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.25]],
            azimuth_deg: [-5.0, 0.0, 4.0],
            elevation_deg: [60.0, 58.0, 60.0],
            roll_deg: [0.0, 0.0, 0.0],
            living_drift: None,
        }
    }
}

/// Unit quaternion supporting gimbal-lock-free SLERP interpolation for 3D camera rigs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub w: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Quat {
    pub fn normalized(self) -> Self {
        let len = (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if len < 1e-6 {
            return Self {
                w: 1.0,
                x: 0.0,
                y: 0.0,
                z: 0.0,
            };
        }
        Self {
            w: self.w / len,
            x: self.x / len,
            y: self.y / len,
            z: self.z / len,
        }
    }

    /// Constructs a quaternion from intrinsic `YXZ` Euler angles `(yaw, pitch, roll)` in radians.
    pub fn from_euler_yxz(yaw: f32, pitch: f32, roll: f32) -> Self {
        let (sy, cy) = (yaw * 0.5).sin_cos();
        let (sp, cp) = (pitch * 0.5).sin_cos();
        let (sr, cr) = (roll * 0.5).sin_cos();
        Self {
            w: cy * cp * cr + sy * sp * sr,
            x: cy * sp * cr + sy * cp * sr,
            y: sy * cp * cr - cy * sp * sr,
            z: cy * cp * sr - sy * sp * cr,
        }
        .normalized()
    }

    /// Shortest-arc spherical linear interpolation between two unit quaternions.
    pub fn slerp(self, other: Self, t: f32) -> Self {
        let u = t.clamp(0.0, 1.0);
        let a = self.normalized();
        let mut b = other.normalized();
        let mut dot = a.w * b.w + a.x * b.x + a.y * b.y + a.z * b.z;
        if dot < 0.0 {
            dot = -dot;
            b = Self {
                w: -b.w,
                x: -b.x,
                y: -b.y,
                z: -b.z,
            };
        }
        if dot > 0.9995 {
            return Self {
                w: a.w + (b.w - a.w) * u,
                x: a.x + (b.x - a.x) * u,
                y: a.y + (b.y - a.y) * u,
                z: a.z + (b.z - a.z) * u,
            }
            .normalized();
        }
        let theta0 = dot.clamp(-1.0, 1.0).acos();
        let theta = theta0 * u;
        let sin_theta0 = theta0.sin().max(1e-6);
        let s0 = (theta0 - theta).sin() / sin_theta0;
        let s1 = theta.sin() / sin_theta0;
        Self {
            w: a.w * s0 + b.w * s1,
            x: a.x * s0 + b.x * s1,
            y: a.y * s0 + b.y * s1,
            z: a.z * s0 + b.z * s1,
        }
        .normalized()
    }

    /// Extracts intrinsic `YXZ` Euler angles `(yaw, pitch, roll)` in radians.
    pub fn to_euler_yxz(self) -> (f32, f32, f32) {
        let q = self.normalized();
        let sin_p = (2.0 * (q.w * q.x - q.y * q.z)).clamp(-1.0, 1.0);
        let pitch = sin_p.asin();
        let yaw = (2.0 * (q.w * q.y + q.x * q.z)).atan2(1.0 - 2.0 * (q.x * q.x + q.y * q.y));
        let roll = (2.0 * (q.w * q.z + q.x * q.y)).atan2(1.0 - 2.0 * (q.x * q.x + q.z * q.z));
        (yaw, pitch, roll)
    }
}

/// Studio key-to-fill lighting contrast ratios (`2^stops : 1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingRatio {
    Flat1To1,
    HighKey2To1,
    Drama4To1,
    LowKey8To1,
    Noir16To1,
}

impl LightingRatio {
    #[inline]
    pub const fn fill_intensity(self, key_intensity: f32) -> f32 {
        let k = if key_intensity > 0.0 {
            key_intensity
        } else {
            0.0
        };
        match self {
            Self::Flat1To1 => k,
            Self::HighKey2To1 => k * 0.5,
            Self::Drama4To1 => k * 0.25,
            Self::LowKey8To1 => k * 0.125,
            Self::Noir16To1 => k * 0.0625,
        }
    }

    #[inline]
    pub const fn rim_intensity(self, key_intensity: f32) -> f32 {
        let k = if key_intensity > 0.0 {
            key_intensity
        } else {
            0.0
        };
        match self {
            Self::Flat1To1 => k * 0.35,
            Self::HighKey2To1 => k * 0.55,
            Self::Drama4To1 => k * 0.75,
            Self::LowKey8To1 => k * 0.95,
            Self::Noir16To1 => k * 1.15,
        }
    }
}

/// Configurable 3-point lighting preset (Key, Fill, Rim) compatible with `fframes::three_d::Scene`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreePointRig {
    pub ratio: LightingRatio,
    pub key_intensity: f32,
    pub key_color: [f32; 3],
    pub fill_color: [f32; 3],
    pub rim_color: [f32; 3],
}

impl Default for ThreePointRig {
    fn default() -> Self {
        Self {
            ratio: LightingRatio::Drama4To1,
            key_intensity: 2.8,
            key_color: [1.0, 0.96, 0.90],
            fill_color: [0.76, 0.86, 1.0],
            rim_color: [1.0, 0.98, 0.94],
        }
    }
}

impl ThreePointRig {
    #[cfg(feature = "three_d")]
    pub fn add_to_scene(&self, scene: &mut fframes::three_d::Scene) {
        use fframes::three_d::{Light, Node, Rgb, vec3};

        let key = Light::sun(
            Rgb::srgb(self.key_color[0], self.key_color[1], self.key_color[2]),
            self.key_intensity,
            vec3(6.0, 9.0, 6.0),
        );
        let fill = Light::directional(
            Rgb::srgb(self.fill_color[0], self.fill_color[1], self.fill_color[2]),
            self.ratio.fill_intensity(self.key_intensity),
            vec3(-7.0, 4.0, 5.0),
        );
        let rim = Light::directional(
            Rgb::srgb(self.rim_color[0], self.rim_color[1], self.rim_color[2]),
            self.ratio.rim_intensity(self.key_intensity),
            vec3(-2.0, 7.0, -8.0),
        );
        scene.add(Node::light(key));
        scene.add(Node::light(fill));
        scene.add(Node::light(rim));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn tilted_plane_sweep_builds_three_waypoints_from_caller_config() {
        let rig = Drone3dRig::tilted_plane_sweep(TiltedPlaneSweepConfig {
            fps: 30.0,
            start_frame: 10.0,
            end_frame: 110.0,
            start_dist: 14.0,
            end_dist: 8.0,
            elevation_deg: [64.0, 60.0, 62.0],
            fov_deg: 38.0,
            ..Default::default()
        });
        assert_eq!(rig.waypoints.len(), 3);
        assert!((rig.waypoints[0].fov_deg - 38.0).abs() < 1e-6);
        assert!(rig.waypoints[0].distance > rig.waypoints[1].distance);
        let baked = rig.precompute(120);
        assert!(baked.pose(10).fov_deg > 0.0);
    }

    #[cfg(feature = "three_d")]
    #[test]
    fn three_point_rig_adds_three_lights_to_scene() {
        let mut scene = fframes::three_d::Scene::new();
        ThreePointRig::default().add_to_scene(&mut scene);
    }
}
