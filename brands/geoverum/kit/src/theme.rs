//! Geoverum Show Package design tokens, calibrated presets, and adapters onto neutral
//! `fframes-studio-kit` Craft Primitives.
//!
//! All font families exist in `assets/fonts/MANIFEST.json`, and all stroke widths obey
//! [`MAX_STROKE_PX`] (`<= 2.5 px`) declared in `brands/geoverum/brand.json`.

use fframes_studio_kit::drone3d::{Drone3dRig, LivingCameraDrift, TiltedPlaneSweepConfig};
use fframes_studio_kit::shaders::StudioShader;
use fframes_studio_kit::shaders::color_grade::{
    CartographicReliefGrade, PrimaryGrade, ToneMapCurve, cartographic_relief_grade, primary_grade,
};

/// Maximum permitted text/callout outline stroke width (`<= 2.5 px`, mirrored in `brand.json`).
pub const MAX_STROKE_PX: f32 = 2.5;

/// Empirically calibrated vertical baseline ratio for bare lower-third narrator subtitles (`72.1%`,
/// baseline `1385 px` at `1080x1920`).
pub const SUBTITLE_Y_RATIO: f32 = 0.721;

/// Empirically calibrated subtitle font size (`54 px` at `1080x1920`).
pub const SUBTITLE_FONT_SIZE_1080: f32 = 54.0;

/// Empirically calibrated 3-frame fade ramp (seconds at 30 FPS) for subtitle cues.
pub const SUBTITLE_FADE_S: f32 = 0.10;

/// Lower-third narrator subtitle sans family (`assets/fonts/MANIFEST.json`: weights `400, 500, 700`).
pub const SUBTITLE_FONT: &str = "Roboto";

/// Primary bold geometric display sans family (`assets/fonts/MANIFEST.json`: weights `600, 700, 800, 900`).
pub const DISPLAY_FONT: &str = "Montserrat";

/// Secondary geometric sans family for compact pins (`assets/fonts/MANIFEST.json`: weights `400, 700`).
pub const BODY_FONT: &str = "Inter 24pt";

/// Editorial italic serif for organic map annotations (`assets/fonts/MANIFEST.json`: `400 italic`).
pub const ANNOTATION_SERIF_FONT: &str = "PT Serif";

/// Narrow editorial italic serif for expressive map notes (`assets/fonts/MANIFEST.json`: `400 italic`).
pub const ANNOTATION_ITALIC_FONT: &str = "Instrument Serif";

/// Raw ocean fill placed behind graded Natural Earth basemaps so pull-outs never show black edges.
pub const OCEAN_BASE_RAW: &str = "#4A86A6";

/// High-contrast yellow accent for spatial measurements, emphasis modifiers, and truth reveals.
pub const ACCENT_YELLOW: &str = "#FFEE00";

/// Deep charcoal-navy ink for sleek hairline contrast edges and grounded drop shadows.
pub const OUTLINE_DARK: &str = "#0B1117";

/// Translucent dark-glass fill reserved strictly for compact time/value pins (e.g., `10 AM`).
pub const GLASS_DARK: &str = "#0D151C";

/// Luminous cyan-blue accent used on distance beams, sea glows, and strikethrough twist blooms.
pub const CYAN_GLOW: &str = "#2AA8FF";

/// Vivid sky-blue accent for organic map annotations and secondary modifiers.
pub const SKY_ACCENT: &str = "#5AA2F5";

/// Saturated faction royal blue (modern alliance / Union territory highlight).
pub const FACTION_BLUE: &str = "#163ED6";

/// Historical vintage atlas inked faction fills (World C).
pub const HISTORICAL_BLUE: &str = "#2C587C";
pub const HISTORICAL_CRIMSON: &str = "#9E2525";

/// Crimson accent for denial X badges, strikethrough slashes, and landlocked isolation rims.
pub const STAMP_RED: &str = "#E51924";

/// Vintage historical atlas muted-teal sea and warm tan neutral land tokens (World C).
pub const VINTAGE_SEA: &str = "#557D78";
pub const VINTAGE_LAND: &str = "#AE9E7A";

/// Builds Geoverum's calibrated tilted 3D map-plane camera rig (`elevation 63-66 deg`,
/// `roll -4.2..-2.0 deg`, `fov 36 deg`, gentle living drift) over neutral
/// `Drone3dRig::tilted_plane_sweep`.
pub fn map_tilt_camera_rig(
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

/// Geoverum World A calibrated GPU color grade for pale Natural Earth shaded-relief rasters:
/// deepens oceans into midnight-teal bathymetry while enriching sunlit terrain relief.
pub fn satellite_atlas_grade() -> StudioShader {
    cartographic_relief_grade(CartographicReliefGrade {
        ocean_tint_rgb: [0.025, 0.255, 0.300],
        ocean_depth: 0.32,
        ocean_tint_mix: 0.75,
        land_gamma: 2.05,
        vegetation_depth: 0.52,
        land_contrast: 1.05,
        land_saturation: 0.96,
        land_warmth: 0.05,
        dither_lsb: 0.32,
    })
}

/// Geoverum World C calibrated historical parchment GPU grade preserving crisp coastlines.
pub fn parchment_atlas_grade() -> StudioShader {
    primary_grade(PrimaryGrade {
        exposure_ev: 0.08,
        contrast: 1.08,
        pivot: 0.24,
        lift: [0.045, 0.032, 0.010],
        gamma: [1.04, 0.98, 0.84],
        gain: [1.08, 0.98, 0.82],
        offset: [0.015, 0.010, -0.005],
        saturation: 0.44,
        tone_map: ToneMapCurve::None,
        dither_lsb: 0.35,
    })
}
