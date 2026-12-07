//! Private SVG construction helpers shared across `geoverum-kit` Show Package modules.

use fframes::Svgr;

use crate::theme::{DISPLAY_FONT, OUTLINE_DARK};

/// Clamps `opacity` to `[0.0, 1.0]` and returns `None` when effectively invisible.
#[inline]
pub(crate) fn visible_opacity(opacity: f32) -> Option<f32> {
    let op = opacity.clamp(0.0, 1.0);
    (op > 0.001).then_some(op)
}

/// Returns clamped opacity only when both opacity and scale are visibly non-zero.
#[inline]
pub(crate) fn visible_scaled_opacity(opacity: f32, scale: f32) -> Option<f32> {
    (scale > 0.01).then(|| visible_opacity(opacity)).flatten()
}

/// Formats `translate(x y) scale(s)`.
#[inline]
pub(crate) fn transform_ts(x: f32, y: f32, scale: f32) -> String {
    format!("translate({x:.1} {y:.1}) scale({scale:.4})")
}

/// Formats `translate(x y) rotate(deg) scale(s)`.
#[inline]
pub(crate) fn transform_trs(x: f32, y: f32, rotate_deg: f32, scale: f32) -> String {
    format!("translate({x:.1} {y:.1}) rotate({rotate_deg:.2}) scale({scale:.4})")
}

/// Renders an `objectBoundingBox` Gaussian blur `<filter>` definition.
pub(crate) fn blur_filter(
    id: String,
    std_dev: f32,
    x: &'static str,
    y: &'static str,
    width: &'static str,
    height: &'static str,
) -> Svgr<'static> {
    fframes::svgr!(
        <filter id={id} x={x} y={y} width={width} height={height}>
            <feGaussianBlur stdDeviation={std_dev} />
        </filter>
    )
}

/// Renders a two-pass rounded leader/pointer segment (dark contrast underlay + foreground stroke).
pub(crate) fn outlined_line(
    start: (f32, f32),
    end: (f32, f32),
    underlay_width: f32,
    underlay_opacity: f32,
    fg_hex: &str,
    fg_width: f32,
    fg_opacity: f32,
) -> Svgr<'static> {
    let fg = fg_hex.to_owned();
    fframes::svgr!(
        <g>
            <line
                x1={start.0}
                y1={start.1}
                x2={end.0}
                y2={end.1}
                stroke={OUTLINE_DARK}
                stroke-opacity={underlay_opacity}
                stroke-width={underlay_width}
                stroke-linecap="round"
            />
            <line
                x1={start.0}
                y1={start.1}
                x2={end.0}
                y2={end.1}
                stroke={fg}
                stroke-opacity={fg_opacity}
                stroke-width={fg_width}
                stroke-linecap="round"
            />
        </g>
    )
}

/// Renders a two-pass open `<path>` (dark contrast underlay + foreground stroke).
pub(crate) fn outlined_path(
    path_d: String,
    underlay_width: f32,
    underlay_opacity: f32,
    fg_hex: &str,
    fg_width: f32,
    fg_opacity: f32,
) -> Svgr<'static> {
    let fg = fg_hex.to_owned();
    fframes::svgr!(
        <g>
            <path
                d={path_d.clone()}
                fill="none"
                stroke={OUTLINE_DARK}
                stroke-opacity={underlay_opacity}
                stroke-width={underlay_width}
                stroke-linecap="round"
                stroke-linejoin="round"
            />
            <path
                d={path_d}
                fill="none"
                stroke={fg}
                stroke-opacity={fg_opacity}
                stroke-width={fg_width}
                stroke-linecap="round"
                stroke-linejoin="round"
            />
        </g>
    )
}

/// Configuration for [`shadowed_text`], unifying Geoverum's sleek drop-shadowed + hairline-edged
/// typography across subtitles, map labels, and metric readouts.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ShadowedText<'a> {
    pub text: &'a str,
    pub x: f32,
    pub y: f32,
    pub anchor: &'a str,
    pub font_family: &'a str,
    pub font_size: f32,
    pub font_weight: &'a str,
    pub fill_hex: &'a str,
    pub stroke_width: f32,
    pub stroke_opacity: f32,
    pub shadow_dx: f32,
    pub shadow_dy: f32,
    pub shadow_opacity: f32,
    pub shadow_filter_url: Option<&'a str>,
}

impl<'a> ShadowedText<'a> {
    pub(crate) const fn new(text: &'a str, x: f32, y: f32, font_size: f32) -> Self {
        Self {
            text,
            x,
            y,
            anchor: "middle",
            font_family: DISPLAY_FONT,
            font_size,
            font_weight: "800",
            fill_hex: "#FFFFFF",
            stroke_width: 0.0,
            stroke_opacity: 0.72,
            shadow_dx: 0.0,
            shadow_dy: 3.0,
            shadow_opacity: 0.60,
            shadow_filter_url: None,
        }
    }
}

/// Renders a foreground `<text>` paired with an optional grounded drop-shadow `<text>` pass.
pub(crate) fn shadowed_text(spec: &ShadowedText<'_>) -> Svgr<'static> {
    let ff = spec.font_family.to_owned();
    let anchor = spec.anchor.to_owned();
    let weight = spec.font_weight.to_owned();
    let fill = spec.fill_hex.to_owned();
    let txt_fg = spec.text.to_owned();

    let shadow_node = (spec.shadow_opacity > 0.001).then(|| {
        let txt_sh = spec.text.to_owned();
        let sh_x = spec.x + spec.shadow_dx;
        let sh_y = spec.y + spec.shadow_dy;
        let sh_sw = if spec.shadow_filter_url.is_some() && spec.stroke_width > 0.0 {
            spec.stroke_width * 1.4
        } else {
            0.0
        };
        let sh_stroke_op = if sh_sw > 0.0 { 0.55_f32 } else { 0.0_f32 };
        let inner = fframes::svgr!(
            <text
                x={sh_x}
                y={sh_y}
                text-anchor={anchor.clone()}
                font-family={ff.clone()}
                font-size={spec.font_size}
                font-weight={weight.clone()}
                fill="#000000"
                fill-opacity={spec.shadow_opacity}
                stroke="#000000"
                stroke-opacity={sh_stroke_op}
                stroke-width={sh_sw}
                stroke-linejoin="round"
            >
                {txt_sh}
            </text>
        );
        if let Some(furl) = spec.shadow_filter_url {
            let f = furl.to_owned();
            fframes::svgr!(<g filter={f}>{inner}</g>)
        } else {
            inner
        }
    });

    fframes::svgr!(
        <g>
            {shadow_node}
            <text
                x={spec.x}
                y={spec.y}
                text-anchor={anchor}
                font-family={ff}
                font-size={spec.font_size}
                font-weight={weight}
                fill={fill}
                stroke={OUTLINE_DARK}
                stroke-opacity={if spec.stroke_width > 0.0 { spec.stroke_opacity } else { 0.0 }}
                stroke-width={spec.stroke_width}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {txt_fg}
            </text>
        </g>
    )
}

/// Renders a blurred outer-bloom `<text>` layer for luminous headlines and strikethrough twists.
#[allow(clippy::too_many_arguments)]
pub(crate) fn glow_text(
    text: &str,
    x: f32,
    y: f32,
    anchor: &str,
    font_family: &str,
    font_size: f32,
    glow_hex: &str,
    stroke_width: f32,
    filter_url: &str,
    opacity: f32,
) -> Svgr<'static> {
    let txt = text.to_owned();
    let ta = anchor.to_owned();
    let ff = font_family.to_owned();
    let gcol = glow_hex.to_owned();
    let furl = filter_url.to_owned();
    fframes::svgr!(
        <text
            x={x}
            y={y}
            text-anchor={ta}
            font-family={ff}
            font-size={font_size}
            font-weight="900"
            fill={gcol.clone()}
            stroke={gcol}
            stroke-width={stroke_width}
            stroke-linejoin="round"
            filter={furl}
            opacity={opacity}
        >
            {txt}
        </text>
    )
}
