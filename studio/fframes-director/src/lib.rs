//! Brand-neutral timeline Intermediate Representation (IR) and deterministic runtime for `fframes`.

pub mod blueprint;
pub mod brand_contract;
pub mod ir;
pub mod otio;
pub mod rational_time;
pub mod runtime;

pub use blueprint::{
    AssetEntry, AvScriptRow, BlueprintAct, BlueprintBeat, BlueprintError, ColorScriptBand,
    EpisodeBlueprint, MotionLanguageSpec, StyleframeSpec, VisualSignature,
    compile_blueprint_to_ir, compile_blueprint_to_ir_with_brand,
};
pub use brand_contract::{
    BrandAudioContract, BrandContract, BrandContractError, BrandDirectingContract,
    BrandFormatContract, validate_blueprint_against_brand,
};
pub use ir::{
    AxisSide, CadenceLimits, CausalityLink, CutKind, DEFAULT_BRAND, DirectorTimeline, EditGrammar,
    EditorialBeat, IrValidationError, NarrativeValueShift, ShotSize, SpineAct, StoryCharge,
};
pub use otio::{
    AudioStemSpec, MediaAssetSpec, OtioExportConfig, OtioExportError, OtioMarkerColor,
    OtioPathMode, OtioTimeline, SplitGranularity, build_otio_timeline, format_target_url,
    validate_otio_config,
};
pub use rational_time::{RationalTime, RationalTimeError, TimeRange};
pub use runtime::{ActSceneWindow, BeatWindow, CompileError, CompiledTimeline};
