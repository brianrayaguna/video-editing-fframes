//! Deterministic audio-reactive feature loader consuming JSON produced by `studio/pipeline/audio_features.py`.

use serde::{Deserialize, Serialize};

/// 4-band frequency selector matching `audio_features.py`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreqBand {
    Sub,
    Low,
    Mid,
    High,
}

/// Single-frame precomputed acoustic energy snapshot normalized to `[0.0, 1.0]`.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct AudioFrameFeatures {
    pub rms: f32,
    pub sub: f32,
    pub low: f32,
    pub mid: f32,
    pub high: f32,
}

/// Precomputed per-frame audio-reactive feature track (zero runtime audio decoding in `render_frame`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioReactiveTrack {
    pub fps: u32,
    #[serde(default)]
    pub onset_frames: Vec<usize>,
    #[serde(default)]
    pub estimated_bpm: Option<f32>,
    #[serde(default)]
    pub frames: Vec<AudioFrameFeatures>,
}

impl AudioReactiveTrack {
    pub fn from_json_str(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }

    /// Returns normalized RMS amplitude at `frame` (clamps out-of-bounds tail to `0.0`).
    #[inline]
    pub fn envelope_at(&self, frame: usize) -> f32 {
        self.frames
            .get(frame)
            .map_or(0.0, |f| f.rms.clamp(0.0, 1.0))
    }

    /// Returns normalized FFT band energy at `frame` (clamps out-of-bounds tail to `0.0`).
    #[inline]
    pub fn band_at(&self, frame: usize, band: FreqBand) -> f32 {
        self.frames.get(frame).map_or(0.0, |f| {
            let v = match band {
                FreqBand::Sub => f.sub,
                FreqBand::Low => f.low,
                FreqBand::Mid => f.mid,
                FreqBand::High => f.high,
            };
            v.clamp(0.0, 1.0)
        })
    }

    /// Returns `true` when any detected onset lies within `±window_f` frames of `frame`.
    pub fn is_onset_near(&self, frame: usize, window_f: usize) -> bool {
        self.onset_frames
            .iter()
            .any(|&o| o.abs_diff(frame) <= window_f)
    }

    /// Centered moving-average RMS energy over `±half_window` frames for smooth visual driving.
    pub fn smoothed_energy(&self, frame: usize, half_window: usize) -> f32 {
        if self.frames.is_empty() {
            return 0.0;
        }
        let start = frame.saturating_sub(half_window);
        let end = frame.saturating_add(half_window).min(self.frames.len() - 1);
        if start > end {
            return 0.0;
        }
        let mut sum = 0.0_f32;
        let mut n = 0usize;
        for f in start..=end {
            sum += self.envelope_at(f);
            n += 1;
        }
        if n == 0 { 0.0 } else { sum / (n as f32) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_reactive_track_clamps_out_of_bounds_safely() {
        let raw = r#"{"fps":30,"onset_frames":[1],"frames":[{"rms":0.1,"sub":0.2,"low":0.3,"mid":0.4,"high":0.5},{"rms":0.9,"sub":0.8,"low":0.7,"mid":0.6,"high":0.5}]}"#;
        let track = AudioReactiveTrack::from_json_str(raw).unwrap();
        assert!((track.envelope_at(1) - 0.9).abs() < 1e-6);
        assert_eq!(track.envelope_at(999), 0.0);
        assert!((track.band_at(1, FreqBand::Sub) - 0.8).abs() < 1e-6);
        assert!(track.is_onset_near(2, 1));
        assert!(!track.is_onset_near(10, 1));
        assert!((track.smoothed_energy(0, 1) - 0.5).abs() < 1e-5);
    }
}
