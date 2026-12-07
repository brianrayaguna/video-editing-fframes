//! Declarative Brand directing contract loader and pre-code Episode Blueprint validator.
//!
//! Reads the machine-enforced subset of `brands/<brand-id>/brand.json` (`format`, `audio`,
//! `directing`) so `fframes-director from-spec` enforces the exact same contract as
//! `studio/pipeline/brand.py` with zero duplicated hardcodes.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use thiserror::Error;

use crate::blueprint::EpisodeBlueprint;
use crate::ir::DEFAULT_BRAND;

#[derive(Debug, Clone, Deserialize)]
pub struct BrandFormatContract {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BrandAudioContract {
    #[serde(default)]
    pub visual_lead_f: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BrandDirectingContract {
    #[serde(default)]
    pub max_beat_duration_s: Option<f64>,
    #[serde(default)]
    pub max_consecutive_static_beats: Option<usize>,
    #[serde(default)]
    pub max_focal_labels: Option<u8>,
    #[serde(default)]
    pub max_hero_title_beats: Option<usize>,
    #[serde(default)]
    pub require_beatboard_fields: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BrandContract {
    pub brand_id: String,
    pub format: BrandFormatContract,
    #[serde(default)]
    pub audio: Option<BrandAudioContract>,
    #[serde(default)]
    pub directing: Option<BrandDirectingContract>,
}

#[derive(Debug, Error)]
pub enum BrandContractError {
    #[error("failed to read brand manifest {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse brand manifest {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
}

impl BrandContract {
    pub fn load_from_path(path: &Path) -> Result<Self, BrandContractError> {
        let raw = fs::read_to_string(path).map_err(|source| BrandContractError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        serde_json::from_str(&raw).map_err(|source| BrandContractError::Parse {
            path: path.to_path_buf(),
            source,
        })
    }

    pub fn resolve_for_brand(brand_id: &str, repo_root: &Path) -> Result<Option<Self>, BrandContractError> {
        if brand_id.is_empty() || brand_id == DEFAULT_BRAND {
            return Ok(None);
        }
        let path = repo_root.join("brands").join(brand_id).join("brand.json");
        if !path.is_file() {
            return Ok(None);
        }
        Self::load_from_path(&path).map(Some)
    }
}

fn is_static_beat(camera_regime: &str, camera_move: Option<&str>) -> bool {
    let regime = camera_regime.trim().to_ascii_lowercase();
    let mv = camera_move.unwrap_or("").trim().to_ascii_lowercase();
    if !mv.is_empty() {
        return matches!(mv.as_str(), "static" | "hold" | "settle_hold" | "freeze" | "still");
    }
    matches!(regime.as_str(), "static" | "hold" | "freeze" | "still")
}

/// Validates an [`EpisodeBlueprint`] against a Brand's declarative format and directing contract.
pub fn validate_blueprint_against_brand(
    bp: &EpisodeBlueprint,
    contract: &BrandContract,
) -> Vec<String> {
    let mut violations = Vec::new();

    if bp.width != contract.format.width || bp.height != contract.format.height {
        violations.push(format!(
            "canvas {}x{} does not match brand '{}' format {}x{}",
            bp.width, bp.height, contract.brand_id, contract.format.width, contract.format.height
        ));
    }
    if bp.fps != contract.format.fps {
        violations.push(format!(
            "fps {} does not match brand '{}' format {} fps",
            bp.fps, contract.brand_id, contract.format.fps
        ));
    }

    let Some(dir) = &contract.directing else {
        return violations;
    };

    let av_beats: HashSet<&str> = bp.av_script.iter().map(|r| r.beat_id.as_str()).collect();
    let mut consecutive_static = 0usize;
    let mut hero_title_beats = 0usize;

    for beat in &bp.beats {
        let dur_s = beat.end_s - beat.start_s;
        if let Some(max_dur) = dir.max_beat_duration_s
            && dur_s > max_dur + 1e-6
        {
            violations.push(format!(
                "beat '{}' duration {:.2}s exceeds brand '{}' max_beat_duration_s ({:.2}s)",
                beat.id, dur_s, contract.brand_id, max_dur
            ));
        }

        if let Some(max_labels) = dir.max_focal_labels
            && beat.focal_labels_max > max_labels
        {
            violations.push(format!(
                "beat '{}' focal_labels_max={} exceeds brand '{}' limit {}",
                beat.id, beat.focal_labels_max, contract.brand_id, max_labels
            ));
        }

        if dir.require_beatboard_fields {
            if !av_beats.contains(beat.id.as_str()) {
                violations.push(format!(
                    "beat '{}' is missing a matching 1:1 row in av_script",
                    beat.id
                ));
            }
            if beat.visual_metaphor.as_deref().map_or("", str::trim).is_empty() {
                violations.push(format!(
                    "beat '{}' is missing required pre-code 'visual_metaphor'",
                    beat.id
                ));
            }
            if beat.camera_move.as_deref().map_or("", str::trim).is_empty() {
                violations.push(format!(
                    "beat '{}' is missing required pre-code 'camera_move'",
                    beat.id
                ));
            }
            if beat.typography_role.as_deref().map_or("", str::trim).is_empty() {
                violations.push(format!(
                    "beat '{}' is missing required pre-code 'typography_role'",
                    beat.id
                ));
            }
        }

        if is_static_beat(&beat.camera_regime, beat.camera_move.as_deref()) {
            consecutive_static += 1;
            if let Some(max_static) = dir.max_consecutive_static_beats
                && consecutive_static > max_static
            {
                violations.push(format!(
                    "beat '{}' causes {} consecutive static beats (brand '{}' limit: {})",
                    beat.id, consecutive_static, contract.brand_id, max_static
                ));
            }
        } else {
            consecutive_static = 0;
        }

        if let Some(lead) = contract.audio.as_ref().and_then(|a| a.visual_lead_f) {
            let min_lead = lead - 2;
            let max_lead = (lead + 2).min(0);
            if beat.visual_anticipation_lead_f < min_lead || beat.visual_anticipation_lead_f > max_lead {
                violations.push(format!(
                    "beat '{}' visual_anticipation_lead_f={} outside brand '{}' corridor [{}, {}]",
                    beat.id, beat.visual_anticipation_lead_f, contract.brand_id, min_lead, max_lead
                ));
            }
        }
        if matches!(
            beat.typography_role.as_deref().map(str::trim),
            Some("display_title" | "strike_twist")
        ) {
            hero_title_beats += 1;
        }
    }

    if let Some(max_hero) = dir.max_hero_title_beats
        && hero_title_beats > max_hero
    {
        violations.push(format!(
            "blueprint uses {hero_title_beats} hero title beats (display_title/strike_twist), exceeding brand '{}' max_hero_title_beats ({max_hero})",
            contract.brand_id
        ));
    }

    violations
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blueprint::{BlueprintError, EpisodeBlueprint, compile_blueprint_to_ir_with_brand};

    fn geoverum_contract() -> BrandContract {
        BrandContract {
            brand_id: "geoverum".to_string(),
            format: BrandFormatContract {
                width: 1080,
                height: 1920,
                fps: 30,
            },
            audio: Some(BrandAudioContract {
                visual_lead_f: Some(-4),
            }),
            directing: Some(BrandDirectingContract {
                max_beat_duration_s: Some(3.5),
                max_consecutive_static_beats: Some(1),
                max_focal_labels: Some(3),
                max_hero_title_beats: Some(2),
                require_beatboard_fields: true,
            }),
        }
    }

    fn valid_geoverum_blueprint() -> EpisodeBlueprint {
        serde_json::from_str(
            r##"{
                "episode_id": "geoverum-ep001-demo",
                "title": "Demo",
                "brand": "geoverum",
                "fps": 30,
                "width": 1080,
                "height": 1920,
                "styleframes": [
                    {"id": "sf1", "act_id": "a1", "description": "Hook"},
                    {"id": "sf2", "act_id": "a1", "description": "Mid"},
                    {"id": "sf3", "act_id": "a2", "description": "Payoff"}
                ],
                "color_script": [
                    {"act_id": "a1", "palette": "world_a", "primary_hex": "#083848", "accent_hex": "#FFEE00"},
                    {"act_id": "a2", "palette": "world_a", "primary_hex": "#083848", "accent_hex": "#2AA8FF"}
                ],
                "motion_language": {
                    "entrance_ease": "spring",
                    "exit_ease": "ease_in",
                    "spring_damping_ratio": 0.8,
                    "camera_rules": "tilted logarithmic dive"
                },
                "av_script": [
                    {"beat_id": "b1", "audio": "Hook line", "visual": "Dive into Caspian Sea"},
                    {"beat_id": "b2", "audio": "Twist line", "visual": "Padlock slams onto landlocked sea"}
                ],
                "asset_manifest": [
                    {"id": "caspian_geo", "kind": "geojson", "path": "media/caspian.geojson", "license": "Natural Earth"},
                    {"id": "padlock_png", "kind": "prop", "path": "media/padlock.png", "license": "generated"}
                ],
                "acts": [
                    {
                        "id": "a1",
                        "start_s": 0.0,
                        "end_s": 2.0,
                        "world": "world_a",
                        "transition_out": "camera_swoosh",
                        "value_shift": {
                            "story_value": "confusion_to_curiosity",
                            "start_charge": "negative",
                            "end_charge": "positive",
                            "turning_point_s": 1.0,
                            "information_gap": "Why is it called a sea?"
                        }
                    },
                    {
                        "id": "a2",
                        "start_s": 2.0,
                        "end_s": 4.0,
                        "world": "world_a",
                        "transition_out": "none",
                        "value_shift": {
                            "story_value": "assumption_to_truth",
                            "start_charge": "positive",
                            "end_charge": "negative",
                            "turning_point_s": 3.0,
                            "information_gap": "Completely landlocked"
                        }
                    }
                ],
                "beats": [
                    {
                        "id": "b1",
                        "act_id": "a1",
                        "start_s": 0.0,
                        "end_s": 2.0,
                        "world": "world_a",
                        "camera_regime": "fast_swoosh",
                        "pattern_interrupt_kind": "camera_dive",
                        "visual_anticipation_lead_f": -4,
                        "audio_prelap_f": -3,
                        "focal_labels_max": 2,
                        "visual_metaphor": "Satellite zoom dive with glowing sea title",
                        "camera_move": "dive_zoom",
                        "typography_role": "strike_twist",
                        "asset_refs": ["caspian_geo"],
                        "transition_out": "camera_swoosh"
                    },
                    {
                        "id": "b2",
                        "act_id": "a2",
                        "start_s": 2.0,
                        "end_s": 4.0,
                        "world": "world_a",
                        "camera_regime": "slow_drift",
                        "pattern_interrupt_kind": "prop_impact",
                        "visual_anticipation_lead_f": -4,
                        "audio_prelap_f": -3,
                        "focal_labels_max": 2,
                        "visual_metaphor": "Golden padlock slamming onto Caspian basin",
                        "camera_move": "tilted_orbit",
                        "typography_role": "territory_label",
                        "asset_refs": ["caspian_geo", "padlock_png"],
                        "transition_out": "none"
                    }
                ]
            }"##,
        )
        .expect("valid blueprint json")
    }

    #[test]
    fn valid_geoverum_beatboard_compiles_cleanly() {
        let bp = valid_geoverum_blueprint();
        let ir = compile_blueprint_to_ir_with_brand(&bp, Some(&geoverum_contract()))
            .expect("valid Geoverum beatboard should pass");
        assert_eq!(ir.beats.len(), 2);
    }

    #[test]
    fn rejects_missing_beatboard_fields_consecutive_static_and_unknown_asset_ref() {
        let mut bad_asset = valid_geoverum_blueprint();
        bad_asset.beats[0].asset_refs.push("nonexistent_prop".to_string());
        let err = compile_blueprint_to_ir_with_brand(&bad_asset, Some(&geoverum_contract())).unwrap_err();
        assert!(matches!(err, BlueprintError::UnknownAssetReference { .. }), "{err}");

        let mut bad_dir = valid_geoverum_blueprint();
        bad_dir.beats[0].visual_metaphor = None;
        bad_dir.beats[0].camera_move = Some("settle_hold".to_string());
        bad_dir.beats[1].camera_move = Some("settle_hold".to_string());
        let err = compile_blueprint_to_ir_with_brand(&bad_dir, Some(&geoverum_contract())).unwrap_err();
        match err {
            BlueprintError::BrandDirectingViolation(vs) => {
                assert!(vs.iter().any(|v| v.contains("visual_metaphor")), "{vs:?}");
                assert!(vs.iter().any(|v| v.contains("consecutive static beats")), "{vs:?}");
            }
            other => panic!("expected BrandDirectingViolation, got {other}"),
        }

        // Hero title spam (> max_hero_title_beats) must be blocked before coding
        let mut spam_titles = valid_geoverum_blueprint();
        spam_titles.beats[0].typography_role = Some("display_title".to_string());
        spam_titles.beats[1].typography_role = Some("display_title".to_string());
        let mut strict_contract = geoverum_contract();
        strict_contract.directing.as_mut().unwrap().max_hero_title_beats = Some(1);
        let err = compile_blueprint_to_ir_with_brand(&spam_titles, Some(&strict_contract)).unwrap_err();
        match err {
            BlueprintError::BrandDirectingViolation(vs) => {
                assert!(vs.iter().any(|v| v.contains("max_hero_title_beats")), "{vs:?}");
            }
            other => panic!("expected BrandDirectingViolation for hero title spam, got {other}"),
        }
    }
}
