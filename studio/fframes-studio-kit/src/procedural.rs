//! Stateless analytical particle systems `f(t)` and parametric JSON/CSV batch loaders.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::SplitMix64;

/// Configuration for a pure, frame-order-independent analytical particle emitter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleSpec {
    pub count: usize,
    pub seed: u64,
    pub origin: (f32, f32),
    pub spread_x: f32,
    pub speed_min: f32,
    pub speed_max: f32,
    pub gravity_y: f32,
    pub life_s: f32,
    pub looping: bool,
}

/// Resolved single-particle state at instant `time_s`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleState {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age_norm: f32,
    pub radius: f32,
    pub alpha: f32,
}

/// Evaluates all particles strictly as a pure analytical function of `(spec, time_s)`.
pub fn eval_particles_at(spec: &ParticleSpec, time_s: f32) -> Vec<ParticleState> {
    let life = spec.life_s.max(1e-3);
    let mut out = Vec::with_capacity(spec.count);
    for idx in 0..spec.count {
        let mut rng = SplitMix64::new(spec.seed ^ ((idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        let phase = rng.next_f32() * life;
        let x0 = spec.origin.0 + rng.range_f32(-spec.spread_x.abs(), spec.spread_x.abs());
        let y0 = spec.origin.1;
        let angle = rng.range_f32(-std::f32::consts::FRAC_PI_2 - 0.6, -std::f32::consts::FRAC_PI_2 + 0.6);
        let speed = rng.range_f32(spec.speed_min.min(spec.speed_max), spec.speed_min.max(spec.speed_max));
        let vx = angle.cos() * speed;
        let vy0 = angle.sin() * speed;
        let radius = rng.range_f32(2.0, 6.5);

        let local_t = if spec.looping {
            (time_s + phase).rem_euclid(life)
        } else {
            (time_s - phase).clamp(0.0, life)
        };
        let age_norm = (local_t / life).clamp(0.0, 1.0);
        let x = x0 + vx * local_t;
        let y = y0 + vy0 * local_t + 0.5 * spec.gravity_y * local_t * local_t;
        let vy = vy0 + spec.gravity_y * local_t;
        let fade_in = (age_norm / 0.12).clamp(0.0, 1.0);
        let fade_out = ((1.0 - age_norm) / 0.25).clamp(0.0, 1.0);
        let alpha = if !spec.looping && time_s < phase {
            0.0
        } else {
            (fade_in * fade_out).clamp(0.0, 1.0)
        };

        out.push(ParticleState {
            x,
            y,
            vx,
            vy,
            age_norm,
            radius,
            alpha,
        });
    }
    out
}

/// Precomputed physics trajectory baked offline (e.g. boids, force-directed graphs, ribbons).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrecomputedTrajectory {
    pub fps: u32,
    pub frames: Vec<Vec<[f32; 2]>>,
}

impl PrecomputedTrajectory {
    pub fn from_json_str(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }

    pub fn points_at(&self, frame: usize) -> &[[f32; 2]] {
        if self.frames.is_empty() {
            return &[];
        }
        &self.frames[frame.min(self.frames.len() - 1)]
    }
}

/// Parses a JSON array of parametric batch/A-B hook variant rows.
pub fn load_parametric_variants_json(
    raw: &str,
) -> Result<Vec<Map<String, Value>>, serde_json::Error> {
    serde_json::from_str(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stateless_particles_are_deterministic_and_frame_order_independent() {
        let spec = ParticleSpec {
            count: 24,
            seed: 7,
            origin: (540.0, 960.0),
            spread_x: 120.0,
            speed_min: 40.0,
            speed_max: 140.0,
            gravity_y: 90.0,
            life_s: 2.0,
            looping: true,
        };
        let a = eval_particles_at(&spec, 1.35);
        let b = eval_particles_at(&spec, 1.35);
        assert_eq!(a.len(), 24);
        assert_eq!(a, b);
        let rows = load_parametric_variants_json(r#"[{"hook":"A"},{"hook":"B"}]"#).unwrap();
        assert_eq!(rows.len(), 2);
    }
}
