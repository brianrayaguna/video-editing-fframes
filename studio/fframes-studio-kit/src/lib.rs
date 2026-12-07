//! Brand-neutral studio craft kit for `fframes`.
//!
//! All `render_frame`-callable helpers are pure, deterministic, panic-free, and free of runtime I/O.

pub mod audio;
pub mod audio_reactive;
pub mod camera;
pub mod cartography;
pub mod delivery;
pub mod drone3d;
pub mod graphics;
pub mod layout;
pub mod motion;
pub mod procedural;
pub mod shaders;
pub mod transitions;
pub mod typography;

/// Fast, deterministic, zero-allocation 64-bit `SplitMix64` PRNG for seeded procedural effects and SFX variation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    #[inline]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform `f32` in `[0.0, 1.0)`.
    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        let bits = (self.next_u64() >> 40) as u32;
        (bits as f32) / ((1u32 << 24) as f32)
    }

    /// Uniform `f32` in `[min, max]` (handles reversed bounds safely).
    #[inline]
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        lo + (hi - lo) * self.next_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::SplitMix64;

    #[test]
    fn splitmix64_is_deterministic_and_bounded() {
        let mut a = SplitMix64::new(12345);
        let mut b = SplitMix64::new(12345);
        for _ in 0..64 {
            assert_eq!(a.next_u64(), b.next_u64());
            let v = a.range_f32(-2.0, 2.0);
            let w = b.range_f32(-2.0, 2.0);
            assert_eq!(v, w);
            assert!((-2.0..=2.0).contains(&v));
        }
    }
}
