//! Brand-neutral pre-production studio blueprint (AV two-column script, styleframes,
//! color script, motion language spec, asset manifest, acts & beats) compiled into `DirectorTimeline` IR.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ir::{
    CausalityLink, DirectorTimeline, EditGrammar, EditorialBeat, IrValidationError,
    NarrativeValueShift, SpineAct,
};
use crate::rational_time::{RationalTime, TimeRange};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StyleframeSpec {
    pub id: String,
    pub act_id: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColorScriptBand {
    pub act_id: String,
    pub palette: String,
    pub primary_hex: String,
    pub accent_hex: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MotionLanguageSpec {
    pub entrance_ease: String,
    pub exit_ease: String,
    pub spring_damping_ratio: f32,
    pub camera_rules: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AvScriptRow {
    pub beat_id: String,
    pub audio: String,
    pub visual: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssetEntry {
    pub id: String,
    pub kind: String,
    pub path: String,
    pub license: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlueprintAct {
    pub id: String,
    pub start_s: f64,
    pub end_s: f64,
    pub world: String,
    pub value_shift: NarrativeValueShift,
    pub transition_out: String,
    #[serde(default)]
    pub causality: Option<CausalityLink>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlueprintBeat {
    pub id: String,
    pub act_id: String,
    pub start_s: f64,
    pub end_s: f64,
    pub world: String,
    pub camera_regime: String,
    pub pattern_interrupt_kind: String,
    #[serde(default)]
    pub visual_anticipation_lead_f: i32,
    #[serde(default)]
    pub audio_prelap_f: i32,
    #[serde(default = "default_focal_labels")]
    pub focal_labels_max: u8,
    #[serde(default)]
    pub narration_anchor_word: Option<String>,
    #[serde(default = "default_none")]
    pub transition_out: String,
    #[serde(default)]
    pub frozen: bool,
    #[serde(default)]
    pub edit_grammar: Option<EditGrammar>,
}

fn default_focal_labels() -> u8 {
    3
}

fn default_none() -> String {
    "none".to_string()
}

/// Complete brand-neutral pre-production blueprint document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioBlueprint {
    pub episode_id: String,
    pub title: String,
    pub brand: String,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    pub styleframes: Vec<StyleframeSpec>,
    pub color_script: Vec<ColorScriptBand>,
    pub motion_language: MotionLanguageSpec,
    pub av_script: Vec<AvScriptRow>,
    #[serde(default)]
    pub asset_manifest: Vec<AssetEntry>,
    pub acts: Vec<BlueprintAct>,
    pub beats: Vec<BlueprintBeat>,
}

#[derive(Debug, Error)]
pub enum BlueprintError {
    #[error("blueprint fps/dimensions must be > 0")]
    InvalidCanvas,
    #[error("blueprint must define 3..=5 styleframes (found {0})")]
    InvalidStyleframeCount(usize),
    #[error("AV script row for beat '{0}' has empty audio or visual column")]
    EmptyAvScriptColumn(String),
    #[error("blueprint must include at least one AV script row")]
    EmptyAvScript,
    #[error("blueprint must include at least one color script band")]
    EmptyColorScript,
    #[error("blueprint {section} references unknown act '{act_id}'")]
    UnknownActReference {
        section: &'static str,
        act_id: String,
    },
    #[error("blueprint av_script references unknown beat '{0}'")]
    UnknownAvScriptBeat(String),
    #[error("invalid time range on '{owner_id}' ({start_s}..{end_s})")]
    InvalidTimeRange {
        owner_id: String,
        start_s: f64,
        end_s: f64,
    },
    #[error("compiled DirectorTimeline failed IR validation with {} error(s)", .0.len())]
    IrValidation(Vec<IrValidationError>),
}

fn range_from_seconds(
    owner_id: &str,
    start_s: f64,
    end_s: f64,
    fps: u32,
) -> Result<TimeRange, BlueprintError> {
    if !start_s.is_finite() || !end_s.is_finite() || start_s < 0.0 || end_s <= start_s {
        return Err(BlueprintError::InvalidTimeRange {
            owner_id: owner_id.to_string(),
            start_s,
            end_s,
        });
    }
    let start_f = (start_s * f64::from(fps)).round() as i64;
    let end_f = (end_s * f64::from(fps)).round() as i64;
    if end_f <= start_f {
        return Err(BlueprintError::InvalidTimeRange {
            owner_id: owner_id.to_string(),
            start_s,
            end_s,
        });
    }
    let start = RationalTime::new(start_f, fps).map_err(|_| BlueprintError::InvalidCanvas)?;
    let duration =
        RationalTime::new(end_f - start_f, fps).map_err(|_| BlueprintError::InvalidCanvas)?;
    Ok(TimeRange { start, duration })
}

/// Validates a brand-neutral [`StudioBlueprint`] and compiles it into a validated [`DirectorTimeline`].
pub fn compile_blueprint_to_ir(
    blueprint: &StudioBlueprint,
) -> Result<DirectorTimeline, BlueprintError> {
    if blueprint.fps == 0 || blueprint.width == 0 || blueprint.height == 0 {
        return Err(BlueprintError::InvalidCanvas);
    }
    if !(3..=5).contains(&blueprint.styleframes.len()) {
        return Err(BlueprintError::InvalidStyleframeCount(
            blueprint.styleframes.len(),
        ));
    }
    if blueprint.av_script.is_empty() {
        return Err(BlueprintError::EmptyAvScript);
    }
    if blueprint.color_script.is_empty() {
        return Err(BlueprintError::EmptyColorScript);
    }
    let known_acts: HashSet<&str> = blueprint.acts.iter().map(|a| a.id.as_str()).collect();
    let known_beats: HashSet<&str> = blueprint.beats.iter().map(|b| b.id.as_str()).collect();
    for sf in &blueprint.styleframes {
        if !known_acts.contains(sf.act_id.as_str()) {
            return Err(BlueprintError::UnknownActReference {
                section: "styleframes",
                act_id: sf.act_id.clone(),
            });
        }
    }
    for cs in &blueprint.color_script {
        if !known_acts.contains(cs.act_id.as_str()) {
            return Err(BlueprintError::UnknownActReference {
                section: "color_script",
                act_id: cs.act_id.clone(),
            });
        }
    }
    for row in &blueprint.av_script {
        if row.audio.trim().is_empty() || row.visual.trim().is_empty() {
            return Err(BlueprintError::EmptyAvScriptColumn(row.beat_id.clone()));
        }
        if !known_beats.contains(row.beat_id.as_str()) {
            return Err(BlueprintError::UnknownAvScriptBeat(row.beat_id.clone()));
        }
    }

    let palette_by_act: HashMap<&str, &str> = blueprint
        .color_script
        .iter()
        .map(|c| (c.act_id.as_str(), c.palette.as_str()))
        .collect();

    let mut acts = Vec::with_capacity(blueprint.acts.len());
    for act in &blueprint.acts {
        let range = range_from_seconds(&act.id, act.start_s, act.end_s, blueprint.fps)?;
        acts.push(SpineAct {
            id: act.id.clone(),
            range,
            world: act.world.clone(),
            value_shift: act.value_shift.clone(),
            transition_out: act.transition_out.clone(),
            causality: act.causality,
            color_script_palette: palette_by_act.get(act.id.as_str()).map(|s| (*s).to_string()),
        });
    }

    let mut beats = Vec::with_capacity(blueprint.beats.len());
    for beat in &blueprint.beats {
        let range = range_from_seconds(&beat.id, beat.start_s, beat.end_s, blueprint.fps)?;
        beats.push(EditorialBeat {
            id: beat.id.clone(),
            act_id: beat.act_id.clone(),
            range,
            world: beat.world.clone(),
            camera_regime: beat.camera_regime.clone(),
            pattern_interrupt_kind: beat.pattern_interrupt_kind.clone(),
            visual_anticipation_lead_f: beat.visual_anticipation_lead_f,
            audio_prelap_f: beat.audio_prelap_f,
            focal_labels_max: beat.focal_labels_max,
            narration_anchor_word: beat.narration_anchor_word.clone(),
            transition_out: beat.transition_out.clone(),
            frozen: beat.frozen,
            edit_grammar: beat.edit_grammar.clone(),
        });
    }

    let ir = DirectorTimeline {
        episode_id: blueprint.episode_id.clone(),
        brand: blueprint.brand.clone(),
        fps: blueprint.fps,
        width: blueprint.width,
        height: blueprint.height,
        acts,
        beats,
    };
    ir.validate().map_err(BlueprintError::IrValidation)?;
    Ok(ir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blueprint_compiles_av_script_color_script_and_beats_to_valid_ir() {
        let valid = r##"{
            "episode_id": "studio-ep001-demo",
            "title": "Demo Episode",
            "brand": "studio-default",
            "fps": 30,
            "width": 1920,
            "height": 1080,
            "styleframes": [
                {"id": "sf1", "act_id": "act1", "description": "Opening aerial"},
                {"id": "sf2", "act_id": "act2", "description": "Diagram cutaway"},
                {"id": "sf3", "act_id": "act2", "description": "Payoff frame"}
            ],
            "color_script": [
                {"act_id": "act1", "palette": "cool_slate", "primary_hex": "#1B2A4A", "accent_hex": "#E84A27"},
                {"act_id": "act2", "palette": "warm_amber", "primary_hex": "#2A1F18", "accent_hex": "#FDE047"}
            ],
            "motion_language": {
                "entrance_ease": "cubic-bezier(0.16, 1, 0.3, 1)",
                "exit_ease": "cubic-bezier(0.3, 0, 0.8, 0.15)",
                "spring_damping_ratio": 0.85,
                "camera_rules": "Never use linear spatial easing"
            },
            "av_script": [
                {"beat_id": "b1", "audio": "Hook narration", "visual": "Wide establishing push"},
                {"beat_id": "b2", "audio": "Escalation line", "visual": "Cutaway graphic"}
            ],
            "asset_manifest": [
                {"id": "vo_main", "kind": "audio", "path": "media/audio/vo.wav", "license": "original"}
            ],
            "acts": [
                {
                    "id": "act1",
                    "start_s": 0.0,
                    "end_s": 2.0,
                    "world": "establishing",
                    "causality": "setup",
                    "value_shift": {
                        "story_value": "ignorance_to_curiosity",
                        "start_charge": "negative",
                        "end_charge": "positive",
                        "turning_point_s": 1.2,
                        "information_gap": "Why does the seam bend?"
                    },
                    "transition_out": "cross_dissolve"
                },
                {
                    "id": "act2",
                    "start_s": 2.0,
                    "end_s": 4.0,
                    "world": "diagram",
                    "causality": "therefore",
                    "value_shift": {
                        "story_value": "curiosity_to_clarity",
                        "start_charge": "positive",
                        "end_charge": "negative",
                        "turning_point_s": 3.1,
                        "information_gap": "Pressure drops at depth"
                    },
                    "transition_out": "none"
                }
            ],
            "beats": [
                {
                    "id": "b1",
                    "act_id": "act1",
                    "start_s": 0.0,
                    "end_s": 2.0,
                    "world": "establishing",
                    "camera_regime": "slow_drift",
                    "pattern_interrupt_kind": "camera_push",
                    "visual_anticipation_lead_f": -3,
                    "audio_prelap_f": -4,
                    "focal_labels_max": 2,
                    "transition_out": "cross_dissolve"
                },
                {
                    "id": "b2",
                    "act_id": "act2",
                    "start_s": 2.0,
                    "end_s": 4.0,
                    "world": "diagram",
                    "camera_regime": "hold",
                    "pattern_interrupt_kind": "cutaway",
                    "visual_anticipation_lead_f": -2,
                    "audio_prelap_f": -3,
                    "focal_labels_max": 2,
                    "transition_out": "none"
                }
            ]
        }"##;
        let bp: StudioBlueprint = serde_json::from_str(valid).unwrap();
        let ir = compile_blueprint_to_ir(&bp).unwrap();
        assert_eq!(ir.validate(), Ok(()));
        assert_eq!(
            ir.acts[0].color_script_palette.as_deref(),
            Some("cool_slate")
        );

        let mut bad = bp.clone();
        bad.styleframes.truncate(2);
        assert!(compile_blueprint_to_ir(&bad).is_err());

        let mut empty_av = bp.clone();
        empty_av.av_script[0].visual = "   ".to_string();
        assert!(compile_blueprint_to_ir(&empty_av).is_err());

        let mut empty_cs = bp.clone();
        empty_cs.color_script.clear();
        assert!(matches!(
            compile_blueprint_to_ir(&empty_cs),
            Err(BlueprintError::EmptyColorScript)
        ));

        let mut bad_av_beat = bp.clone();
        bad_av_beat.av_script[0].beat_id = "missing_beat".to_string();
        assert!(matches!(
            compile_blueprint_to_ir(&bad_av_beat),
            Err(BlueprintError::UnknownAvScriptBeat(_))
        ));

        let mut bad_sf_act = bp;
        bad_sf_act.styleframes[0].act_id = "missing_act".to_string();
        assert!(matches!(
            compile_blueprint_to_ir(&bad_sf_act),
            Err(BlueprintError::UnknownActReference { section: "styleframes", .. })
        ));
    }
}
