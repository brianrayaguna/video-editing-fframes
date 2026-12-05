//! OTIO-compatible exact rational time primitives preventing frame-rate drift.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RationalTimeError {
    #[error("rational time rate must be > 0")]
    ZeroRate,
    #[error("non-finite seconds value: {0}")]
    NonFiniteSeconds(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RationalTime {
    pub value: i64,
    pub rate: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: RationalTime,
    pub duration: RationalTime,
}

impl RationalTime {
    pub fn new(value: i64, rate: u32) -> Result<Self, RationalTimeError> {
        if rate == 0 {
            return Err(RationalTimeError::ZeroRate);
        }
        Ok(Self { value, rate })
    }

    pub fn from_seconds(sec: f64, rate: u32) -> Result<Self, RationalTimeError> {
        if rate == 0 {
            return Err(RationalTimeError::ZeroRate);
        }
        if !sec.is_finite() {
            return Err(RationalTimeError::NonFiniteSeconds(sec.to_string()));
        }
        let value = (sec * f64::from(rate)).round() as i64;
        Ok(Self { value, rate })
    }

    pub fn to_seconds(self) -> f64 {
        if self.rate == 0 {
            return 0.0;
        }
        self.value as f64 / f64::from(self.rate)
    }

    pub fn to_frame_ceil(self) -> usize {
        self.value.max(0) as usize
    }

    pub fn to_frame_round(self) -> usize {
        self.value.max(0) as usize
    }

    pub fn rescaled_to(self, target_rate: u32) -> Result<Self, RationalTimeError> {
        if self.rate == 0 || target_rate == 0 {
            return Err(RationalTimeError::ZeroRate);
        }
        if self.rate == target_rate {
            return Ok(self);
        }
        let num = i128::from(self.value) * i128::from(target_rate);
        let den = i128::from(self.rate);
        let rounded = if num >= 0 {
            (num + den / 2) / den
        } else {
            (num - den / 2) / den
        };
        Ok(Self {
            value: rounded.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64,
            rate: target_rate,
        })
    }

    pub fn offset_frames(self, delta_frames: i64) -> Self {
        Self {
            value: self.value.saturating_add(delta_frames),
            rate: self.rate,
        }
    }
}

impl TimeRange {
    pub fn end_exclusive(self) -> RationalTime {
        let dur_in_start_rate = if self.duration.rate == self.start.rate || self.start.rate == 0 {
            self.duration.value
        } else {
            self.duration
                .rescaled_to(self.start.rate)
                .map_or(self.duration.value, |r| r.value)
        };
        RationalTime {
            value: self.start.value.saturating_add(dur_in_start_rate),
            rate: self.start.rate,
        }
    }

    pub fn frame_span(self) -> (usize, usize) {
        let start = self.start.to_frame_round();
        let end = self.end_exclusive().to_frame_ceil().max(start);
        (start, end)
    }

    pub fn overlaps(self, other: TimeRange) -> bool {
        if self.start.rate == 0 || other.start.rate == 0 {
            return false;
        }
        let a0 = i128::from(self.start.value);
        let a1 = i128::from(self.end_exclusive().value);
        let b0 = i128::from(other.start.value);
        let b1 = i128::from(other.end_exclusive().value);
        if a1 <= a0 || b1 <= b0 {
            return false;
        }
        let ra = i128::from(self.start.rate);
        let rb = i128::from(other.start.rate);
        a0 * rb < b1 * ra && b0 * ra < a1 * rb
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rational_time_rejects_zero_rate_and_preserves_exact_frame_math() {
        assert!(RationalTime::new(10, 0).is_err());
        assert!(RationalTime::from_seconds(f64::NAN, 30).is_err());
        assert!(RationalTime::from_seconds(1.0, 0).is_err());
        let t = RationalTime::from_seconds(1.5, 30).unwrap();
        assert_eq!(t, RationalTime { value: 45, rate: 30 });
        assert!((t.to_seconds() - 1.5).abs() < 1e-9);
        assert_eq!(t.to_frame_round(), 45);
        assert_eq!(t.to_frame_ceil(), 45);
        assert_eq!(t.offset_frames(-50).to_frame_round(), 0);
        assert_eq!(t.offset_frames(-50).to_frame_ceil(), 0);
        assert_eq!(t.rescaled_to(60).unwrap(), RationalTime { value: 90, rate: 60 });
        assert!(t.rescaled_to(0).is_err());
    }

    #[test]
    fn time_range_computes_half_open_span_and_overlap_accurately() {
        let a = TimeRange {
            start: RationalTime::new(0, 30).unwrap(),
            duration: RationalTime::new(60, 30).unwrap(),
        };
        let b = TimeRange {
            start: RationalTime::new(60, 30).unwrap(),
            duration: RationalTime::new(60, 30).unwrap(),
        };
        let c = TimeRange {
            start: RationalTime::new(59, 30).unwrap(),
            duration: RationalTime::new(30, 30).unwrap(),
        };
        let d_60fps = TimeRange {
            start: RationalTime::new(120, 60).unwrap(),
            duration: RationalTime::new(60, 60).unwrap(),
        };
        assert_eq!(a.end_exclusive(), RationalTime { value: 60, rate: 30 });
        assert_eq!(a.frame_span(), (0, 60));
        assert!(!a.overlaps(b));
        assert!(a.overlaps(c));
        assert!(!a.overlaps(d_60fps));
    }
}
