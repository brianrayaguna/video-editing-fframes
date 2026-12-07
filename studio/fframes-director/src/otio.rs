//! Pure-Rust `OpenTimelineIO` (OTIO v0.18) JSON serializer for `DaVinci` Resolve handoff.
//!
//! Translates a validated [`CompiledTimeline`] + [`DirectorTimeline`] into an OTIO v0.18
//! `Timeline.1` graph with cut-split video clips (`V1` clean plate / master, optional `V2`
//! alpha overlay), synchronized audio stems (`A1..An`), and Resolve-compatible `Marker.2`
//! editorial annotations.

use crate::ir::DirectorTimeline;
use crate::runtime::CompiledTimeline;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use thiserror::Error;

const DEFAULT_MEDIA_KEY: &str = "DEFAULT_MEDIA";

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OtioExportError {
    #[error("video track '{track}' available_frames ({available}) is shorter than timeline ({required})")]
    MediaShorterThanTimeline {
        track: String,
        available: usize,
        required: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SplitGranularity {
    #[default]
    Act,
    Beat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OtioPathMode {
    /// Relative `media/<filename>` paths for portable `.otiod` / `.otioz` bundles.
    #[default]
    RelativeBundle,
    /// Percent-encoded `file:///...` absolute URI paths for standalone `.otio` files.
    FileUrl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OtioMarkerColor {
    Red,
    Pink,
    Orange,
    Yellow,
    Green,
    Cyan,
    Blue,
    Purple,
    Magenta,
    Black,
    White,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaAssetSpec {
    /// Filesystem path or relative bundle path (e.g., `media/v1_master.mov`).
    pub path: String,
    /// Exact available duration in timeline frames (defaults to `CompiledTimeline::total_frames()`).
    pub available_frames: Option<usize>,
    /// Optional display name in the NLE media pool.
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioStemSpec {
    /// Track display name (e.g., `A1_Voice`, `A2_Music`, `A3_SFX`).
    pub track_name: String,
    /// Filesystem path or relative bundle path.
    pub path: String,
    /// Optional start frame on the timeline (inserts a leading `Gap.1` when `> 0`).
    pub start_frame: usize,
    /// Optional explicit clip duration in timeline frames (clamped to `available_frames` when known).
    pub duration_frames: Option<usize>,
    /// Optional exact available media duration in timeline frames.
    pub available_frames: Option<usize>,
    /// Whether the audio track is enabled by default in the NLE.
    pub enabled: bool,
}

impl AudioStemSpec {
    pub fn new(track_name: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            track_name: track_name.into(),
            path: path.into(),
            start_frame: 0,
            duration_frames: None,
            available_frames: None,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OtioExportConfig {
    pub split_by: SplitGranularity,
    pub path_mode: OtioPathMode,
    /// Timeline start timecode offset in frames (`0` = `00:00:00:00`, `3600 * fps` = `01:00:00:00`).
    pub global_start_frame: i64,
    /// Primary video track (`V1`): clean plate or full master.
    pub video_master: Option<MediaAssetSpec>,
    /// Optional secondary video track (`V2`): `ProRes` 4444 alpha overlay (typography/captions).
    pub overlay_alpha: Option<MediaAssetSpec>,
    /// Synchronized audio stems (`A1..An`).
    pub audio_stems: Vec<AudioStemSpec>,
    /// Emit Resolve-compatible `Transition.1` (`SMPTE_Dissolve`) between adjacent clips on dissolve cuts.
    #[serde(default)]
    pub emit_transitions: bool,
    /// Total dissolve length in frames (split symmetrically into `in_offset` and `out_offset`).
    #[serde(default = "default_dissolve_frames")]
    pub default_dissolve_frames: i64,
}

const fn default_dissolve_frames() -> i64 {
    12
}

impl Default for OtioExportConfig {
    fn default() -> Self {
        Self {
            split_by: SplitGranularity::Act,
            path_mode: OtioPathMode::RelativeBundle,
            global_start_frame: 0,
            video_master: None,
            overlay_alpha: None,
            audio_stems: Vec::new(),
            emit_transitions: false,
            default_dissolve_frames: default_dissolve_frames(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioRationalTime {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub rate: f64,
    pub value: f64,
}

impl OtioRationalTime {
    pub fn new(value: f64, rate: f64) -> Self {
        Self {
            schema: "RationalTime.1".to_string(),
            rate,
            value,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioTimeRange {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub start_time: OtioRationalTime,
    pub duration: OtioRationalTime,
}

impl OtioTimeRange {
    pub fn from_frames(start_frame: usize, duration_frames: usize, fps: u32) -> Self {
        let rate = f64::from(fps);
        Self {
            schema: "TimeRange.1".to_string(),
            start_time: OtioRationalTime::new(start_frame as f64, rate),
            duration: OtioRationalTime::new(duration_frames as f64, rate),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioMarker {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub name: String,
    pub color: OtioMarkerColor,
    pub comment: String,
    pub marked_range: OtioTimeRange,
    pub metadata: Map<String, Value>,
}

impl OtioMarker {
    pub fn new(
        name: impl Into<String>,
        color: OtioMarkerColor,
        comment: impl Into<String>,
        marked_range: OtioTimeRange,
        metadata: Map<String, Value>,
    ) -> Self {
        Self {
            schema: "Marker.2".to_string(),
            name: name.into(),
            color,
            comment: comment.into(),
            marked_range,
            metadata,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioExternalReference {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub name: String,
    pub target_url: String,
    pub available_range: Option<OtioTimeRange>,
    pub available_image_bounds: Option<Value>,
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioMissingReference {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub name: String,
    pub available_range: Option<OtioTimeRange>,
    pub available_image_bounds: Option<Value>,
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OtioMediaReference {
    External(OtioExternalReference),
    Missing(OtioMissingReference),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioClip {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub name: String,
    pub source_range: OtioTimeRange,
    pub effects: Vec<Value>,
    pub markers: Vec<OtioMarker>,
    pub enabled: bool,
    pub media_references: BTreeMap<String, OtioMediaReference>,
    pub active_media_reference_key: String,
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioGap {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub name: String,
    pub source_range: OtioTimeRange,
    pub effects: Vec<Value>,
    pub markers: Vec<OtioMarker>,
    pub enabled: bool,
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioTransition {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub name: String,
    pub transition_type: String,
    pub in_offset: OtioRationalTime,
    pub out_offset: OtioRationalTime,
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OtioTrackItem {
    Clip(OtioClip),
    Gap(OtioGap),
    Transition(OtioTransition),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioTrack {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub name: String,
    pub kind: String,
    pub source_range: Option<OtioTimeRange>,
    pub effects: Vec<Value>,
    pub markers: Vec<OtioMarker>,
    pub enabled: bool,
    pub children: Vec<OtioTrackItem>,
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioStack {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub name: String,
    pub source_range: Option<OtioTimeRange>,
    pub effects: Vec<Value>,
    pub markers: Vec<OtioMarker>,
    pub enabled: bool,
    pub children: Vec<OtioTrack>,
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OtioTimeline {
    #[serde(rename = "OTIO_SCHEMA")]
    pub schema: String,
    pub name: String,
    pub global_start_time: Option<OtioRationalTime>,
    pub tracks: OtioStack,
    pub metadata: Map<String, Value>,
}

/// Formats a media path for `ExternalReference.target_url` according to [`OtioPathMode`].
pub fn format_target_url(raw_path: &str, mode: OtioPathMode) -> String {
    match mode {
        OtioPathMode::RelativeBundle => {
            if raw_path.starts_with("media/") {
                percent_encode_path(raw_path)
            } else {
                let file_name = std::path::Path::new(raw_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(raw_path);
                format!("media/{}", percent_encode_path(file_name))
            }
        }
        OtioPathMode::FileUrl => {
            if raw_path.starts_with("file://") {
                raw_path.to_string()
            } else {
                let normalized = raw_path.replace('\\', "/");
                let encoded = percent_encode_path(&normalized);
                if encoded.starts_with('/') {
                    format!("file://{encoded}")
                } else {
                    format!("file:///{encoded}")
                }
            }
        }
    }
}

fn percent_encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        let is_unreserved = byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'/' | b':');
        if is_unreserved {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Validates that any explicit video `available_frames` covers the entire timeline without overrun.
pub fn validate_otio_config(
    compiled: &CompiledTimeline,
    config: &OtioExportConfig,
) -> Result<(), OtioExportError> {
    let required = compiled.total_frames();
    if let Some(spec) = &config.video_master
        && let Some(available) = spec.available_frames
        && available < required
    {
        return Err(OtioExportError::MediaShorterThanTimeline {
            track: "V1".to_string(),
            available,
            required,
        });
    }
    if let Some(spec) = &config.overlay_alpha
        && let Some(available) = spec.available_frames
        && available < required
    {
        return Err(OtioExportError::MediaShorterThanTimeline {
            track: "V2".to_string(),
            available,
            required,
        });
    }
    Ok(())
}

fn make_media_reference(
    asset: Option<&MediaAssetSpec>,
    fallback_name: &str,
    default_available_frames: usize,
    fps: u32,
    path_mode: OtioPathMode,
) -> OtioMediaReference {
    match asset {
        Some(spec) => {
            let avail_frames = spec.available_frames.unwrap_or(default_available_frames);
            let display_name = spec
                .name
                .clone()
                .or_else(|| {
                    std::path::Path::new(&spec.path)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(ToString::to_string)
                })
                .unwrap_or_else(|| fallback_name.to_string());
            OtioMediaReference::External(OtioExternalReference {
                schema: "ExternalReference.1".to_string(),
                name: display_name,
                target_url: format_target_url(&spec.path, path_mode),
                available_range: Some(OtioTimeRange::from_frames(0, avail_frames, fps)),
                available_image_bounds: None,
                metadata: Map::new(),
            })
        }
        None => OtioMediaReference::Missing(OtioMissingReference {
            schema: "MissingReference.1".to_string(),
            name: fallback_name.to_string(),
            available_range: Some(OtioTimeRange::from_frames(0, default_available_frames, fps)),
            available_image_bounds: None,
            metadata: Map::new(),
        }),
    }
}

fn make_clip(
    name: String,
    start_frame: usize,
    duration_frames: usize,
    fps: u32,
    media_ref: OtioMediaReference,
    markers: Vec<OtioMarker>,
    metadata: Map<String, Value>,
) -> OtioClip {
    let mut media_references = BTreeMap::new();
    media_references.insert(DEFAULT_MEDIA_KEY.to_string(), media_ref);
    OtioClip {
        schema: "Clip.2".to_string(),
        name,
        source_range: OtioTimeRange::from_frames(start_frame, duration_frames, fps),
        effects: Vec::new(),
        markers,
        enabled: true,
        media_references,
        active_media_reference_key: DEFAULT_MEDIA_KEY.to_string(),
        metadata,
    }
}

fn is_dissolve_transition(name: &str) -> bool {
    matches!(
        name.trim().to_ascii_lowercase().as_str(),
        "cross_dissolve" | "dissolve" | "crossfade"
    )
}

fn make_smpte_dissolve(
    name: String,
    prev_available: usize,
    next_available: usize,
    requested_total: i64,
    fps: u32,
) -> Option<(OtioTransition, usize, usize)> {
    if requested_total < 2 {
        return None;
    }
    let req = requested_total as usize;
    let req_in = req / 2;
    let req_out = req - req_in;
    // Cap each side to at most half the neighbor's remaining unconsumed duration so consecutive transitions never overlap.
    let in_f = req_in.min(prev_available / 2);
    let out_f = req_out.min(next_available / 2);
    if in_f == 0 || out_f == 0 {
        return None;
    }
    let rate = f64::from(fps);
    let tr = OtioTransition {
        schema: "Transition.1".to_string(),
        name,
        transition_type: "SMPTE_Dissolve".to_string(),
        in_offset: OtioRationalTime::new(in_f as f64, rate),
        out_offset: OtioRationalTime::new(out_f as f64, rate),
        metadata: Map::new(),
    };
    Some((tr, in_f, out_f))
}

fn build_video_track(
    track_name: &str,
    compiled: &CompiledTimeline,
    timeline: &DirectorTimeline,
    asset: Option<&MediaAssetSpec>,
    config: &OtioExportConfig,
    include_beat_markers: bool,
) -> OtioTrack {
    let fps = compiled.fps;
    let total_frames = compiled.total_frames();
    let media_ref = make_media_reference(asset, track_name, total_frames, fps, config.path_mode);

    let mut children = Vec::new();
    let mut track_markers = Vec::new();

    match config.split_by {
        SplitGranularity::Act => {
            let acts = compiled.act_windows();
            let mut prev_consumed_out = 0usize;
            for (idx, act_win) in acts.iter().enumerate() {
                let raw_act = timeline.acts.get(idx);
                let mut clip_meta = Map::new();
                let mut director_meta = Map::new();
                director_meta.insert("act_id".to_string(), json!(act_win.id));
                director_meta.insert("world".to_string(), json!(act_win.world));
                director_meta.insert("transition_out".to_string(), json!(act_win.transition_out));
                if let Some(act) = raw_act {
                    director_meta.insert("value_shift".to_string(), json!(act.value_shift));
                }
                clip_meta.insert("fframes_director".to_string(), Value::Object(director_meta));

                children.push(OtioTrackItem::Clip(make_clip(
                    format!("{}_{}", act_win.id, act_win.world),
                    act_win.start_frame,
                    act_win.duration_frames(),
                    fps,
                    media_ref.clone(),
                    Vec::new(),
                    clip_meta,
                )));

                let prev_avail = act_win.duration_frames().saturating_sub(prev_consumed_out);
                prev_consumed_out = 0;
                if config.emit_transitions
                    && is_dissolve_transition(&act_win.transition_out)
                    && let Some(next_act) = acts.get(idx + 1)
                    && next_act.start_frame == act_win.end_frame
                    && let Some((tr, _in_f, out_f)) = make_smpte_dissolve(
                        format!("dissolve_{}_to_{}", act_win.id, next_act.id),
                        prev_avail,
                        next_act.duration_frames(),
                        config.default_dissolve_frames,
                        fps,
                    )
                {
                    prev_consumed_out = out_f;
                    children.push(OtioTrackItem::Transition(tr));
                }
            }

            if include_beat_markers {
                for beat in compiled.beat_windows() {
                    let mut m_meta = Map::new();
                    m_meta.insert("beat_id".to_string(), json!(beat.id));
                    m_meta.insert("act_id".to_string(), json!(beat.act_id));
                    m_meta.insert("camera_regime".to_string(), json!(beat.camera_regime));
                    m_meta.insert("audio_prelap_f".to_string(), json!(beat.audio_prelap_f));
                    m_meta.insert("frozen".to_string(), json!(beat.frozen));
                    let color = if beat.frozen {
                        OtioMarkerColor::Green
                    } else {
                        OtioMarkerColor::Cyan
                    };
                    track_markers.push(OtioMarker::new(
                        beat.id.clone(),
                        color,
                        format!(
                            "act={} | world={} | regime={} | prelap={}f",
                            beat.act_id, beat.world, beat.camera_regime, beat.audio_prelap_f
                        ),
                        OtioTimeRange::from_frames(beat.start_frame, 1, fps),
                        m_meta,
                    ));
                }
            }
        }
        SplitGranularity::Beat => {
            let mut cursor = 0usize;
            let mut prev_consumed_out = 0usize;
            let beats = compiled.beat_windows();
            let raw_by_id: BTreeMap<&str, &str> = timeline
                .beats
                .iter()
                .map(|b| (b.id.as_str(), b.transition_out.as_str()))
                .collect();
            for (idx, beat) in beats.iter().enumerate() {
                if beat.start_frame > cursor {
                    prev_consumed_out = 0;
                    children.push(OtioTrackItem::Gap(OtioGap {
                        schema: "Gap.1".to_string(),
                        name: format!("gap_{cursor}_{}", beat.start_frame),
                        source_range: OtioTimeRange::from_frames(
                            0,
                            beat.start_frame - cursor,
                            fps,
                        ),
                        effects: Vec::new(),
                        markers: Vec::new(),
                        enabled: true,
                        metadata: Map::new(),
                    }));
                }

                let dur = beat.end_frame.saturating_sub(beat.start_frame);
                let mut clip_meta = Map::new();
                clip_meta.insert(
                    "fframes_director".to_string(),
                    json!({
                        "beat_id": beat.id,
                        "act_id": beat.act_id,
                        "world": beat.world,
                        "camera_regime": beat.camera_regime,
                        "visual_anticipation_lead_f": beat.visual_anticipation_lead_f,
                        "audio_prelap_f": beat.audio_prelap_f,
                        "frozen": beat.frozen,
                    }),
                );

                children.push(OtioTrackItem::Clip(make_clip(
                    format!("{}_{}", beat.id, beat.world),
                    beat.start_frame,
                    dur,
                    fps,
                    media_ref.clone(),
                    Vec::new(),
                    clip_meta,
                )));

                let prev_avail = dur.saturating_sub(prev_consumed_out);
                prev_consumed_out = 0;
                let trans_out = raw_by_id.get(beat.id.as_str()).copied().unwrap_or("none");
                if config.emit_transitions
                    && is_dissolve_transition(trans_out)
                    && let Some(next_beat) = beats.get(idx + 1)
                    && next_beat.start_frame == beat.end_frame
                    && let Some((tr, _in_f, out_f)) = make_smpte_dissolve(
                        format!("dissolve_{}_to_{}", beat.id, next_beat.id),
                        prev_avail,
                        next_beat.end_frame.saturating_sub(next_beat.start_frame),
                        config.default_dissolve_frames,
                        fps,
                    )
                {
                    prev_consumed_out = out_f;
                    children.push(OtioTrackItem::Transition(tr));
                }
                cursor = beat.end_frame;
            }

            if cursor < total_frames {
                children.push(OtioTrackItem::Gap(OtioGap {
                    schema: "Gap.1".to_string(),
                    name: format!("gap_{cursor}_{total_frames}"),
                    source_range: OtioTimeRange::from_frames(0, total_frames - cursor, fps),
                    effects: Vec::new(),
                    markers: Vec::new(),
                    enabled: true,
                    metadata: Map::new(),
                }));
            }
        }
    }

    OtioTrack {
        schema: "Track.1".to_string(),
        name: track_name.to_string(),
        kind: "Video".to_string(),
        source_range: None,
        effects: Vec::new(),
        markers: track_markers,
        enabled: true,
        children,
        metadata: Map::new(),
    }
}

fn build_audio_track(
    stem: &AudioStemSpec,
    total_frames: usize,
    fps: u32,
    path_mode: OtioPathMode,
) -> OtioTrack {
    let mut children = Vec::new();
    if stem.start_frame > 0 {
        children.push(OtioTrackItem::Gap(OtioGap {
            schema: "Gap.1".to_string(),
            name: format!("{}_lead_in", stem.track_name),
            source_range: OtioTimeRange::from_frames(0, stem.start_frame, fps),
            effects: Vec::new(),
            markers: Vec::new(),
            enabled: true,
            metadata: Map::new(),
        }));
    }

    let remaining = total_frames.saturating_sub(stem.start_frame);
    let requested = stem.duration_frames.unwrap_or(remaining);
    if requested == 0 || stem.available_frames == Some(0) {
        return OtioTrack {
            schema: "Track.1".to_string(),
            name: stem.track_name.clone(),
            kind: "Audio".to_string(),
            source_range: None,
            effects: Vec::new(),
            markers: Vec::new(),
            enabled: stem.enabled,
            children,
            metadata: Map::new(),
        };
    }
    let (dur, avail) = match stem.available_frames {
        Some(avail_f) => (requested.min(avail_f), avail_f),
        None => (requested, requested),
    };

    let asset = MediaAssetSpec {
        path: stem.path.clone(),
        available_frames: Some(avail),
        name: Some(stem.track_name.clone()),
    };
    let media_ref = make_media_reference(Some(&asset), &stem.track_name, avail, fps, path_mode);

    let mut clip_meta = Map::new();
    clip_meta.insert(
        "fframes_director".to_string(),
        json!({ "audio_stem": stem.track_name }),
    );
    children.push(OtioTrackItem::Clip(make_clip(
        stem.track_name.clone(),
        0,
        dur,
        fps,
        media_ref,
        Vec::new(),
        clip_meta,
    )));

    OtioTrack {
        schema: "Track.1".to_string(),
        name: stem.track_name.clone(),
        kind: "Audio".to_string(),
        source_range: None,
        effects: Vec::new(),
        markers: Vec::new(),
        enabled: stem.enabled,
        children,
        metadata: Map::new(),
    }
}

/// Compiles a validated [`CompiledTimeline`] + [`DirectorTimeline`] into an OTIO v0.18 [`OtioTimeline`].
pub fn build_otio_timeline(
    compiled: &CompiledTimeline,
    timeline: &DirectorTimeline,
    config: &OtioExportConfig,
) -> OtioTimeline {
    let fps = compiled.fps;
    let total_frames = compiled.total_frames();
    let mut tracks = Vec::new();

    let v1_name = if config.overlay_alpha.is_some() {
        "V1_CleanPlate"
    } else {
        "V1_Master"
    };
    tracks.push(build_video_track(
        v1_name,
        compiled,
        timeline,
        config.video_master.as_ref(),
        config,
        true,
    ));

    if let Some(overlay) = config.overlay_alpha.as_ref() {
        tracks.push(build_video_track(
            "V2_Overlay_Alpha",
            compiled,
            timeline,
            Some(overlay),
            config,
            false,
        ));
    }

    for stem in &config.audio_stems {
        tracks.push(build_audio_track(stem, total_frames, fps, config.path_mode));
    }

    // Place Act boundaries (BLUE) and Narrative Turning Points (RED) on Stack.1 so DaVinci
    // Resolve reliably imports them as Timeline Markers in both Act and Beat split modes without
    // duplicating markers across tracks.
    let mut stack_markers = Vec::new();
    for (idx, act_win) in compiled.act_windows().iter().enumerate() {
        let mut m_meta = Map::new();
        m_meta.insert("act_id".to_string(), json!(act_win.id));
        m_meta.insert("world".to_string(), json!(act_win.world));
        stack_markers.push(OtioMarker::new(
            format!("ACT: {}", act_win.id),
            OtioMarkerColor::Blue,
            format!("world={} | out={}", act_win.world, act_win.transition_out),
            OtioTimeRange::from_frames(act_win.start_frame, 1, fps),
            m_meta,
        ));

        if let Some(act) = timeline.acts.get(idx) {
            let tp_global = (act.value_shift.turning_point_s * f64::from(fps)).round();
            if tp_global >= 0.0 {
                let tp_frame = tp_global as usize;
                if tp_frame >= act_win.start_frame && tp_frame < act_win.end_frame {
                    let mut tp_meta = Map::new();
                    tp_meta.insert("act_id".to_string(), json!(act.id));
                    tp_meta.insert(
                        "story_value".to_string(),
                        json!(act.value_shift.story_value),
                    );
                    stack_markers.push(OtioMarker::new(
                        format!("TP: {}", act.id),
                        OtioMarkerColor::Red,
                        format!(
                            "{} ({:?} -> {:?}) | {}",
                            act.value_shift.story_value,
                            act.value_shift.start_charge,
                            act.value_shift.end_charge,
                            act.value_shift.information_gap
                        ),
                        OtioTimeRange::from_frames(tp_frame, 1, fps),
                        tp_meta,
                    ));
                }
            }
        }
    }

    let mut timeline_meta = Map::new();
    timeline_meta.insert(
        "fframes_director".to_string(),
        json!({
            "episode_id": compiled.episode_id,
            "brand": compiled.brand,
            "width": compiled.width,
            "height": compiled.height,
            "fps": compiled.fps,
            "total_frames": total_frames,
            "split_by": config.split_by,
        }),
    );

    OtioTimeline {
        schema: "Timeline.1".to_string(),
        name: compiled.episode_id.clone(),
        global_start_time: Some(OtioRationalTime::new(
            config.global_start_frame as f64,
            f64::from(fps),
        )),
        tracks: OtioStack {
            schema: "Stack.1".to_string(),
            name: "tracks".to_string(),
            source_range: None,
            effects: Vec::new(),
            markers: stack_markers,
            enabled: true,
            children: tracks,
            metadata: Map::new(),
        },
        metadata: timeline_meta,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{EditorialBeat, NarrativeValueShift, SpineAct, StoryCharge};
    use crate::rational_time::{RationalTime, TimeRange};

    fn sample_timeline() -> DirectorTimeline {
        let rt = |v| RationalTime::new(v, 30).unwrap();
        DirectorTimeline {
            episode_id: "geoverum-ep002-zona-waktu-1988".to_string(),
            brand: "geoverum".to_string(),
            fps: 30,
            width: 1080,
            height: 1920,
            acts: vec![
                SpineAct {
                    id: "act1_hook".to_string(),
                    range: TimeRange {
                        start: rt(0),
                        duration: rt(90),
                    },
                    world: "satellite".to_string(),
                    value_shift: NarrativeValueShift {
                        story_value: "paradox".to_string(),
                        start_charge: StoryCharge::Positive,
                        end_charge: StoryCharge::Negative,
                        turning_point_s: 1.5,
                        information_gap: "Why is Bali ahead of Pontianak?".to_string(),
                    },
                    transition_out: "white_bar_wipe".to_string(),
                    causality: None,
                    color_script_palette: None,
                },
                SpineAct {
                    id: "act2_reveal".to_string(),
                    range: TimeRange {
                        start: rt(90),
                        duration: rt(90),
                    },
                    world: "parchment_1963".to_string(),
                    value_shift: NarrativeValueShift {
                        story_value: "clarity".to_string(),
                        start_charge: StoryCharge::Negative,
                        end_charge: StoryCharge::Positive,
                        turning_point_s: 4.5,
                        information_gap: "Keppres 41/1987 shifted borders".to_string(),
                    },
                    transition_out: "none".to_string(),
                    causality: None,
                    color_script_palette: None,
                },
            ],
            beats: vec![
                EditorialBeat {
                    id: "b01".to_string(),
                    act_id: "act1_hook".to_string(),
                    range: TimeRange {
                        start: rt(0),
                        duration: rt(45),
                    },
                    world: "satellite".to_string(),
                    camera_regime: "hold_micro_creep".to_string(),
                    pattern_interrupt_kind: "camera_swoosh".to_string(),
                    visual_anticipation_lead_f: -3,
                    audio_prelap_f: -4,
                    focal_labels_max: 2,
                    narration_anchor_word: Some("Bali".to_string()),
                    transition_out: "cut".to_string(),
                    frozen: false,
                    edit_grammar: None,
                },
                EditorialBeat {
                    id: "b02".to_string(),
                    act_id: "act1_hook".to_string(),
                    range: TimeRange {
                        start: rt(45),
                        duration: rt(45),
                    },
                    world: "satellite".to_string(),
                    camera_regime: "whip_pan".to_string(),
                    pattern_interrupt_kind: "white_bar_wipe".to_string(),
                    visual_anticipation_lead_f: -3,
                    audio_prelap_f: -4,
                    focal_labels_max: 3,
                    narration_anchor_word: Some("Pontianak".to_string()),
                    transition_out: "white_bar_wipe".to_string(),
                    frozen: true,
                    edit_grammar: None,
                },
                EditorialBeat {
                    id: "b03".to_string(),
                    act_id: "act2_reveal".to_string(),
                    range: TimeRange {
                        start: rt(90),
                        duration: rt(90),
                    },
                    world: "parchment_1963".to_string(),
                    camera_regime: "slow_drift".to_string(),
                    pattern_interrupt_kind: "color_world_shift".to_string(),
                    visual_anticipation_lead_f: -3,
                    audio_prelap_f: -3,
                    focal_labels_max: 2,
                    narration_anchor_word: Some("1988".to_string()),
                    transition_out: "none".to_string(),
                    frozen: false,
                    edit_grammar: None,
                },
            ],
        }
    }

    #[test]
    fn act_split_multi_layer_bundle_roundtrips_json_and_clamps_audio() {
        let tl = sample_timeline();
        let compiled = CompiledTimeline::from_timeline(&tl).unwrap();
        let cfg = OtioExportConfig {
            split_by: SplitGranularity::Act,
            path_mode: OtioPathMode::RelativeBundle,
            global_start_frame: 0,
            video_master: Some(MediaAssetSpec {
                path: "/tmp/render/v1 clean plate.mov".to_string(),
                available_frames: Some(180),
                name: None,
            }),
            overlay_alpha: Some(MediaAssetSpec {
                path: "/tmp/render/v2_overlay_alpha.mov".to_string(),
                available_frames: Some(180),
                name: None,
            }),
            audio_stems: vec![
                AudioStemSpec {
                    available_frames: Some(140), // shorter than 180f timeline -> must clamp!
                    ..AudioStemSpec::new("A1_Voice", "/tmp/render/a1_voice.wav")
                },
                AudioStemSpec {
                    start_frame: 15,
                    ..AudioStemSpec::new("A2_SFX", "/tmp/render/a2_sfx.wav")
                },
            ],
            ..Default::default()
        };

        validate_otio_config(&compiled, &cfg).unwrap();
        let otio = build_otio_timeline(&compiled, &tl, &cfg);
        let raw_json = serde_json::to_string_pretty(&otio).unwrap();
        let reparsed: OtioTimeline = serde_json::from_str(&raw_json).unwrap();
        assert_eq!(reparsed, otio);

        // Stack has 2 Act markers (BLUE) + 2 Turning Point markers (RED) = 4
        assert_eq!(otio.tracks.markers.len(), 4);
        assert_eq!(otio.tracks.children.len(), 4);

        let v1 = &otio.tracks.children[0];
        assert_eq!(v1.name, "V1_CleanPlate");
        assert_eq!(v1.children.len(), 2);
        assert_eq!(v1.markers.len(), 3); // 3 beat markers

        let sum_v1_frames: f64 = v1
            .children
            .iter()
            .map(|item| match item {
                OtioTrackItem::Clip(c) => c.source_range.duration.value,
                OtioTrackItem::Gap(g) => g.source_range.duration.value,
                OtioTrackItem::Transition(_) => 0.0,
            })
            .sum();
        assert_eq!(sum_v1_frames as usize, compiled.total_frames());

        if let OtioTrackItem::Clip(first_clip) = &v1.children[0] {
            match first_clip.media_references.get(DEFAULT_MEDIA_KEY).unwrap() {
                OtioMediaReference::External(ext) => {
                    assert_eq!(ext.target_url, "media/v1%20clean%20plate.mov");
                    assert_eq!(ext.available_range.as_ref().unwrap().duration.value, 180.0);
                }
                OtioMediaReference::Missing(_) => panic!("expected external reference"),
            }
        } else {
            panic!("expected Clip.2");
        }

        // Verify audio stem clamped to available_frames (140) instead of overrunning to 180
        let a1 = &otio.tracks.children[2];
        if let OtioTrackItem::Clip(voice_clip) = &a1.children[0] {
            assert_eq!(voice_clip.source_range.duration.value, 140.0);
        } else {
            panic!("expected audio Clip.2");
        }
    }

    #[test]
    fn beat_split_has_no_duplicate_markers_and_rejects_short_video() {
        let tl = sample_timeline();
        let compiled = CompiledTimeline::from_timeline(&tl).unwrap();

        let short_cfg = OtioExportConfig {
            video_master: Some(MediaAssetSpec {
                path: "/tmp/short.mov".to_string(),
                available_frames: Some(120),
                name: None,
            }),
            ..Default::default()
        };
        assert!(matches!(
            validate_otio_config(&compiled, &short_cfg),
            Err(OtioExportError::MediaShorterThanTimeline {
                available: 120,
                required: 180,
                ..
            })
        ));

        let cfg = OtioExportConfig {
            split_by: SplitGranularity::Beat,
            path_mode: OtioPathMode::FileUrl,
            global_start_frame: 108_000,
            video_master: None,
            overlay_alpha: None,
            audio_stems: Vec::new(),
            ..Default::default()
        };

        let otio = build_otio_timeline(&compiled, &tl, &cfg);
        assert_eq!(otio.global_start_time.as_ref().unwrap().value, 108_000.0);
        // Act + TP markers live exclusively on Stack.1; V1 track has zero duplicate markers.
        assert_eq!(otio.tracks.markers.len(), 4);
        assert_eq!(otio.tracks.children[0].markers.len(), 0);

        let v1 = &otio.tracks.children[0];
        assert_eq!(v1.name, "V1_Master");
        assert_eq!(v1.children.len(), 3);
        if let OtioTrackItem::Clip(clip) = &v1.children[0] {
            assert!(matches!(
                clip.media_references.get(DEFAULT_MEDIA_KEY),
                Some(OtioMediaReference::Missing(_))
            ));
        }

        assert_eq!(
            format_target_url("/Users/test/My Video.mov", OtioPathMode::FileUrl),
            "file:///Users/test/My%20Video.mov"
        );
    }

    #[test]
    fn otio_emits_resolve_compatible_smpte_dissolve_and_audio_stem_offsets() {
        let mut tl = sample_timeline();
        tl.acts[0].transition_out = "cross_dissolve".to_string();
        let compiled = CompiledTimeline::from_timeline(&tl).unwrap();
        let mut stem = AudioStemSpec::new("A1_Voice", "/tmp/vo.wav");
        stem.start_frame = 30;
        stem.duration_frames = Some(60);
        stem.enabled = false;

        let cfg = OtioExportConfig {
            split_by: SplitGranularity::Act,
            emit_transitions: true,
            default_dissolve_frames: 12,
            audio_stems: vec![stem],
            ..Default::default()
        };
        let otio = build_otio_timeline(&compiled, &tl, &cfg);
        let v1 = &otio.tracks.children[0];
        assert_eq!(v1.children.len(), 3);
        assert!(matches!(v1.children[0], OtioTrackItem::Clip(_)));
        match &v1.children[1] {
            OtioTrackItem::Transition(tr) => {
                assert_eq!(tr.schema, "Transition.1");
                assert_eq!(tr.transition_type, "SMPTE_Dissolve");
                assert_eq!(tr.in_offset.value, 6.0);
                assert_eq!(tr.out_offset.value, 6.0);
                assert_eq!(tr.in_offset.rate, 30.0);
            }
            other => panic!("expected Transition.1 between clips, got {other:?}"),
        }
        assert!(matches!(v1.children[2], OtioTrackItem::Clip(_)));

        let a1 = &otio.tracks.children[1];
        assert!(!a1.enabled);
        assert!(matches!(a1.children[0], OtioTrackItem::Gap(_)));

        // Odd dissolve length preserves full requested frames (7 + 8 = 15) and zero-duration audio stem omits ghost clip.
        let mut zero_stem = AudioStemSpec::new("A2_Zero", "/tmp/empty.wav");
        zero_stem.duration_frames = Some(0);
        let odd_cfg = OtioExportConfig {
            split_by: SplitGranularity::Act,
            emit_transitions: true,
            default_dissolve_frames: 15,
            audio_stems: vec![zero_stem],
            ..Default::default()
        };
        let odd_otio = build_otio_timeline(&compiled, &tl, &odd_cfg);
        match &odd_otio.tracks.children[0].children[1] {
            OtioTrackItem::Transition(tr) => {
                assert_eq!(tr.in_offset.value + tr.out_offset.value, 15.0);
            }
            other => panic!("expected Transition.1, got {other:?}"),
        }
        assert!(
            odd_otio.tracks.children[1].children.is_empty(),
            "zero-duration audio stem should not emit a 1-frame ghost clip"
        );
    }
}
