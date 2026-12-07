//! Brand-neutral pre-production studio blueprint (AV two-column script, styleframes,
//! color script, motion language spec, asset manifest, acts & beats) compiled into `DirectorTimeline` IR.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::brand_contract::{BrandContract, validate_blueprint_against_brand};
use crate::ir::{
    CadenceLimits, CausalityLink, DirectorTimeline, EditGrammar, EditorialBeat, IrValidationError,
    NarrativeValueShift, SpineAct, default_brand, deserialize_brand, normalize_brand,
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
    #[serde(default)]
    pub visual_metaphor: Option<String>,
    #[serde(default)]
    pub camera_move: Option<String>,
    #[serde(default)]
    pub typography_role: Option<String>,
    #[serde(default)]
    pub asset_refs: Vec<String>,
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

/// Optional per-Episode visual summary fed into a Brand's Visual Ledger variety check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualSignature {
    pub dominant_hex: String,
    pub accent_hex: String,
    pub palette_family: String,
    pub visual_treatment: String,
    pub hook_mechanic: String,
    pub pacing_archetype: String,
    pub structural_motif: String,
}

fn is_valid_hex_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit)
}

fn validate_visual_signature(sig: &VisualSignature) -> Result<(), BlueprintError> {
    for (field, hex) in [
        ("dominant_hex", sig.dominant_hex.as_str()),
        ("accent_hex", sig.accent_hex.as_str()),
    ] {
        if !is_valid_hex_color(hex) {
            return Err(BlueprintError::InvalidVisualSignature {
                field,
                detail: format!("expected #RRGGBB, got '{hex}'"),
            });
        }
    }
    for (field, val) in [
        ("palette_family", sig.palette_family.as_str()),
        ("visual_treatment", sig.visual_treatment.as_str()),
        ("hook_mechanic", sig.hook_mechanic.as_str()),
        ("pacing_archetype", sig.pacing_archetype.as_str()),
        ("structural_motif", sig.structural_motif.as_str()),
    ] {
        if val.trim().is_empty() {
            return Err(BlueprintError::InvalidVisualSignature {
                field,
                detail: "must be a non-empty string".to_string(),
            });
        }
    }
    Ok(())
}

/// Complete Episode-first pre-production blueprint document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EpisodeBlueprint {
    pub episode_id: String,
    pub title: String,
    #[serde(default = "default_brand", deserialize_with = "deserialize_brand")]
    pub brand: String,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visual_signature: Option<VisualSignature>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visual_variety_rationale: Option<String>,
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
    #[error("invalid visual_signature.{field}: {detail}")]
    InvalidVisualSignature {
        field: &'static str,
        detail: String,
    },
    #[error("blueprint av_script references unknown beat '{0}'")]
    UnknownAvScriptBeat(String),
    #[error("beat '{beat_id}' references unknown asset '{asset_id}' not declared in asset_manifest")]
    UnknownAssetReference { beat_id: String, asset_id: String },
    #[error("blueprint violated brand directing contract with {} error(s):\n{}", .0.len(), format_string_errors(.0))]
    BrandDirectingViolation(Vec<String>),
    #[error("invalid time range on '{owner_id}' ({start_s}..{end_s})")]
    InvalidTimeRange {
        owner_id: String,
        start_s: f64,
        end_s: f64,
    },
    #[error("compiled DirectorTimeline failed IR validation with {} error(s):\n{}", .0.len(), format_ir_errors(.0))]
    IrValidation(Vec<IrValidationError>),
}

fn format_ir_errors(errors: &[IrValidationError]) -> String {
    errors
        .iter()
        .map(|err| format!("  - {err}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_string_errors(errors: &[String]) -> String {
    errors
        .iter()
        .map(|err| format!("  - {err}"))
        .collect::<Vec<_>>()
        .join("\n")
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

/// Validates a brand-neutral [`EpisodeBlueprint`] and compiles it into a validated [`DirectorTimeline`].
pub fn compile_blueprint_to_ir(
    blueprint: &EpisodeBlueprint,
) -> Result<DirectorTimeline, BlueprintError> {
    compile_blueprint_to_ir_with_brand(blueprint, None)
}

/// Validates an [`EpisodeBlueprint`] (including optional [`BrandContract`] directing rules) and compiles it to [`DirectorTimeline`].
pub fn compile_blueprint_to_ir_with_brand(
    blueprint: &EpisodeBlueprint,
    brand_contract: Option<&BrandContract>,
) -> Result<DirectorTimeline, BlueprintError> {
    if blueprint.fps == 0 || blueprint.width == 0 || blueprint.height == 0 {
        return Err(BlueprintError::InvalidCanvas);
    }
    if let Some(sig) = &blueprint.visual_signature {
        validate_visual_signature(sig)?;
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
    let known_assets: HashSet<&str> = blueprint.asset_manifest.iter().map(|a| a.id.as_str()).collect();
    for beat in &blueprint.beats {
        for asset_id in &beat.asset_refs {
            if !known_assets.contains(asset_id.as_str()) {
                return Err(BlueprintError::UnknownAssetReference {
                    beat_id: beat.id.clone(),
                    asset_id: asset_id.clone(),
                });
            }
        }
    }
    if let Some(contract) = brand_contract {
        let violations = validate_blueprint_against_brand(blueprint, contract);
        if !violations.is_empty() {
            return Err(BlueprintError::BrandDirectingViolation(violations));
        }
    }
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
        brand: normalize_brand(Some(&blueprint.brand)),
        fps: blueprint.fps,
        width: blueprint.width,
        height: blueprint.height,
        acts,
        beats,
    };
    let mut limits = CadenceLimits::default();
    if let Some(dir) = brand_contract.and_then(|c| c.directing.as_ref()) {
        if let Some(max_s) = dir.max_beat_duration_s {
            limits.max_interval_s = max_s;
        }
        if let Some(max_fl) = dir.max_focal_labels {
            limits.max_focal_labels = max_fl;
        }
    }
    ir.validate_with_limits(limits)
        .map_err(BlueprintError::IrValidation)?;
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
        let bp: EpisodeBlueprint = serde_json::from_str(valid).unwrap();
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

    fn base_blueprint_value() -> serde_json::Value {
        serde_json::json!({
            "episode_id": "studio-ep002-unbranded",
            "title": "Standalone Episode",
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
        })
    }

    #[test]
    fn unbranded_blueprint_defaults_omitted_null_and_blank_brand_to_studio_default() {
        // Omitted brand
        let omitted = base_blueprint_value();
        let bp_omitted: EpisodeBlueprint = serde_json::from_value(omitted).unwrap();
        assert_eq!(bp_omitted.brand, "studio-default");
        let ir_omitted = compile_blueprint_to_ir(&bp_omitted).unwrap();
        assert_eq!(ir_omitted.brand, "studio-default");
        assert_eq!(ir_omitted.validate(), Ok(()));

        // Explicit null brand
        let mut null_brand = base_blueprint_value();
        null_brand["brand"] = serde_json::Value::Null;
        let bp_null: EpisodeBlueprint = serde_json::from_value(null_brand).unwrap();
        assert_eq!(bp_null.brand, "studio-default");
        let ir_null = compile_blueprint_to_ir(&bp_null).unwrap();
        assert_eq!(ir_null.brand, "studio-default");
        assert_eq!(ir_null.validate(), Ok(()));

        // Blank whitespace brand
        let mut blank_brand = base_blueprint_value();
        blank_brand["brand"] = serde_json::json!("   ");
        let bp_blank: EpisodeBlueprint = serde_json::from_value(blank_brand).unwrap();
        assert_eq!(bp_blank.brand, "studio-default");
        let ir_blank = compile_blueprint_to_ir(&bp_blank).unwrap();
        assert_eq!(ir_blank.brand, "studio-default");
        assert_eq!(ir_blank.validate(), Ok(()));

        // Programmatically constructed blank brand also normalizes on compile
        let mut manual_blank = bp_omitted;
        manual_blank.brand = "  ".to_string();
        let ir_manual = compile_blueprint_to_ir(&manual_blank).unwrap();
        assert_eq!(ir_manual.brand, "studio-default");
    }

    #[test]
    fn branded_blueprint_with_visual_signature_compiles_validates_and_exports_otio() {
        use crate::ir::{AxisSide, CutKind, ShotSize, StoryCharge};
        use crate::otio::{OtioExportConfig, build_otio_timeline};

        let mut payload = base_blueprint_value();
        payload["episode_id"] = serde_json::json!("geoverum-ep004-strait-of-malacca");
        payload["brand"] = serde_json::json!("geoverum");
        payload["width"] = serde_json::json!(1080);
        payload["height"] = serde_json::json!(1920);
        payload["visual_signature"] = serde_json::json!({
            "dominant_hex": "#1B2430",
            "accent_hex": "#E07A3F",
            "palette_family": "midnight-slate-amber",
            "visual_treatment": "3d-relief-bathymetry",
            "hook_mechanic": "zoom-reveal",
            "pacing_archetype": "brisk-explainer",
            "structural_motif": "map-journey"
        });
        payload["visual_variety_rationale"] =
            serde_json::json!("Part 2 of Maritime Chokepoints arc");
        // Same-world beats with valid 180-degree axis and >= 30-degree camera angle shift
        payload["beats"][0]["world"] = serde_json::json!("maritime_map");
        payload["beats"][0]["edit_grammar"] = serde_json::json!({
            "shot_size": "ws",
            "camera_angle_deg": 10.0,
            "axis_side": "left"
        });
        payload["beats"][1]["world"] = serde_json::json!("maritime_map");
        payload["beats"][1]["edit_grammar"] = serde_json::json!({
            "cut_in": "hard",
            "shot_size": "ws",
            "camera_angle_deg": 55.0,
            "axis_side": "left"
        });

        let bp: EpisodeBlueprint = serde_json::from_value(payload).unwrap();
        assert_eq!(bp.brand, "geoverum");
        assert_eq!(
            bp.visual_signature,
            Some(VisualSignature {
                dominant_hex: "#1B2430".to_string(),
                accent_hex: "#E07A3F".to_string(),
                palette_family: "midnight-slate-amber".to_string(),
                visual_treatment: "3d-relief-bathymetry".to_string(),
                hook_mechanic: "zoom-reveal".to_string(),
                pacing_archetype: "brisk-explainer".to_string(),
                structural_motif: "map-journey".to_string(),
            })
        );
        assert_eq!(
            bp.visual_variety_rationale.as_deref(),
            Some("Part 2 of Maritime Chokepoints arc")
        );

        let ir = compile_blueprint_to_ir(&bp).unwrap();
        assert_eq!(ir.brand, "geoverum");
        assert_eq!(ir.validate(), Ok(()));

        let compiled = ir.compile().unwrap();
        let otio = build_otio_timeline(&compiled, &ir, &OtioExportConfig::default());
        let otio_json = serde_json::to_value(&otio).unwrap();
        assert_eq!(otio_json["metadata"]["fframes_director"]["brand"], "geoverum");

        // Variety metadata never relaxes McKee value-shift invariant
        let mut mckee_bad = bp.clone();
        mckee_bad.acts[0].value_shift.end_charge = StoryCharge::Negative;
        match compile_blueprint_to_ir(&mckee_bad) {
            Err(BlueprintError::IrValidation(errs)) => assert!(
                errs.iter()
                    .any(|e| matches!(e, IrValidationError::NarrativeNonevent { act_id } if act_id == "act1"))
            ),
            other => panic!("expected NarrativeNonevent, got {other:?}"),
        }

        // Variety metadata never relaxes 180-degree axis or 30-degree jump-cut continuity guards
        let mut continuity_bad = bp.clone();
        continuity_bad.beats[1].edit_grammar = Some(EditGrammar {
            cut_in: Some(CutKind::Hard),
            shot_size: Some(ShotSize::Ws),
            camera_angle_deg: Some(20.0),
            axis_side: Some(AxisSide::Right),
            axis_cross_motivated: false,
            ..EditGrammar::default()
        });
        match compile_blueprint_to_ir(&continuity_bad) {
            Err(BlueprintError::IrValidation(errs)) => {
                assert!(errs.iter().any(|e| matches!(
                    e,
                    IrValidationError::UnmotivatedAxisCrossing { beat_id } if beat_id == "b2"
                )));
                assert!(errs.iter().any(|e| matches!(
                    e,
                    IrValidationError::AccidentalJumpCut { beat_id, .. } if beat_id == "b2"
                )));
            }
            other => panic!("expected continuity validation errors, got {other:?}"),
        }

        // Variety metadata never relaxes cadence drought guard
        let mut cadence_bad = bp;
        cadence_bad.acts[0].end_s = 4.0;
        cadence_bad.acts[1].start_s = 4.0;
        cadence_bad.acts[1].end_s = 6.0;
        cadence_bad.acts[1].value_shift.turning_point_s = 5.0;
        cadence_bad.beats[0].end_s = 4.0;
        cadence_bad.beats[0].pattern_interrupt_kind = "none".to_string();
        cadence_bad.beats[1].start_s = 4.0;
        cadence_bad.beats[1].end_s = 6.0;
        match compile_blueprint_to_ir(&cadence_bad) {
            Err(BlueprintError::IrValidation(errs)) => assert!(
                errs.iter()
                    .any(|e| matches!(e, IrValidationError::PatternInterruptDrought { .. }))
            ),
            other => panic!("expected PatternInterruptDrought, got {other:?}"),
        }
    }

    #[test]
    fn episode_blueprint_schema_matches_contract() {
        let schemas_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("studio dir")
            .join("schemas");

        let canonical_raw =
            std::fs::read_to_string(schemas_dir.join("episode_blueprint.schema.json"))
                .expect("episode_blueprint.schema.json must exist");
        let canonical: serde_json::Value =
            serde_json::from_str(&canonical_raw).expect("valid canonical schema JSON");

        assert_eq!(
            canonical["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert_eq!(
            canonical["$id"],
            "https://fframes.local/studio/schemas/episode_blueprint.schema.json"
        );
        let required = canonical["required"]
            .as_array()
            .expect("required array");
        assert!(
            !required.iter().any(|v| v == "brand"),
            "brand must be optional in episode_blueprint.schema.json"
        );
        assert_eq!(canonical["properties"]["brand"]["default"], "studio-default");

        let vs_props = canonical["properties"]["visual_signature"]["properties"]
            .as_object()
            .expect("visual_signature properties");
        for field in [
            "dominant_hex",
            "accent_hex",
            "palette_family",
            "visual_treatment",
            "hook_mechanic",
            "pacing_archetype",
            "structural_motif",
        ] {
            assert!(
                vs_props.contains_key(field),
                "visual_signature missing field '{field}'"
            );
        }
        assert!(
            canonical["properties"]
                .as_object()
                .expect("properties object")
                .contains_key("visual_variety_rationale")
        );
    }

    #[test]
    fn blueprint_rejects_incomplete_or_malformed_visual_signature_and_bad_brand_slug() {
        // Incomplete visual_signature object fails JSON deserialization (matches schema)
        let mut empty_vs = base_blueprint_value();
        empty_vs["visual_signature"] = serde_json::json!({});
        assert!(serde_json::from_value::<EpisodeBlueprint>(empty_vs).is_err());

        // Malformed hex in visual_signature fails compilation
        let mut bad_hex = base_blueprint_value();
        bad_hex["visual_signature"] = serde_json::json!({
            "dominant_hex": "#123",
            "accent_hex": "#E07A3F",
            "palette_family": "slate",
            "visual_treatment": "relief",
            "hook_mechanic": "zoom",
            "pacing_archetype": "brisk",
            "structural_motif": "map"
        });
        let bp_bad_hex: EpisodeBlueprint = serde_json::from_value(bad_hex).unwrap();
        assert!(matches!(
            compile_blueprint_to_ir(&bp_bad_hex),
            Err(BlueprintError::InvalidVisualSignature { field: "dominant_hex", .. })
        ));

        // Blank categorical field fails compilation
        let mut blank_facet = base_blueprint_value();
        blank_facet["visual_signature"] = serde_json::json!({
            "dominant_hex": "#1B2430",
            "accent_hex": "#E07A3F",
            "palette_family": "   ",
            "visual_treatment": "relief",
            "hook_mechanic": "zoom",
            "pacing_archetype": "brisk",
            "structural_motif": "map"
        });
        let bp_blank_facet: EpisodeBlueprint = serde_json::from_value(blank_facet).unwrap();
        assert!(matches!(
            compile_blueprint_to_ir(&bp_blank_facet),
            Err(BlueprintError::InvalidVisualSignature { field: "palette_family", .. })
        ));

        // Invalid brand slug fails IR validation during compile and surfaces the detail in Display
        let mut bad_brand = base_blueprint_value();
        bad_brand["brand"] = serde_json::json!("../escape");
        let bp_bad_brand: EpisodeBlueprint = serde_json::from_value(bad_brand).unwrap();
        let err = compile_blueprint_to_ir(&bp_bad_brand).unwrap_err();
        assert!(matches!(err, BlueprintError::IrValidation(_)));
        assert!(err.to_string().contains("../escape"), "unexpected error: {err}");
    }

    #[test]
    fn blueprint_derives_ir_cadence_limits_from_brand_contract_ssot() {
        let mut bp_val = base_blueprint_value();
        bp_val["acts"][0]["end_s"] = serde_json::json!(3.3);
        bp_val["acts"][1]["start_s"] = serde_json::json!(3.3);
        bp_val["acts"][1]["end_s"] = serde_json::json!(5.5);
        bp_val["acts"][1]["value_shift"]["turning_point_s"] = serde_json::json!(4.2);
        bp_val["beats"][0]["end_s"] = serde_json::json!(3.3);
        bp_val["beats"][1]["start_s"] = serde_json::json!(3.3);
        bp_val["beats"][1]["end_s"] = serde_json::json!(5.5);
        let bp: EpisodeBlueprint = serde_json::from_value(bp_val).unwrap();

        // Neutral default (max_interval_s = 3.0) rejects a 3.3s beat
        assert!(matches!(
            compile_blueprint_to_ir(&bp),
            Err(BlueprintError::IrValidation(_))
        ));

        // Brand contract allowing max_beat_duration_s = 3.5 accepts the exact same 3.3s beat
        let contract: BrandContract = serde_json::from_value(serde_json::json!({
            "brand_id": "test-atlas",
            "format": { "width": 1920, "height": 1080, "fps": 30 },
            "directing": {
                "max_beat_duration_s": 3.5,
                "max_focal_labels": 3,
                "require_beatboard_fields": false
            }
        }))
        .unwrap();
        assert!(compile_blueprint_to_ir_with_brand(&bp, Some(&contract)).is_ok());
    }
}
