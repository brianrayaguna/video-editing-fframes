//! Canonical addressable Timeline IR bridging narrative beats, continuous camera rigs, and split audio edits.

use crate::rational_time::TimeRange;
use crate::runtime::CompiledTimeline;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{HashMap, HashSet};
use thiserror::Error;

/// Canonical brand identifier for unbranded Episodes using Studio defaults.
pub const DEFAULT_BRAND: &str = "studio-default";

const NEUTRAL_BRAND_ALIASES: &[&str] = &["studio-default", "studio", "neutral", "none"];

/// Returns `true` when `slug` matches the Studio Brand slug contract (`^[a-z0-9][a-z0-9_-]*$`).
pub fn is_valid_brand_slug(slug: &str) -> bool {
    let mut bytes = slug.bytes();
    match bytes.next() {
        Some(first) if first.is_ascii_lowercase() || first.is_ascii_digit() => {}
        _ => return false,
    }
    bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub(crate) fn default_brand() -> String {
    DEFAULT_BRAND.to_string()
}

pub(crate) fn normalize_brand(raw: Option<&str>) -> String {
    let trimmed = raw.map(str::trim).unwrap_or_default();
    if trimmed.is_empty() {
        return default_brand();
    }
    let lowered = trimmed.to_ascii_lowercase();
    if NEUTRAL_BRAND_ALIASES.contains(&lowered.as_str()) {
        default_brand()
    } else {
        lowered
    }
}

pub(crate) fn deserialize_brand<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    Ok(normalize_brand(raw.as_deref()))
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CausalityLink {
    But,
    Therefore,
    Setup,
    Payoff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutKind {
    Hard,
    Smash,
    GraphicMatch,
    MotionMatch,
    AudioBridge,
    ConceptualMatch,
    JumpIntentional,
    Cutaway,
    CrossCut,
    Invisible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShotSize {
    Ews,
    Ws,
    Ms,
    Cu,
    Ecu,
    Insert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AxisSide {
    Left,
    Right,
    Neutral,
}

/// Optional Walter Murch / spatial-continuity editorial grammar attached to an [`EditorialBeat`].
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct EditGrammar {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut_in: Option<CutKind>,
    #[serde(default)]
    pub audio_postlap_f: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_size: Option<ShotSize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera_angle_deg: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis_side: Option<AxisSide>,
    #[serde(default)]
    pub axis_cross_motivated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eye_trace_xy: Option<(f32, f32)>,
    #[serde(default)]
    pub hold_breath_f: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpineAct {
    pub id: String,
    pub range: TimeRange,
    pub world: String,
    pub value_shift: NarrativeValueShift,
    pub transition_out: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub causality: Option<CausalityLink>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_script_palette: Option<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_grammar: Option<EditGrammar>,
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
    pub require_beats: bool,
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
            require_beats: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DirectorTimeline {
    pub episode_id: String,
    #[serde(default = "default_brand", deserialize_with = "deserialize_brand")]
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
    #[error("duplicate act id '{act_id}'")]
    DuplicateActId { act_id: String },
    #[error("duplicate beat id '{beat_id}'")]
    DuplicateBeatId { beat_id: String },
    #[error("beat '{beat_id}' span [{beat_start}, {beat_end}) exceeds parent act '{act_id}' [{act_start}, {act_end})")]
    BeatOutsideAct {
        beat_id: String,
        act_id: String,
        beat_start: usize,
        beat_end: usize,
        act_start: usize,
        act_end: usize,
    },
    #[error("act '{act_id}' turning_point_s={turning_point_s:.2}s outside [{act_start_s:.2}s, {act_end_s:.2}s]")]
    TurningPointOutOfAct {
        act_id: String,
        turning_point_s: f64,
        act_start_s: f64,
        act_end_s: f64,
    },
    #[error("pattern interrupt interval {gap_s:.2}s at beat '{beat_id}' is shorter than min {min_s:.2}s")]
    PatternInterruptHyperactive {
        beat_id: String,
        gap_s: f64,
        min_s: f64,
    },
    #[error("beat '{beat_id}' crosses 180-degree axis without motivation")]
    UnmotivatedAxisCrossing { beat_id: String },
    #[error("beat '{beat_id}' shifts camera angle by {delta_deg:.1} deg (< 30 deg) without intentional jump cut")]
    AccidentalJumpCut { beat_id: String, delta_deg: f32 },
    #[error("timeline must define at least one beat when require_beats is enabled")]
    EmptyBeats,
    #[error("invalid brand slug '{brand}'; expected ^[a-z0-9][a-z0-9_-]*$")]
    InvalidBrandSlug { brand: String },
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
        if !is_valid_brand_slug(&self.brand) {
            errors.push(IrValidationError::InvalidBrandSlug {
                brand: self.brand.clone(),
            });
        }
        if self.acts.is_empty() {
            errors.push(IrValidationError::EmptyActs);
            return Err(errors);
        }

        let mut act_spans: HashMap<&str, (usize, usize)> = HashMap::with_capacity(self.acts.len());
        let mut expected_start = 0usize;
        let mut prev_act_id: Option<&str> = None;

        for act in &self.acts {
            if act_spans.contains_key(act.id.as_str()) {
                errors.push(IrValidationError::DuplicateActId {
                    act_id: act.id.clone(),
                });
            }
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
            act_spans.entry(act.id.as_str()).or_insert((start, end));

            let act_start_s = start as f64 / f64::from(self.fps);
            let act_end_s = end as f64 / f64::from(self.fps);
            if act.value_shift.turning_point_s < act_start_s - 1e-6
                || act.value_shift.turning_point_s > act_end_s + 1e-6
            {
                errors.push(IrValidationError::TurningPointOutOfAct {
                    act_id: act.id.clone(),
                    turning_point_s: act.value_shift.turning_point_s,
                    act_start_s,
                    act_end_s,
                });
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

        if limits.require_beats && self.beats.is_empty() {
            errors.push(IrValidationError::EmptyBeats);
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

        let mut seen_beat_ids = HashSet::with_capacity(self.beats.len());
        let mut last_interrupt_s = 0.0_f64;
        let mut prev_interrupt_s: Option<f64> = None;
        let mut prev_beat_end = 0usize;
        let mut prev_beat_id: Option<&str> = None;
        let mut prev_beat_ref: Option<&EditorialBeat> = None;

        for &(beat, start, end) in &sorted_beats {
            if !seen_beat_ids.insert(beat.id.as_str()) {
                errors.push(IrValidationError::DuplicateBeatId {
                    beat_id: beat.id.clone(),
                });
            }
            if let Some(&(act_start, act_end)) = act_spans.get(beat.act_id.as_str()) {
                if beat.range.start.rate > 0
                    && beat.range.duration.rate > 0
                    && beat.range.start.value >= 0
                    && beat.range.duration.value > 0
                    && (start < act_start || end > act_end)
                {
                    errors.push(IrValidationError::BeatOutsideAct {
                        beat_id: beat.id.clone(),
                        act_id: beat.act_id.clone(),
                        beat_start: start,
                        beat_end: end,
                        act_start,
                        act_end,
                    });
                }
            } else {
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

            if let (Some(prev), Some(curr_g)) = (prev_beat_ref, &beat.edit_grammar)
                && prev.world == beat.world
                && let Some(prev_g) = &prev.edit_grammar
            {
                if let (Some(a_side), Some(b_side)) = (prev_g.axis_side, curr_g.axis_side)
                    && matches!(
                        (a_side, b_side),
                        (AxisSide::Left, AxisSide::Right) | (AxisSide::Right, AxisSide::Left)
                    )
                    && !curr_g.axis_cross_motivated
                {
                    errors.push(IrValidationError::UnmotivatedAxisCrossing {
                        beat_id: beat.id.clone(),
                    });
                }
                if let (Some(a_deg), Some(b_deg)) = (prev_g.camera_angle_deg, curr_g.camera_angle_deg) {
                    let delta = ((b_deg - a_deg + 180.0).rem_euclid(360.0) - 180.0).abs();
                    let same_shot_size = prev_g.shot_size.is_none()
                        || curr_g.shot_size.is_none()
                        || prev_g.shot_size == curr_g.shot_size;
                    let intentional = matches!(
                        curr_g.cut_in,
                        Some(CutKind::JumpIntentional | CutKind::Cutaway | CutKind::CrossCut)
                    );
                    if same_shot_size && !intentional && delta < 30.0 {
                        errors.push(IrValidationError::AccidentalJumpCut {
                            beat_id: beat.id.clone(),
                            delta_deg: delta,
                        });
                    }
                }
            }
            prev_beat_ref = Some(beat);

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
                if let Some(prev_s) = prev_interrupt_s {
                    let interval = start_s - prev_s;
                    if limits.min_interval_s > 0.0 && interval < limits.min_interval_s - 1e-6 {
                        errors.push(IrValidationError::PatternInterruptHyperactive {
                            beat_id: beat.id.clone(),
                            gap_s: interval,
                            min_s: limits.min_interval_s,
                        });
                    }
                }
                last_interrupt_s = start_s;
                prev_interrupt_s = Some(start_s);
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

    pub fn compile_with_limits(
        &self,
        limits: CadenceLimits,
    ) -> Result<CompiledTimeline, Vec<IrValidationError>> {
        CompiledTimeline::from_timeline_with_limits(self, limits)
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
                    causality: None,
                    color_script_palette: None,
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
                    causality: None,
                    color_script_palette: None,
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
                    edit_grammar: None,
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
                    edit_grammar: None,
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

    #[test]
    fn enforces_min_interval_duplicate_ids_beat_bounds_and_axis_rules() {
        let mut dup = sample_valid_timeline();
        dup.acts[1].id = "act1".to_string();
        dup.beats[1].id = "b1".to_string();
        let errs = dup.validate().unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::DuplicateActId { act_id } if act_id == "act1")));
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::DuplicateBeatId { beat_id } if beat_id == "b1")));

        let mut oob = sample_valid_timeline();
        oob.beats[0].range.duration = RationalTime::new(61, 30).unwrap();
        oob.beats[1].range.start = RationalTime::new(61, 30).unwrap();
        oob.beats[1].range.duration = RationalTime::new(59, 30).unwrap();
        oob.acts[0].value_shift.turning_point_s = 2.5;
        let errs = oob.validate().unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::BeatOutsideAct { beat_id, .. } if beat_id == "b1")));
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::TurningPointOutOfAct { act_id, .. } if act_id == "act1")));

        let mut hyper = sample_valid_timeline();
        hyper.beats[0].range.duration = RationalTime::new(12, 30).unwrap();
        hyper.beats.insert(1, EditorialBeat {
            id: "b1b".to_string(),
            act_id: "act1".to_string(),
            range: TimeRange { start: RationalTime::new(12, 30).unwrap(), duration: RationalTime::new(48, 30).unwrap() },
            world: "satellite".to_string(),
            camera_regime: "hold".to_string(),
            pattern_interrupt_kind: "hard_cut".to_string(),
            visual_anticipation_lead_f: -3,
            audio_prelap_f: -3,
            focal_labels_max: 1,
            narration_anchor_word: None,
            transition_out: "none".to_string(),
            frozen: false,
            edit_grammar: Some(EditGrammar {
                cut_in: Some(CutKind::Hard),
                audio_postlap_f: 0,
                shot_size: Some(ShotSize::Ms),
                camera_angle_deg: Some(15.0),
                axis_side: Some(AxisSide::Right),
                axis_cross_motivated: false,
                eye_trace_xy: Some((0.5, 0.5)),
                hold_breath_f: 6,
                energy: Some(0.6),
            }),
        });
        hyper.beats[0].edit_grammar = Some(EditGrammar {
            cut_in: None,
            audio_postlap_f: 0,
            shot_size: Some(ShotSize::Ms),
            camera_angle_deg: Some(5.0),
            axis_side: Some(AxisSide::Left),
            axis_cross_motivated: false,
            eye_trace_xy: Some((0.5, 0.5)),
            hold_breath_f: 6,
            energy: Some(0.4),
        });
        let errs = hyper.validate().unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::PatternInterruptHyperactive { beat_id, .. } if beat_id == "b1b")));
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::UnmotivatedAxisCrossing { beat_id, .. } if beat_id == "b1b")));
        assert!(errs.iter().any(|e| matches!(e, IrValidationError::AccidentalJumpCut { beat_id, .. } if beat_id == "b1b")));
    }

    #[test]
    fn v1_ir_json_deserializes_with_default_grammar_and_custom_limits() {
        let v1_json = r#"{"episode_id":"ep1","brand":"studio","fps":30,"width":1920,"height":1080,"acts":[{"id":"a1","range":{"start":{"value":0,"rate":30},"duration":{"value":90,"rate":30}},"world":"w1","value_shift":{"story_value":"v","start_charge":"negative","end_charge":"positive","turning_point_s":1.0,"information_gap":"g"},"transition_out":"none"}],"beats":[{"id":"b1","act_id":"a1","range":{"start":{"value":0,"rate":30},"duration":{"value":90,"rate":30}},"world":"w1","camera_regime":"hold","pattern_interrupt_kind":"cut","visual_anticipation_lead_f":0,"audio_prelap_f":0,"focal_labels_max":1,"narration_anchor_word":null,"transition_out":"none"}]}"#;
        let tl: DirectorTimeline = serde_json::from_str(v1_json).unwrap();
        assert_eq!(tl.brand, "studio-default");
        assert!(tl.acts[0].causality.is_none());
        assert!(tl.beats[0].edit_grammar.is_none());
        let compiled = CompiledTimeline::from_timeline_with_limits(&tl, CadenceLimits::default()).unwrap();
        assert_eq!(compiled.total_frames(), 90);
    }

    #[test]
    fn camera_angle_jump_cut_wraps_across_plus_minus_180() {
        let mut tl = sample_valid_timeline();
        tl.beats[0].edit_grammar = Some(EditGrammar {
            cut_in: None,
            audio_postlap_f: 0,
            shot_size: Some(ShotSize::Ms),
            camera_angle_deg: Some(-170.0),
            axis_side: Some(AxisSide::Left),
            axis_cross_motivated: false,
            eye_trace_xy: None,
            hold_breath_f: 6,
            energy: None,
        });
        tl.beats[1].world = tl.beats[0].world.clone();
        tl.beats[1].edit_grammar = Some(EditGrammar {
            cut_in: Some(CutKind::Hard),
            audio_postlap_f: 0,
            shot_size: Some(ShotSize::Ms),
            camera_angle_deg: Some(170.0),
            axis_side: Some(AxisSide::Left),
            axis_cross_motivated: false,
            eye_trace_xy: None,
            hold_breath_f: 6,
            energy: None,
        });
        let errs = tl.validate().unwrap_err();
        assert!(errs.iter().any(|e| matches!(
            e,
            IrValidationError::AccidentalJumpCut { beat_id, delta_deg }
            if beat_id == "b2" && (delta_deg - 20.0).abs() < 1e-6
        )));
    }

    #[test]
    fn director_timeline_defaults_omitted_null_and_blank_brand_to_studio_default() {
        let base = serde_json::json!({
            "episode_id": "ep-unbranded",
            "fps": 30,
            "width": 1920,
            "height": 1080,
            "acts": [{
                "id": "a1",
                "range": {"start": {"value": 0, "rate": 30}, "duration": {"value": 90, "rate": 30}},
                "world": "w1",
                "value_shift": {
                    "story_value": "v",
                    "start_charge": "negative",
                    "end_charge": "positive",
                    "turning_point_s": 1.0,
                    "information_gap": "g"
                },
                "transition_out": "none"
            }],
            "beats": [{
                "id": "b1",
                "act_id": "a1",
                "range": {"start": {"value": 0, "rate": 30}, "duration": {"value": 90, "rate": 30}},
                "world": "w1",
                "camera_regime": "hold",
                "pattern_interrupt_kind": "cut",
                "visual_anticipation_lead_f": 0,
                "audio_prelap_f": 0,
                "focal_labels_max": 1,
                "narration_anchor_word": null,
                "transition_out": "none"
            }]
        });

        let tl_omitted: DirectorTimeline = serde_json::from_value(base.clone()).unwrap();
        assert_eq!(tl_omitted.brand, "studio-default");
        assert_eq!(tl_omitted.validate(), Ok(()));
        assert_eq!(tl_omitted.compile().unwrap().brand, "studio-default");

        let mut with_null = base.clone();
        with_null["brand"] = serde_json::Value::Null;
        let tl_null: DirectorTimeline = serde_json::from_value(with_null).unwrap();
        assert_eq!(tl_null.brand, "studio-default");
        assert_eq!(tl_null.validate(), Ok(()));

        let mut with_blank = base.clone();
        with_blank["brand"] = serde_json::json!("  \t ");
        let tl_blank: DirectorTimeline = serde_json::from_value(with_blank).unwrap();
        assert_eq!(tl_blank.brand, "studio-default");
        assert_eq!(tl_blank.validate(), Ok(()));

        for alias in ["studio", "neutral", "none", "  STUDIO-DEFAULT  "] {
            let mut v = base.clone();
            v["brand"] = serde_json::json!(alias);
            let tl: DirectorTimeline = serde_json::from_value(v).unwrap();
            assert_eq!(tl.brand, "studio-default");
            assert_eq!(tl.validate(), Ok(()));
        }

        let mut mixed_case = base.clone();
        mixed_case["brand"] = serde_json::json!("  Geoverum  ");
        let tl_case: DirectorTimeline = serde_json::from_value(mixed_case).unwrap();
        assert_eq!(tl_case.brand, "geoverum");
        assert_eq!(tl_case.validate(), Ok(()));

        for bad_slug in ["../escape", "bad slug", "-leading-dash"] {
            let mut v = base.clone();
            v["brand"] = serde_json::json!(bad_slug);
            let tl: DirectorTimeline = serde_json::from_value(v).unwrap();
            let errs = tl.validate().unwrap_err();
            assert!(
                errs.iter()
                    .any(|e| matches!(e, IrValidationError::InvalidBrandSlug { .. })),
                "expected InvalidBrandSlug for {bad_slug:?}, got {errs:?}"
            );
        }
    }
}
