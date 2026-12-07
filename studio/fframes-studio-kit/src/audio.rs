//! Studio audio stem architecture, ITU-R BS.1770 loudness standards, vocal signal chains,
//! music vocal-pocket carving, and deterministic seeded SFX variation built on `fframes::AudioTrack`.

use crate::SplitMix64;
use fframes::{AudioMixOptions, AudioTrack, Compressor, Ducking, FadeCurve, LimiterOptions};

/// Broadcast & streaming ITU-R BS.1770 loudness standards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LoudnessStandard {
    /// Netflix dialog-gated `-27 LKFS` / `-2.0 dBTP`.
    Netflix,
    /// US ATSC A/85 `-24 LKFS` / `-2.0 dBTP`.
    AtscA85,
    /// European EBU R128 `-23 LUFS` / `-1.0 dBTP`.
    EbuR128,
    /// `YouTube` / Social `-14 LUFS` / `-1.0 dBTP`.
    SocialYoutube,
    /// Custom calibrated brand/platform loudness target.
    Custom { target_lufs: f32, true_peak_db: f32 },
}

impl LoudnessStandard {
    #[inline]
    pub const fn target_lufs(self) -> f32 {
        match self {
            Self::Netflix => -27.0,
            Self::AtscA85 => -24.0,
            Self::EbuR128 => -23.0,
            Self::SocialYoutube => -14.0,
            Self::Custom { target_lufs, .. } => target_lufs,
        }
    }

    #[inline]
    pub const fn true_peak_db(self) -> f32 {
        match self {
            Self::Netflix | Self::AtscA85 => -2.0,
            Self::EbuR128 | Self::SocialYoutube => -1.0,
            Self::Custom { true_peak_db, .. } => true_peak_db,
        }
    }
}

/// Canonical studio stem roles for dialogue, music, SFX, and ambience/M&E routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StemKind {
    Dialogue,
    Music,
    Sfx,
    Ambience,
}

/// Applies a broadcast vocal signal chain (`80 Hz` HPF -> `250 Hz` mud dip -> `3 kHz` presence ->
/// `3:1` soft-knee compressor -> target LUFS normalization + voice ducking marker).
pub fn apply_vocal_chain(track: AudioTrack<'_>, standard: LoudnessStandard) -> AudioTrack<'_> {
    let target = standard.target_lufs().clamp(-36.0, -6.0);
    track
        .voice()
        .highpass(80.0)
        .peak(250.0, -2.5, 1.4)
        .peak(3200.0, 2.0, 1.2)
        .compress(Compressor {
            threshold_db: -20.0,
            ratio: 3.0,
            attack: 0.008,
            release: 0.14,
            knee_db: 6.0,
            makeup_db: 1.5,
        })
        .normalize_lufs(target)
}

/// Carves the `1–4 kHz` vocal presence pocket on a music bed and configures timeline ducking under voice.
pub fn apply_music_bed_carve(track: AudioTrack<'_>, duck_depth_db: f32) -> AudioTrack<'_> {
    let depth = duck_depth_db.clamp(-30.0, -2.0);
    track
        .peak(2200.0, -3.5, 0.9)
        .fade_curve(FadeCurve::EqualPower)
        .duck(Ducking {
            depth_db: depth,
            attack: 0.08,
            hold: 0.18,
            release: 0.28,
            merge_gap: 0.55,
        })
}

/// Builds master bus [`AudioMixOptions`] matching a [`LoudnessStandard`]'s true-peak ceiling.
pub fn master_mix_options_for(standard: LoudnessStandard) -> AudioMixOptions {
    let ceiling = standard.true_peak_db().clamp(-6.0, -0.1);
    AudioMixOptions {
        master_gain_db: 0.0,
        limiter: Some(LimiterOptions {
            ceiling_db: ceiling,
            lookahead_ms: 5.0,
            release_ms: 80.0,
        }),
        declick: true,
    }
}

/// Recommended micro-crossfade duration (seconds) clamped to `[0.005, 0.015]` (5–15 ms) to prevent edit clicks.
#[inline]
pub fn micro_crossfade_s(requested_s: f32) -> f32 {
    requested_s.clamp(0.005, 0.015)
}

/// Seeded randomized SFX pitch/rate and gain variation to eliminate repetitive "machine-gun" hits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SfxVariant {
    pub gain_db: f32,
    pub rate: f32,
}

impl SfxVariant {
    /// Generates deterministic bounded `gain_db` and playback `rate` (clamped safely to `0.05..=20.0`).
    pub fn seeded(seed: u64, gain_jitter_db: f32, pitch_jitter_pct: f32) -> Self {
        let mut rng = SplitMix64::new(seed);
        let g = gain_jitter_db.abs().clamp(0.0, 12.0);
        let p = pitch_jitter_pct.abs().clamp(0.0, 0.5);
        let gain_db = rng.range_f32(-g, g);
        let rate = (1.0 + rng.range_f32(-p, p)).clamp(0.05, 20.0);
        Self { gain_db, rate }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_profiles_and_sfx_jitter_stay_within_studio_bounds() {
        assert_eq!(LoudnessStandard::Netflix.target_lufs(), -27.0);
        assert_eq!(LoudnessStandard::EbuR128.true_peak_db(), -1.0);
        let mix = master_mix_options_for(LoudnessStandard::AtscA85);
        assert_eq!(mix.limiter.unwrap().ceiling_db, -2.0);
        assert!((micro_crossfade_s(0.001) - 0.005).abs() < 1e-6);
        assert!((micro_crossfade_s(0.5) - 0.015).abs() < 1e-6);

        let v = SfxVariant::seeded(99, 2.0, 0.05);
        assert!(v.gain_db.abs() <= 2.0 && v.rate >= 0.95 && v.rate <= 1.05);
        let extreme = SfxVariant::seeded(u64::MAX, 100.0, 10.0);
        assert!(extreme.rate >= 0.05 && extreme.rate <= 20.0);
    }
}
