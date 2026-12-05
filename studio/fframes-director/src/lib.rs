//! Brand-neutral timeline Intermediate Representation (IR) and deterministic runtime for `fframes`.

pub mod ir;
pub mod otio;
pub mod rational_time;
pub mod runtime;

pub use ir::{
    CadenceLimits, DirectorTimeline, EditorialBeat, IrValidationError, NarrativeValueShift,
    SpineAct, StoryCharge,
};
pub use otio::{
    AudioStemSpec, MediaAssetSpec, OtioExportConfig, OtioExportError, OtioMarkerColor,
    OtioPathMode, OtioTimeline, SplitGranularity, build_otio_timeline, format_target_url,
    validate_otio_config,
};
pub use rational_time::{RationalTime, RationalTimeError, TimeRange};
pub use runtime::{ActSceneWindow, BeatWindow, CompileError, CompiledTimeline};
