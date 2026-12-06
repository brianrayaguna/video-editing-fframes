//! Deterministic O(1)/O(log N) compiled timeline runtime bridging continuous camera rigs and discrete `fframes::Scene` acts.

use crate::ir::{CadenceLimits, DirectorTimeline, IrValidationError};
use crate::rational_time::TimeRange;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActSceneWindow {
    pub id: String,
    pub world: String,
    pub start_frame: usize,
    pub end_frame: usize,
    pub transition_out: String,
}

impl ActSceneWindow {
    pub const fn duration_frames(&self) -> usize {
        self.end_frame.saturating_sub(self.start_frame)
    }

    pub const fn local_to_global_frame(&self, local_frame_0idx: usize) -> usize {
        self.start_frame.saturating_add(local_frame_0idx)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeatWindow {
    pub id: String,
    pub act_id: String,
    pub world: String,
    pub camera_regime: String,
    pub start_frame: usize,
    pub end_frame: usize,
    pub visual_anticipation_lead_f: i32,
    pub audio_prelap_f: i32,
    pub focal_labels_max: u8,
    pub frozen: bool,
}

#[derive(Debug, Error)]
pub enum CompileError {
    #[error("failed to parse DirectorTimeline JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("timeline validation failed with {} error(s)", .0.len())]
    Validation(Vec<IrValidationError>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledTimeline {
    pub episode_id: String,
    pub brand: String,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    total_frames: usize,
    acts: Vec<ActSceneWindow>,
    beats: Vec<BeatWindow>,
}

fn span_at_fps(range: TimeRange, fps: u32) -> (usize, usize) {
    let start = range
        .start
        .rescaled_to(fps)
        .unwrap_or(range.start)
        .to_frame_round();
    let end = range
        .end_exclusive()
        .rescaled_to(fps)
        .unwrap_or_else(|_| range.end_exclusive())
        .to_frame_ceil()
        .max(start);
    (start, end)
}

fn offset_clamped(frame: usize, delta_f: i32) -> usize {
    if delta_f < 0 {
        frame.saturating_sub(delta_f.unsigned_abs() as usize)
    } else {
        frame.saturating_add(delta_f as usize)
    }
}

impl CompiledTimeline {
    pub fn from_timeline(tl: &DirectorTimeline) -> Result<Self, Vec<IrValidationError>> {
        Self::from_timeline_with_limits(tl, CadenceLimits::default())
    }

    pub fn from_timeline_with_limits(
        tl: &DirectorTimeline,
        limits: CadenceLimits,
    ) -> Result<Self, Vec<IrValidationError>> {
        tl.validate_with_limits(limits)?;

        let mut acts = Vec::with_capacity(tl.acts.len());
        let mut total_frames = 0usize;
        for act in &tl.acts {
            let (start_frame, end_frame) = span_at_fps(act.range, tl.fps);
            total_frames = total_frames.max(end_frame);
            acts.push(ActSceneWindow {
                id: act.id.clone(),
                world: act.world.clone(),
                start_frame,
                end_frame,
                transition_out: act.transition_out.clone(),
            });
        }

        let mut beats = Vec::with_capacity(tl.beats.len());
        for beat in &tl.beats {
            let (start_frame, end_frame) = span_at_fps(beat.range, tl.fps);
            beats.push(BeatWindow {
                id: beat.id.clone(),
                act_id: beat.act_id.clone(),
                world: beat.world.clone(),
                camera_regime: beat.camera_regime.clone(),
                start_frame,
                end_frame,
                visual_anticipation_lead_f: beat.visual_anticipation_lead_f,
                audio_prelap_f: beat.audio_prelap_f,
                focal_labels_max: beat.focal_labels_max,
                frozen: beat.frozen,
            });
        }
        beats.sort_by_key(|b| (b.start_frame, b.end_frame));

        Ok(Self {
            episode_id: tl.episode_id.clone(),
            brand: tl.brand.clone(),
            fps: tl.fps,
            width: tl.width,
            height: tl.height,
            total_frames,
            acts,
            beats,
        })
    }

    pub fn from_json_str(raw: &str) -> Result<Self, CompileError> {
        let tl: DirectorTimeline = serde_json::from_str(raw)?;
        Self::from_timeline(&tl).map_err(CompileError::Validation)
    }

    pub const fn total_frames(&self) -> usize {
        self.total_frames
    }

    pub fn act_windows(&self) -> &[ActSceneWindow] {
        &self.acts
    }

    pub fn beat_windows(&self) -> &[BeatWindow] {
        &self.beats
    }

    pub fn act_at(&self, frame_0idx: usize) -> Option<&ActSceneWindow> {
        let idx = self.acts.partition_point(|a| a.end_frame <= frame_0idx);
        let act = self.acts.get(idx)?;
        (frame_0idx >= act.start_frame && frame_0idx < act.end_frame).then_some(act)
    }

    pub fn beat_at(&self, frame_0idx: usize) -> Option<&BeatWindow> {
        let idx = self.beats.partition_point(|b| b.end_frame <= frame_0idx);
        let beat = self.beats.get(idx)?;
        (frame_0idx >= beat.start_frame && frame_0idx < beat.end_frame).then_some(beat)
    }

    pub fn audio_prelap_frame(visual_peak_frame: usize, prelap_f: i32) -> usize {
        offset_clamped(visual_peak_frame, prelap_f)
    }

    pub fn anticipation_frame(keyword_frame: usize, lead_f: i32) -> usize {
        offset_clamped(keyword_frame, lead_f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{EditorialBeat, NarrativeValueShift, SpineAct, StoryCharge};
    use crate::rational_time::{RationalTime, TimeRange};

    #[test]
    fn compiled_timeline_bridges_discrete_acts_and_saturates_prelap_at_zero() {
        let rt = |v| RationalTime::new(v, 30).unwrap();
        let tl = DirectorTimeline {
            episode_id: "geoverum-ep000-runtime".to_string(),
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
                        story_value: "order".to_string(),
                        start_charge: StoryCharge::Positive,
                        end_charge: StoryCharge::Negative,
                        turning_point_s: 1.0,
                        information_gap: "gap1".to_string(),
                    },
                    transition_out: "camera_swoosh".to_string(),
                    causality: None,
                    color_script_palette: None,
                },
                SpineAct {
                    id: "act2".to_string(),
                    range: TimeRange { start: rt(60), duration: rt(90) },
                    world: "globe_3d".to_string(),
                    value_shift: NarrativeValueShift {
                        story_value: "truth".to_string(),
                        start_charge: StoryCharge::Negative,
                        end_charge: StoryCharge::Positive,
                        turning_point_s: 3.5,
                        information_gap: "gap2".to_string(),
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
                    audio_prelap_f: -4,
                    focal_labels_max: 2,
                    narration_anchor_word: Some("first".to_string()),
                    transition_out: "camera_swoosh".to_string(),
                    frozen: false,
                    edit_grammar: None,
                },
                EditorialBeat {
                    id: "b2".to_string(),
                    act_id: "act2".to_string(),
                    range: TimeRange { start: rt(60), duration: rt(90) },
                    world: "globe_3d".to_string(),
                    camera_regime: "slow_drift".to_string(),
                    pattern_interrupt_kind: "color_world_shift".to_string(),
                    visual_anticipation_lead_f: -3,
                    audio_prelap_f: -3,
                    focal_labels_max: 3,
                    narration_anchor_word: Some("second".to_string()),
                    transition_out: "none".to_string(),
                    frozen: true,
                    edit_grammar: None,
                },
            ],
        };

        let raw = serde_json::to_string(&tl).unwrap();
        let compiled = CompiledTimeline::from_json_str(&raw).unwrap();
        assert_eq!(compiled.total_frames(), 150);
        let sum: usize = compiled.act_windows().iter().map(ActSceneWindow::duration_frames).sum();
        assert_eq!(sum, compiled.total_frames());

        assert_eq!(compiled.act_at(0).unwrap().id, "act1");
        assert_eq!(compiled.act_at(59).unwrap().id, "act1");
        assert_eq!(compiled.act_at(60).unwrap().id, "act2");
        assert_eq!(compiled.act_at(149).unwrap().id, "act2");
        assert!(compiled.act_at(150).is_none());
        assert_eq!(compiled.act_at(60).unwrap().local_to_global_frame(15), 75);

        assert_eq!(compiled.beat_at(59).unwrap().id, "b1");
        assert_eq!(compiled.beat_at(60).unwrap().id, "b2");
        assert!(compiled.beat_at(60).unwrap().frozen);
        assert!(compiled.beat_at(150).is_none());

        assert_eq!(CompiledTimeline::audio_prelap_frame(2, -4), 0);
        assert_eq!(CompiledTimeline::audio_prelap_frame(60, -4), 56);
        assert_eq!(CompiledTimeline::anticipation_frame(1, -3), 0);
        assert_eq!(CompiledTimeline::anticipation_frame(40, -3), 37);
    }
}
