//! Geoverum Show Package cutaway stages: 2D geological/bathymetric depth cross-section with
//! human-scale landmark slot (World B) and optical bokeh physical-prop cutaway stage.

use fframes::Svgr;

use crate::svg::{ShadowedText, blur_filter, clamp_brand_stroke, shadowed_text, visible_opacity};
use crate::theme::{ACCENT_YELLOW, OUTLINE_DARK};

/// Configuration for [`cross_section_cutaway`]: World B 2D geological/bathymetric cutaway
/// (`sky` + layered water depth + seabed slope + white dot-ended measurement rod + `#FFEE00`
/// dual-unit readout + pluggable `landmark_svg` silhouette such as Burj Khalifa).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrossSectionSpec<'a> {
    pub id_suffix: &'a str,
    pub width: f32,
    pub height: f32,
    /// Y coordinate of the water surface (`px`).
    pub surface_y: f32,
    /// Y coordinate of the maximum depth floor (`px`).
    pub seabed_y: f32,
    /// SVG `<path d="...">` defining the seabed terrain profile polygon.
    pub seabed_path_d: &'a str,
    /// X coordinate of the vertical white dot-ended measurement rod.
    pub rod_x: f32,
    pub primary_metric: &'a str,
    pub secondary_metric: Option<&'a str>,
    pub landmark_label: Option<&'a str>,
    pub landmark_metric: Option<&'a str>,
    pub landmark_label_pos: (f32, f32),
    pub rod_progress: f32,
    pub opacity: f32,
}

impl<'a> CrossSectionSpec<'a> {
    pub const fn new(
        id_suffix: &'a str,
        width: f32,
        height: f32,
        seabed_path_d: &'a str,
        primary_metric: &'a str,
    ) -> Self {
        Self {
            id_suffix,
            width,
            height,
            surface_y: height * 0.28,
            seabed_y: height * 0.72,
            seabed_path_d,
            rod_x: width * 0.42,
            primary_metric,
            secondary_metric: None,
            landmark_label: None,
            landmark_metric: None,
            landmark_label_pos: (width * 0.24, height * 0.36),
            rod_progress: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders Geoverum's 2D textured geological/bathymetric cross-section cutaway with a pluggable
/// landmark silhouette (`landmark_svg`, e.g., pure-white Burj Khalifa silhouette).
pub fn cross_section_cutaway(
    spec: &CrossSectionSpec<'_>,
    landmark_svg: Option<Svgr<'static>>,
) -> Svgr<'static> {
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    let sky_id = format!("gv-cs-sky-{}", spec.id_suffix);
    let sea_id = format!("gv-cs-sea-{}", spec.id_suffix);
    let sky_url = format!("url(#{sky_id})");
    let sea_url = format!("url(#{sea_id})");
    let seabed_d = spec.seabed_path_d.trim();
    let seabed_node = (!seabed_d.is_empty()).then(|| {
        let d = seabed_d.to_owned();
        fframes::svgr!(
            <path
                d={d}
                fill="#8C7E66"
                stroke="#5F5544"
                stroke-width="2.0"
                stroke-linejoin="round"
            />
        )
    });

    let p = spec.rod_progress.clamp(0.0, 1.0);
    let rod_end_y = spec.surface_y + (spec.seabed_y - spec.surface_y) * p;
    let rod_node = (p > 0.01).then(|| {
        fframes::svgr!(
            <g>
                <line x1={spec.rod_x} y1={spec.surface_y} x2={spec.rod_x} y2={rod_end_y} stroke={OUTLINE_DARK} stroke-width="5.0" stroke-opacity="0.45" />
                <line x1={spec.rod_x} y1={spec.surface_y} x2={spec.rod_x} y2={rod_end_y} stroke="#FFFFFF" stroke-width="2.5" />
                <circle cx={spec.rod_x} cy={spec.surface_y} r="5.5" fill="#FFFFFF" />
                <circle cx={spec.rod_x} cy={rod_end_y} r="5.5" fill="#FFFFFF" />
            </g>
        )
    });

    let metric_op = ((p - 0.25) / 0.35).clamp(0.0, 1.0);
    let prim = spec.primary_metric.trim();
    let metric_x = spec.rod_x + 28.0;
    let metric_y = spec.surface_y + 72.0;
    let prim_node = (metric_op > 0.01 && !prim.is_empty()).then(|| {
        shadowed_text(&ShadowedText {
            anchor: "start",
            font_weight: "900",
            fill_hex: ACCENT_YELLOW,
            stroke_width: clamp_brand_stroke(2.0),
            shadow_dy: 3.0,
            ..ShadowedText::new(prim, metric_x, metric_y, 58.0)
        })
    });
    let sec_node = spec
        .secondary_metric
        .map(str::trim)
        .filter(|s| !s.is_empty() && metric_op > 0.01)
        .map(|s| {
            shadowed_text(&ShadowedText {
                anchor: "start",
                font_weight: "800",
                fill_hex: ACCENT_YELLOW,
                stroke_width: clamp_brand_stroke(1.8),
                shadow_dy: 2.5,
                ..ShadowedText::new(s, metric_x, metric_y + 52.0, 42.0)
            })
        });

    let lm_label = spec
        .landmark_label
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            shadowed_text(&ShadowedText {
                anchor: "middle",
                font_weight: "800",
                fill_hex: "#FFFFFF",
                stroke_width: clamp_brand_stroke(1.6),
                shadow_dy: 2.5,
                ..ShadowedText::new(s, spec.landmark_label_pos.0, spec.landmark_label_pos.1, 38.0)
            })
        });
    let lm_metric = spec
        .landmark_metric
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            shadowed_text(&ShadowedText {
                anchor: "middle",
                font_weight: "900",
                fill_hex: ACCENT_YELLOW,
                stroke_width: clamp_brand_stroke(1.6),
                shadow_dy: 2.5,
                ..ShadowedText::new(s, spec.landmark_label_pos.0, spec.landmark_label_pos.1 + 42.0, 38.0)
            })
        });

    fframes::svgr!(
        <g opacity={op}>
            <defs>
                <linearGradient id={sky_id} x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color="#B9D7F0" />
                    <stop offset="100%" stop-color="#8AB4DA" />
                </linearGradient>
                <linearGradient id={sea_id} x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color="#4A89B8" />
                    <stop offset="45%" stop-color="#275C87" />
                    <stop offset="100%" stop-color="#133350" />
                </linearGradient>
            </defs>
            <rect x="0" y="0" width={spec.width} height={spec.surface_y} fill={sky_url} />
            <rect x="0" y={spec.surface_y} width={spec.width} height={(spec.height - spec.surface_y).max(0.0)} fill={sea_url} />
            <line x1="0" y1={spec.surface_y} x2={spec.width} y2={spec.surface_y} stroke="#D8EEFF" stroke-width="2.5" stroke-opacity="0.75" />
            {seabed_node}
            {landmark_svg}
            {rod_node}
            <g opacity={metric_op}>
                {prim_node}
                {sec_node}
            </g>
            {lm_label}
            {lm_metric}
        </g>
    )
}

/// Configuration for [`bokeh_prop_stage`]: blurs the live underlying map into optical bokeh while
/// sliding a crisp physical prop (e.g., analog clock, padlock, split-flap board) into center frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BokehPropSpec<'a> {
    pub id_suffix: &'a str,
    pub width: f32,
    pub height: f32,
    /// `0.0` = sharp map / prop hidden offscreen; `1.0` = full optical bokeh + prop centered.
    pub progress: f32,
    pub max_blur_px: f32,
    pub dim_opacity: f32,
    pub slide_distance_y: f32,
}

impl<'a> BokehPropSpec<'a> {
    pub const fn new(id_suffix: &'a str, width: f32, height: f32, progress: f32) -> Self {
        Self {
            id_suffix,
            width,
            height,
            progress,
            max_blur_px: 14.0,
            dim_opacity: 0.28,
            slide_distance_y: 420.0,
        }
    }
}

/// Composites a blurred live map backdrop behind a foreground physical prop sliding in/out cleanly.
pub fn bokeh_prop_stage(
    spec: &BokehPropSpec<'_>,
    backdrop: Svgr<'static>,
    foreground_prop: Svgr<'static>,
) -> Svgr<'static> {
    let p = spec.progress.clamp(0.0, 1.0);
    if p <= 0.001 {
        return backdrop;
    }
    let bid = format!("gv-bk-blur-{}", spec.id_suffix);
    let burl = format!("url(#{bid})");
    let std_dev = (spec.max_blur_px * p).max(0.1);
    let blur_def = blur_filter(bid, std_dev, "-10%", "-10%", "120%", "120%");
    let offset_y = (1.0 - p) * spec.slide_distance_y;
    let prop_tf = format!("translate(0 {offset_y:.1})");

    fframes::svgr!(
        <g>
            <defs>{blur_def}</defs>
            <g filter={burl}>{backdrop}</g>
            <rect x="0" y="0" width={spec.width} height={spec.height} fill="#06121A" opacity={spec.dim_opacity * p} />
            <g transform={prop_tf} opacity={p}>{foreground_prop}</g>
        </g>
    )
}
