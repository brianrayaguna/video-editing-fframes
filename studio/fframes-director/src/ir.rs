//! Canonical addressable Timeline IR bridging narrative beats, continuous camera rigs, and split audio edits.

use crate::rational_time::TimeRange;
use crate::runtime::CompiledTimeline;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoryCharge {
    Positive,
    Negative,
    Neutral,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NarrativeValueShift {
    pub story_value: String,
    pub start_charge: StoryCharge,
    pub end_charge: StoryCharge,
    pub turning_point_s: f64,
    pub information_gap: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpineAct {
    pub id: String,
    pub range: TimeRange,
    pub world: String,
    pub value_shift: NarrativeValueShift,
    pub transition_out: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditorialBeat {
    pub id: String,
    pub act_id: String,
    pub range: TimeRange,
    pub world: String,
    pub camera_regime: String,
    pub pattern_interrupt_kind: String,
    pub visual_anticipation_lead_f: i32,
    pub audio_prelap_f: i32,
    pub focal_labels_max: u8,
    pub narration_anchor_word: Option<String>,
    pub transition_out: String,
    #[serde(default)]
    pub frozen: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CadenceLimits {
    pub min_interval_s: f64,
    pub max_interval_s: f64,
    pub max_focal_labels: u8,
    pub min_audio_prelap_f: i32,
    pub max_audio_prelap_f: i32,
    pub min_visual_lead_f: i32,
    pub max_visual_lead_f: i32,
}

impl Default for CadenceLimits {
    fn default() -> Self {
        Self {
            min_interval_s: 1.2,
            max_interval_s: 3.0,
            max_focal_labels: 3,
            min_audio_prelap_f: -12,
            max_audio_prelap_f: 0,
            min_visual_lead_f: -8,
            max_visual_lead_f: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DirectorTimeline {
    pub episode_id: String,
    pub brand: String,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    pub acts: Vec<SpineAct>,
    pub beats: Vec<EditorialBeat>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Error)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IrValidationError {
    #[error("timeline fps/dimensions must be > 0")]
    InvalidCanvas,
    #[error("timeline must define at least one act")]
    EmptyActs,
    #[error("'{owner_id}' has invalid rational time (rate == 0 or negative start)")]
    InvalidRationalTime { owner_id: String },
    #[error("act '{act_id}' has zero or negative duration")]
    NonPositiveActDuration { act_id: String },
    #[error("act '{act_id}' is a narrative nonevent (start_charge == end_charge)")]
    NarrativeNonevent { act_id: String },
    #[error("act '{act_id}' starts at frame {actual_start} instead of expected {expected_start}")]
    ActBoundaryGap {
        act_id: String,
        expected_start: usize,
        actual_start: usize,
    },
    #[error("act '{act_id}' overlaps previous act '{prev_act_id}'")]
    ActOverlap { prev_act_id: String, act_id: String },
    #[error("beat '{beat_id}' overlaps previous beat '{prev_beat_id}'")]
    BeatOverlap {
        prev_beat_id: String,
        beat_id: String,
    },
    #[error("beat '{beat_id}' references unknown act '{act_id}'")]
    UnknownActReference { beat_id: String, act_id: String },
    #[error("beat '{beat_id}' has zero or negative duration")]
    NonPositiveBeatDuration { beat_id: String },
    #[error("beat '{beat_id}' exceeds focal_labels_max ({actual} > {limit})")]
    FocalLabelOverload {
        beat_id: String,
        actual: u8,
        limit: u8,
    },
    #[error("beat '{beat_id}' audio_prelap_f={actual} outside [{min}, {max}]")]
    InvalidAudioPrelap {
        beat_id: String,
        actual: i32,
        min: i32,
        max: i32,
    },
    #[error("beat '{beat_id}' visual_anticipation_lead_f={actual} outside [{min}, {max}]")]
    InvalidVisualLead {
        beat_id: String,
        actual: i32,
        min: i32,
        max: i32,
    },
    #[error("pattern interrupt drought of {gap_s:.2}s ending at beat '{beat_id}' exceeds {max_s:.2}s")]
    PatternInterruptDrought {
        beat_id: String,
        gap_s: f64,
        max_s: f64,
    },
}

fn rescaled_span(range: TimeRange, fps: u32) -> (usize, usize) {
    let start = range
        .start
        .rescaled_to(fps)
        .unwrap_or(range.start)
        .to_frame_round();
    let end = range
        .end_exclusive()
        .rescaled_to(fps)
        .unwrap_or_else(|_| range.end_exclusive())
        .to_frame_ceil();
    (start, end)
}

impl DirectorTimeline {
    pub fn validate(&self) -> Result<(), Vec<IrValidationError>> {
        self.validate_with_limits(CadenceLimits::default())
    }

    pub fn validate_with_limits(&self, limits: CadenceLimits) -> Result<(), Vec<IrValidationError>> {
        let mut errors = Vec::new();
        if self.fps == 0 || self.width == 0 || self.height == 0 {
            errors.push(IrValidationError::InvalidCanvas);
            return Err(errors);
        }
        if self.acts.is_empty() {
            errors.push(IrValidationError::EmptyActs);
            return Err(errors);
        }

        let mut act_ids = HashSet::with_capacity(self.acts.len());
        let mut expected_start = 0usize;
        let mut prev_act_id: Option<&str> = None;

        for act in &self.acts {
            act_ids.insert(act.id.as_str());
            if act.value_shift.start_charge == act.value_shift.end_charge {
                errors.push(IrValidationError::NarrativeNonevent {
                    act_id: act.id.clone(),
                });
            }
            if act.range.start.rate == 0
                || act.range.duration.rate == 0
                || act.range.start.value < 0
            {
                errors.push(IrValidationError::InvalidRationalTime {
                    owner_id: act.id.clone(),
                });
                continue;
            }

            let (start, end) = rescaled_span(act.range, self.fps);
            if act.range.duration.value <= 0 || end <= start {
                errors.push(IrValidationError::NonPositiveActDuration {
                    act_id: act.id.clone(),
                });
                continue;
            }
            if start < expected_start {
                errors.push(IrValidationError::ActOverlap {
                    prev_act_id: prev_act_id.unwrap_or("").to_string(),
                    act_id: act.id.clone(),
                });
            } else if start > expected_start {
                errors.push(IrValidationError::ActBoundaryGap {
                    act_id: act.id.clone(),
                    expected_start,
                    actual_start: start,
                });
            }
            expected_start = expected_start.max(end);
            prev_act_id = Some(act.id.as_str());
        }

        let total_s = expected_start as f64 / f64::from(self.fps);
        let mut sorted_beats: Vec<(&EditorialBeat, usize, usize)> = self
            .beats
            .iter()
            .map(|b| {
                let (s, e) = rescaled_span(b.range, self.fps);
                (b, s, e)
            })
            .collect();
        sorted_beats.sort_by_key(|&(_, s, e)| (s, e));

        let mut last_interrupt_s = 0.0_f64;
        let mut prev_beat_end = 0usize;
        let mut prev_beat_id: Option<&str> = None;
        for &(beat, start, end) in &sorted_beats {
            if !act_ids.contains(beat.act_id.as_str()) {
                errors.push(IrValidationError::UnknownActReference {
                    beat_id: beat.id.clone(),
                    act_id: beat.act_id.clone(),
                });
            }
            if beat.range.start.rate == 0
                || beat.range.duration.rate == 0
                || beat.range.start.value < 0
            {
                errors.push(IrValidationError::InvalidRationalTime {
                    owner_id: beat.id.clone(),
                });
                continue;
            }
            if beat.range.duration.value <= 0 || end <= start {
                errors.push(IrValidationError::NonPositiveBeatDuration {
                    beat_id: beat.id.clone(),
                });
            } else {
                if let Some(prev_id) = prev_beat_id
                    && start < prev_beat_end
                {
                    errors.push(IrValidationError::BeatOverlap {
                        prev_beat_id: prev_id.to_string(),
                        beat_id: beat.id.clone(),
                    });
                }
                prev_beat_end = prev_beat_end.max(end);
                prev_beat_id = Some(beat.id.as_str());
            }
            if beat.focal_labels_max > limits.max_focal_labels {
                errors.push(IrValidationError::FocalLabelOverload {
                    beat_id: beat.id.clone(),
                    actual: beat.focal_labels_max,
                    limit: limits.max_focal_labels,
                });
            }
            if beat.audio_prelap_f < limits.min_audio_prelap_f
                || beat.audio_prelap_f > limits.max_audio_prelap_f
            {
                errors.push(IrValidationError::InvalidAudioPrelap {
                    beat_id: beat.id.clone(),
                    actual: beat.audio_prelap_f,
                    min: limits.min_audio_prelap_f,
                    max: limits.max_audio_prelap_f,
                });
            }
            if beat.visual_anticipation_lead_f < limits.min_visual_lead_f
                || beat.visual_anticipation_lead_f > limits.max_visual_lead_f
            {
                errors.push(IrValidationError::InvalidVisualLead {
                    beat_id: beat.id.clone(),
                    actual: beat.visual_anticipation_lead_f,
                    min: limits.min_visual_lead_f,
                    max: limits.max_visual_lead_f,
                });
            }

            let start_s = start as f64 / f64::from(self.fps);
            let kind = beat.pattern_interrupt_kind.trim();
            if !kind.is_empty() && kind != "none" {
                let gap = start_s - last_interrupt_s;
                if gap > limits.max_interval_s + 1e-6 {
                    errors.push(IrValidationError::PatternInterruptDrought {
                        beat_id: beat.id.clone(),
                        gap_s: gap,
                        max_s: limits.max_interval_s,
                    });
                }
                last_interrupt_s = start_s;
            }
        }

        if let Some(&(last_beat, _, _)) = sorted_beats.last() {
            let tail_gap = total_s - last_interrupt_s;
            if tail_gap > limits.max_interval_s + 1e-6 {
                errors.push(IrValidationError::PatternInterruptDrought {
                    beat_id: last_beat.id.clone(),
                    gap_s: tail_gap,
                    max_s: limits.max_interval_s,
                });
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    pub fn compile(&self) -> Result<CompiledTimeline, Vec<IrValidationError>> {
        CompiledTimeline::from_timeline(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rational_time::RationalTime;

    fn sample_valid_timeline() -> DirectorTimeline {
        let rt = |v| RationalTime::new(v, 30).unwrap();
        DirectorTimeline {
            episode_id: "geoverum-ep000-sample".to_string(),
            brand: "geoverum".to_string(),
            fps: 30,
            width: 1080,
            height: 1920,
            acts: vec![
                SpineAct {
                    id: "act1".to_string(),
                    range: TimeRange { start: rt(0), duration: rt(60) },
                    world: "satellite".to_string(),
                    value_shift: NarrativeValueShift {
                        story_value: "ignorance_to_insight".to_string(),
                        start_charge: StoryCharge::Negative,
                        end_charge: StoryCharge::Positive,
                        turning_point_s: 1.5,
                        information_gap: "Why do planes bend north?".to_string(),
                    },
                    transition_out: "camera_swoosh".to_string(),
                },
                SpineAct {
                    id: "act2".to_string(),
                    range: TimeRange { start: rt(60), duration: rt(60) },
                    world: "globe_3d".to_string(),
                    value_shift: NarrativeValueShift {
                        story_value: "illusion_to_truth".to_string(),
                        start_charge: StoryCharge::Positive,
                        end_charge: StoryCharge::Negative,
                        turning_point_s: 3.2,
                        information_gap: "Mercator hides the straight geodesic".to_string(),
                    },
                    transition_out: "none".to_string(),
                },
            ],
            beats: vec![
                EditorialBeat {
                    id: "b1".to_string(),
                    act_id: "act1".to_string(),
                    range: TimeRange { start: rt(0), duration: rt(60) },
                    world: "satellite".to_string(),
                    camera_regime: "hold_micro_creep".to_string(),
                    pattern_interrupt_kind: "camera_swoosh".to_string(),
                    visual_anticipation_lead_f: -3,
                    audio_prelap_f: -3,
                    focal_labels_max: 2,
                    narration_anchor_word: Some("planes".to_string()),
                    transition_out: "camera_swoosh".to_string(),
                    frozen: false,
                },
                EditorialBeat {
                    id: "b2".to_string(),
                    act_id: "act2".to_string(),
                    range: TimeRange { start: rt(60), duration: rt(60) },
                    world: "globe_3d".to_string(),
                    camera_regime: "slow_drift".to_string(),
                    pattern_interrupt_kind: "color_world_shift".to_string(),
                    visual_anticipation_lead_f: -3,
                    audio_prelap_f: -4,
                    focal_labels_max: 3,
                    narration_anchor_word: Some("globe".to_string()),
                    transition_out: "none".to_string(),
                    frozen: false,
                },
            ],
        }
    }

    #[test]
    fn validate_accepts_valid_timeline_and_rejects_mckee_nonevent_act() {
        let mut tl = sample_valid_timeline();
        assert_eq!(tl.validate(), Ok(()));

        tl.acts[0].value_shift.end_charge = StoryCharge::Negative;
        let errs = tl.validate().unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::NarrativeNonevent { act_id } if act_id == "act1")));
    }

    #[test]
    fn validate_rejects_act_gaps_and_overlaps() {
        let mut gap_tl = sample_valid_timeline();
        gap_tl.acts[1].range.start = RationalTime::new(75, 30).unwrap();
        let errs = gap_tl.validate().unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::ActBoundaryGap { act_id, .. } if act_id == "act2")));

        let mut ov_tl = sample_valid_timeline();
        ov_tl.acts[1].range.start = RationalTime::new(50, 30).unwrap();
        let errs = ov_tl.validate().unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::ActOverlap { act_id, .. } if act_id == "act2")));
    }

    #[test]
    fn validate_rejects_focal_label_overload_and_invalid_prelap() {
        let mut tl = sample_valid_timeline();
        tl.beats[0].focal_labels_max = 4;
        tl.beats[1].audio_prelap_f = 2;
        let errs = tl.validate().unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::FocalLabelOverload { beat_id, .. } if beat_id == "b1")));
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::InvalidAudioPrelap { beat_id, .. } if beat_id == "b2")));
    }

    #[test]
    fn validate_checks_pattern_interrupt_cadence_and_drought() {
        let mut tl = sample_valid_timeline();
        tl.acts[0].range.duration = RationalTime::new(120, 30).unwrap();
        tl.acts[1].range.start = RationalTime::new(120, 30).unwrap();
        tl.beats[0].range.duration = RationalTime::new(120, 30).unwrap();
        tl.beats[0].pattern_interrupt_kind = "none".to_string();
        tl.beats[1].range.start = RationalTime::new(120, 30).unwrap();
        let errs = tl.validate().unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::PatternInterruptDrought { .. })));
    }

    #[test]
    fn validate_rejects_zero_rate_json_and_overlapping_beats() {
        let mut zero_rate = sample_valid_timeline();
        zero_rate.acts[0].range.start.rate = 0;
        let errs = zero_rate.validate().unwrap_err();
        assert!(
            errs.iter().any(|e| matches!(e, IrValidationError::InvalidRationalTime { owner_id } if owner_id == "act1")),
            "expected InvalidRationalTime, got: {errs:?}"
        );

        let mut overlap = sample_valid_timeline();
        overlap.beats[0].range.duration = RationalTime::new(100, 30).unwrap();
        overlap.beats[1].range.start = RationalTime::new(10, 30).unwrap();
        overlap.beats[1].range.duration = RationalTime::new(40, 30).unwrap();
        let errs = overlap.validate().unwrap_err();
        assert!(
            errs.iter().any(|e| matches!(e, IrValidationError::BeatOverlap { beat_id, .. } if beat_id == "b2")),
            "expected BeatOverlap, got: {errs:?}"
        );
    }
}
