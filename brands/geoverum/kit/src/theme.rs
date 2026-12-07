//! Geoverum Show Package design tokens, calibrated presets, and adapters onto neutral
//! `fframes-studio-kit` Craft Primitives.

use fframes_studio_kit::drone3d::{Drone3dRig, LivingCameraDrift, TiltedPlaneSweepConfig};
use fframes_studio_kit::motion::meter_rise_state;
use fframes_studio_kit::shaders::StudioShader;
use fframes_studio_kit::shaders::color_grade::{
    CartographicReliefGrade, PrimaryGrade, ToneMapCurve, cartographic_relief_grade, primary_grade,
};
use fframes_studio_kit::shaders::procedural_sksl::{ThermalIsolineSpec, thermal_isoline_field};

/// Empirically calibrated vertical baseline ratio for bare lower-third narrator subtitles (`72.1%`,
/// baseline `1385 px` at `1080x1920`).
pub const SUBTITLE_Y_RATIO: f32 = 0.721;

/// Empirically calibrated subtitle font size (`54 px` at `1080x1920`, `39 px` cap height in Roboto Medium).
pub const SUBTITLE_FONT_SIZE_1080: f32 = 54.0;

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

/// Classic serif family for archival cards and optional historical accents (`assets/fonts/MANIFEST.json`: weights `400, 700`).
pub const SERIF_FONT: &str = "PT Serif";

/// High-contrast yellow accent used on spatial measurements, emphasis modifiers, and truth reveals.
pub const ACCENT_YELLOW: &str = "#FFEE00";

/// Deep charcoal-navy ink for sleek hairline contrast edges and soft drop shadows.
pub const OUTLINE_DARK: &str = "#0B1117";

/// Translucent dark-glass fill used on city, province, and rotated time map pills.
pub const GLASS_DARK: &str = "#0D151C";

/// Luminous cyan-blue accent used on distance beams, sea glows, and water-corridor highlights.
pub const CYAN_GLOW: &str = "#32C5FF";

/// Vivid sky-blue accent for two-tone modifiers and island annotations.
pub const SKY_ACCENT: &str = "#5AA2F5";

/// Royal-blue foreground accent for engineering specification pill badges and faction fills.
pub const BLUEPRINT_ACCENT: &str = "#0D57A0";

/// Saturated faction royal blue (Union / allied territory highlight).
pub const FACTION_BLUE: &str = "#163ED6";

/// Crimson ink color for denial badges, strikethrough blooms, and bordered impact stamps.
pub const STAMP_RED: &str = "#E51924";

/// Warm charcoal-sepia ink color for historical parchment cards.
pub const PARCHMENT_INK: &str = "#1A1916";

/// Vintage historical atlas muted-teal sea and warm tan neutral land tokens.
pub const VINTAGE_SEA: &str = "#557D78";
pub const VINTAGE_LAND: &str = "#AE9E7A";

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

/// Geoverum World A calibrated GPU color grade: deepens Natural Earth oceans into signature
/// midnight-teal bathymetry (`#083848`–`#0A4550`) while transforming pale Natural Earth land
/// into deep olive-green forests, warm sunlit ochre plateaus, and crisp white ice sheets.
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

/// Geoverum World E / thermal plume procedural isoline contour field using [`THERMAL_RAMP_STOPS`].
pub fn scientific_anomaly_field(field_opacity: f32) -> StudioShader {
    let to_f32 = |c: [u8; 3]| [f32::from(c[0]) / 255.0, f32::from(c[1]) / 255.0, f32::from(c[2]) / 255.0];
    thermal_isoline_field(ThermalIsolineSpec {
        scale: 3.6,
        speed: 0.40,
        contour_density: 12.0,
        contour_opacity: 0.30,
        field_opacity: field_opacity.clamp(0.0, 1.0),
        low_rgb: to_f32(THERMAL_RAMP_STOPS[0]),
        mid_rgb: to_f32(THERMAL_RAMP_STOPS[1]),
        high_rgb: to_f32(THERMAL_RAMP_STOPS[2]),
    })
}
