//! Geoverum Show Package design tokens, calibrated presets, and adapters onto neutral
//! `fframes-studio-kit` Craft Primitives.

use fframes_studio_kit::drone3d::{Drone3dRig, LivingCameraDrift, TiltedPlaneSweepConfig};
use fframes_studio_kit::motion::meter_rise_state;

/// Empirically calibrated vertical baseline ratio for bare lower-third narrator subtitles (`71.8%`).
pub const SUBTITLE_Y_RATIO: f32 = 0.718;

/// Empirically calibrated subtitle font size (px at `1080x1920`).
pub const SUBTITLE_FONT_SIZE_1080: f32 = 48.0;

/// Empirically calibrated 3-frame fade ramp (seconds at 30 FPS) for subtitle cues.
pub const SUBTITLE_FADE_S: f32 = 0.10;

/// Lower-third narrator subtitle sans family (`assets/fonts/MANIFEST.json`: weights `400, 500, 700`).
pub const SUBTITLE_FONT: &str = "Roboto";

/// Primary bold display sans family (`assets/fonts/MANIFEST.json`: weights `600, 700, 800, 900`).
pub const DISPLAY_FONT: &str = "Montserrat";

/// Secondary geometric sans family for micro-tags and spec copy (`assets/fonts/MANIFEST.json`: weights `400, 700`).
pub const BODY_FONT: &str = "Inter 24pt";

/// Heavy impact display family for bordered stamps (`assets/fonts/MANIFEST.json`: weight `400`).
pub const STAMP_FONT: &str = "Archivo Black";

/// Classic serif family for historical era headers and archival parchment cards (`assets/fonts/MANIFEST.json`: weights `400, 700`).
pub const SERIF_FONT: &str = "PT Serif";

/// High-contrast yellow accent used on spatial measurements and stat numerals.
pub const ACCENT_YELLOW: &str = "#FFEA00";

/// Deep charcoal-navy stroke outline ensuring legibility over textured cartography.
pub const OUTLINE_DARK: &str = "#0B1117";

/// Royal-blue foreground accent for engineering specification pill badges.
pub const BLUEPRINT_ACCENT: &str = "#0D57A0";

/// Crimson ink color for bordered impact stamps.
pub const STAMP_RED: &str = "#E51919";

/// Warm charcoal-sepia ink color for historical era headers and parchment cards.
pub const PARCHMENT_INK: &str = "#1A1916";

/// Royal-blue radial gradient stops (`center`, `mid`, `edge`) for Geoverum's Blueprint Stage.
pub const BLUEPRINT_GRADIENT_STOPS: [&str; 3] = ["#1772C4", "#0D559B", "#063164"];

/// Semantic thermal anomaly ramp (`cool cyan -> violet -> crimson`) for Geoverum gauges.
pub const THERMAL_RAMP_STOPS: [[u8; 3]; 3] = [[56, 172, 255], [198, 62, 168], [238, 34, 48]];

/// Evaluates `(fill_ratio, value, hex_color)` using Geoverum's semantic thermal ramp over neutral
/// `fframes_studio_kit::motion::meter_rise_state`.
pub fn thermal_rise_state(
    t_s: f32,
    start_s: f32,
    dur_s: f32,
    target_val: f32,
    max_scale: f32,
) -> (f32, f32, String) {
    meter_rise_state(t_s, start_s, dur_s, target_val, max_scale, THERMAL_RAMP_STOPS)
}

/// Builds Geoverum's calibrated tilted 3D comparison-plane rig (`elevation 63-66 deg`,
/// `roll -4.2..-2.0 deg`, `fov 36 deg`, gentle living drift) over neutral
/// `Drone3dRig::tilted_plane_sweep`.
pub fn blueprint_comparison_rig(
    fps: f64,
    start_frame: f64,
    end_frame: f64,
    start_dist: f64,
    end_dist: f64,
) -> Drone3dRig {
    Drone3dRig::tilted_plane_sweep(TiltedPlaneSweepConfig {
        fps,
        start_frame,
        end_frame,
        mid_ratio: 0.45,
        start_dist,
        end_dist,
        tail_dist_factor: 1.04,
        fov_deg: 36.0,
        targets: [[0.0, 0.0, -1.6], [0.0, 0.0, 0.25], [0.0, 0.0, 0.35]],
        azimuth_deg: [-6.0, -1.5, 3.0],
        elevation_deg: [66.0, 63.0, 65.0],
        roll_deg: [-4.2, -3.2, -2.0],
        living_drift: Some(LivingCameraDrift {
            zoom_amp_ratio: 0.012,
            az_amp_deg: 1.4,
            el_amp_deg: 0.9,
            roll_amp_deg: 0.6,
            period_s: 9.0,
        }),
    })
}
