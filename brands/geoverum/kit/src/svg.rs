//! Private SVG construction and deterministic text-width sizing helpers shared across `geoverum-kit`.

use fframes::Svgr;

use crate::theme::{DISPLAY_FONT, MAX_STROKE_PX, OUTLINE_DARK};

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

/// Enforces Geoverum's brand-wide hairline stroke cap (`<= MAX_STROKE_PX`).
#[inline]
pub(crate) fn clamp_brand_stroke(stroke_px: f32) -> f32 {
    stroke_px.clamp(0.0, MAX_STROKE_PX)
}

/// Deterministic character-class text width estimator (px) for overflow-safe pill and headline layout.
pub(crate) fn estimate_text_width(text: &str, font_size: f32, heavy_weight: bool) -> f32 {
    let units: f32 = text
        .chars()
        .map(|ch| match ch {
            ' ' => 0.30,
            'i' | 'l' | 'I' | '1' | '.' | ',' | ':' | ';' | '!' | '|' | '\'' => 0.34,
            't' | 'f' | 'j' | 'r' | '(' | ')' | '-' => 0.42,
            'M' | 'W' | 'm' | 'w' | '@' | '%' => 0.82,
            c if c.is_ascii_uppercase() => 0.68,
            _ => 0.58,
        })
        .sum();
    let weight_factor = if heavy_weight { 1.08 } else { 1.0 };
    units * font_size * weight_factor
}

/// Formats `translate(x y)` plus optional `scale(s)` (omitting identity scale).
#[inline]
pub(crate) fn transform_ts(x: f32, y: f32, scale: f32) -> String {
    if (scale - 1.0).abs() < 1e-4 {
        format!("translate({x:.1} {y:.1})")
    } else {
        format!("translate({x:.1} {y:.1}) scale({scale:.4})")
    }
}

/// Formats `translate(x y)` plus optional `rotate(deg)` and `scale(s)` (omitting identity terms).
#[inline]
pub(crate) fn transform_trs(x: f32, y: f32, rotate_deg: f32, scale: f32) -> String {
    let has_rot = rotate_deg.abs() >= 1e-3;
    let has_scale = (scale - 1.0).abs() >= 1e-4;
    match (has_rot, has_scale) {
        (false, false) => format!("translate({x:.1} {y:.1})"),
        (false, true) => format!("translate({x:.1} {y:.1}) scale({scale:.4})"),
        (true, false) => format!("translate({x:.1} {y:.1}) rotate({rotate_deg:.2})"),
        (true, true) => format!("translate({x:.1} {y:.1}) rotate({rotate_deg:.2}) scale({scale:.4})"),
    }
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

/// Configuration for [`shadowed_text`], enforcing Geoverum's sleek drop-shadowed + hairline-edged
/// typography (`stroke_width <= MAX_STROKE_PX`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct ShadowedText<'a> {
    pub text: &'a str,
    pub x: f32,
    pub y: f32,
    pub anchor: &'a str,
    pub font_family: &'a str,
    pub font_size: f32,
    pub font_weight: &'a str,
    pub font_style: &'a str,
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
            font_style: "normal",
            fill_hex: "#FFFFFF",
            stroke_width: 0.0,
            stroke_opacity: 0.72,
            shadow_dx: 0.0,
            shadow_dy: 3.0,
            shadow_opacity: 0.62,
            shadow_filter_url: None,
        }
    }
}

/// Renders a foreground `<text>` paired with a grounded soft drop-shadow `<text>` pass.
pub(crate) fn shadowed_text(spec: &ShadowedText<'_>) -> Svgr<'static> {
    let ff = spec.font_family.to_owned();
    let anchor = spec.anchor.to_owned();
    let weight = spec.font_weight.to_owned();
    let style = spec.font_style.to_owned();
    let fill = spec.fill_hex.to_owned();
    let txt_fg = spec.text.to_owned();
    let sw = clamp_brand_stroke(spec.stroke_width);

    let shadow_node = (spec.shadow_opacity > 0.001).then(|| {
        let txt_sh = spec.text.to_owned();
        let sh_x = spec.x + spec.shadow_dx;
        let sh_y = spec.y + spec.shadow_dy;
        let inner = fframes::svgr!(
            <text
                x={sh_x}
                y={sh_y}
                text-anchor={anchor.clone()}
                font-family={ff.clone()}
                font-size={spec.font_size}
                font-weight={weight.clone()}
                font-style={style.clone()}
                fill="#000000"
                fill-opacity={spec.shadow_opacity}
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
                font-style={style}
                fill={fill}
                stroke={OUTLINE_DARK}
                stroke-opacity={if sw > 0.0 { spec.stroke_opacity } else { 0.0 }}
                stroke-width={sw}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {txt_fg}
            </text>
        </g>
    )
}

/// Renders a blurred outer-bloom `<text>` layer for luminous map titles and strikethrough twists.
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
