//! Geoverum Show Package typography modules: bare lower-third subtitles, atmospheric neon
//! headlines, inline stat headlines, and classic serif era headers.

use fframes::Svgr;

use crate::svg::{transform_trs, visible_opacity, visible_scaled_opacity};
use crate::theme::{
    ACCENT_YELLOW, DISPLAY_FONT, OUTLINE_DARK, PARCHMENT_INK, SERIF_FONT, SUBTITLE_FADE_S,
    SUBTITLE_FONT_SIZE_1080, SUBTITLE_Y_RATIO,
};

/// 1-frame entrance nudge at 30 FPS so the first visible frame of a cue is already legible.
const SUBTITLE_IN_NUDGE_S: f32 = 1.0 / 30.0;

/// Half-frame exit hold at 30 FPS to prevent premature dimming on the last spoken frame.
const SUBTITLE_OUT_NUDGE_S: f32 = 0.5 / 30.0;

/// Evaluates `[0.0, 1.0]` opacity for a timed subtitle cue with crisp 3-frame ease edges.
#[inline]
pub fn subtitle_cue_opacity(t_s: f32, start_s: f32, end_s: f32) -> f32 {
    if end_s <= start_s || t_s < start_s || t_s > end_s {
        return 0.0;
    }
    let fade = SUBTITLE_FADE_S.min((end_s - start_s) * 0.45).max(1e-4);
    let fade_in = ((t_s - start_s + SUBTITLE_IN_NUDGE_S) / fade).clamp(0.0, 1.0);
    let fade_out = ((end_s - t_s + SUBTITLE_OUT_NUDGE_S) / fade).clamp(0.0, 1.0);
    fade_in.min(fade_out)
}

/// Renders Geoverum's signature bare, unboxed lower-third narrator subtitle (sentence-case white
/// sans with crisp dark outline and soft grounded shadow at `y = 71.8%`, zero container pill).
pub fn lower_third_subtitle(
    text: &str,
    opacity: f32,
    width: f32,
    height: f32,
    font_family: &str,
) -> Svgr<'static> {
    let trimmed = text.trim();
    let Some(op) = visible_opacity(opacity) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let cx = width * 0.5;
    let cy = height * SUBTITLE_Y_RATIO;
    let sy = cy + 3.0;
    let size = SUBTITLE_FONT_SIZE_1080 * (width / 1080.0);
    let stroke_w = (size * 0.12).clamp(3.0, 8.0);
    let shadow_sw = stroke_w * 1.5;
    let ff = font_family.to_owned();
    let txt_shadow = trimmed.to_owned();
    let txt_main = trimmed.to_owned();

    fframes::svgr!(
        <g opacity={op}>
            <text
                x={cx}
                y={sy}
                text-anchor="middle"
                font-family={ff.clone()}
                font-size={size}
                font-weight="500"
                fill="#000000"
                fill-opacity="0.58"
                stroke="#000000"
                stroke-opacity="0.45"
                stroke-width={shadow_sw}
                stroke-linejoin="round"
            >
                {txt_shadow}
            </text>
            <text
                x={cx}
                y={cy}
                text-anchor="middle"
                font-family={ff}
                font-size={size}
                font-weight="500"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-width={stroke_w}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {txt_main}
            </text>
        </g>
    )
}

/// Configuration for [`neon_headline`], unifying dramatic glow headlines and luminous counters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NeonHeadlineSpec<'a> {
    pub id_suffix: &'a str,
    pub text: &'a str,
    pub glow_hex: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub font_size: f32,
    pub font_family: &'a str,
    pub scale: f32,
    pub rotate_deg: f32,
    pub backdrop_ellipse: bool,
    pub opacity: f32,
}

impl<'a> NeonHeadlineSpec<'a> {
    pub const fn new(
        id_suffix: &'a str,
        text: &'a str,
        glow_hex: &'a str,
        cx: f32,
        cy: f32,
    ) -> Self {
        Self {
            id_suffix,
            text,
            glow_hex,
            cx,
            cy,
            font_size: 96.0,
            font_family: DISPLAY_FONT,
            scale: 1.0,
            rotate_deg: 0.0,
            backdrop_ellipse: false,
            opacity: 1.0,
        }
    }
}

/// Renders a stark-white display headline or numeric counter with an atmospheric outer neon bloom
/// and optional radial ellipse aura (`backdrop_ellipse: true`).
pub fn neon_headline(spec: &NeonHeadlineSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.text.trim();
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let fid = format!("gv-nglow-{}", spec.id_suffix);
    let furl = format!("url(#{fid})");
    let gcol = spec.glow_hex.to_owned();
    let ff = spec.font_family.to_owned();
    let txt_g = trimmed.to_owned();
    let txt_m = trimmed.to_owned();
    let tf = transform_trs(spec.cx, spec.cy, spec.rotate_deg, spec.scale);
    let ty = spec.font_size * 0.35;
    let glow_sw = (spec.font_size * 0.16).clamp(10.0, 26.0);
    let blur_std = if spec.backdrop_ellipse { "18" } else { "14" };
    let (aura_grad, ellipse_node) = if spec.backdrop_ellipse {
        let aura_id = format!("gv-naura-{}", spec.id_suffix);
        let aura_url = format!("url(#{aura_id})");
        let eg = spec.glow_hex.to_owned();
        let rx = (spec.font_size * 1.90).max(110.0);
        let ry = (spec.font_size * 0.86).max(52.0);
        (
            Some(fframes::svgr!(
                <radialGradient id={aura_id} cx="50%" cy="50%" r="50%">
                    <stop offset="0%" stop-color={eg.clone()} stop-opacity="0.44" />
                    <stop offset="55%" stop-color={eg.clone()} stop-opacity="0.16" />
                    <stop offset="100%" stop-color={eg} stop-opacity="0.0" />
                </radialGradient>
            )),
            Some(fframes::svgr!(
                <ellipse cx="0" cy="0" rx={rx} ry={ry} fill={aura_url} />
            )),
        )
    } else {
        (None, None)
    };

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>
                <filter id={fid} x="-80%" y="-80%" width="260%" height="260%">
                    <feGaussianBlur stdDeviation={blur_std} />
                </filter>
                {aura_grad}
            </defs>
            {ellipse_node}
            <g filter={furl} opacity="0.92">
                <text
                    x="0"
                    y={ty}
                    text-anchor="middle"
                    font-family={ff.clone()}
                    font-size={spec.font_size}
                    font-weight="900"
                    fill={gcol.clone()}
                    stroke={gcol.clone()}
                    stroke-width={glow_sw}
                    stroke-linejoin="round"
                >
                    {txt_g}
                </text>
            </g>
            <text
                x="0"
                y={ty}
                text-anchor="middle"
                font-family={ff}
                font-size={spec.font_size}
                font-weight="900"
                fill="#FFFFFF"
                stroke={gcol}
                stroke-width={if spec.backdrop_ellipse { 2.6_f32 } else { 0.0_f32 }}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {txt_m}
            </text>
        </g>
    )
}

/// Configuration for [`stat_accent_headline`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatHeadlineSpec<'a> {
    pub accent_num: &'a str,
    pub rest_text: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub accent_size: f32,
    pub rest_size: f32,
    pub accent_hex: &'a str,
    pub opacity: f32,
}

impl<'a> StatHeadlineSpec<'a> {
    pub const fn new(accent_num: &'a str, rest_text: &'a str, cx: f32, cy: f32) -> Self {
        Self {
            accent_num,
            rest_text,
            cx,
            cy,
            accent_size: 86.0,
            rest_size: 62.0,
            accent_hex: ACCENT_YELLOW,
            opacity: 1.0,
        }
    }
}

/// Renders an inline map stat headline pairing an oversized accented numeral with a white label.
pub fn stat_accent_headline(spec: &StatHeadlineSpec<'_>) -> Svgr<'static> {
    let num_trimmed = spec.accent_num.trim();
    let rest_trimmed = spec.rest_text.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if num_trimmed.is_empty() && rest_trimmed.is_empty() {
        return Svgr::empty();
    }
    let num_span = (!num_trimmed.is_empty()).then(|| {
        let num = num_trimmed.to_owned();
        let col = spec.accent_hex.to_owned();
        fframes::svgr!(<tspan fill={col} font-size={spec.accent_size}>{num}</tspan>)
    });
    let rest = if rest_trimmed.is_empty() {
        String::new()
    } else if num_trimmed.is_empty() {
        rest_trimmed.to_owned()
    } else {
        format!(" {rest_trimmed}")
    };
    let sw = (spec.rest_size * 0.14).clamp(4.0, 10.0);

    fframes::svgr!(
        <g opacity={op}>
            <text
                x={spec.cx}
                y={spec.cy}
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={spec.rest_size}
                font-weight="900"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-width={sw}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {num_span}
                {rest}
            </text>
        </g>
    )
}

/// Configuration for [`era_serif_header`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EraHeaderSpec<'a> {
    pub label: &'a str,
    pub x: f32,
    pub y: f32,
    pub font_size: f32,
    pub rot_deg: f32,
    pub fill_hex: &'a str,
    pub with_shadow: bool,
    pub opacity: f32,
}

impl<'a> EraHeaderSpec<'a> {
    pub const fn new(label: &'a str, x: f32, y: f32) -> Self {
        Self {
            label,
            x,
            y,
            font_size: 120.0,
            rot_deg: 0.0,
            fill_hex: PARCHMENT_INK,
            with_shadow: false,
            opacity: 1.0,
        }
    }
}

/// Renders Geoverum's classic-serif historical era anchor (e.g., century or treaty year).
pub fn era_serif_header(spec: &EraHeaderSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.label.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let tf = format!("translate({:.1} {:.1}) rotate({:.2})", spec.x, spec.y, spec.rot_deg);
    let fill = spec.fill_hex.to_owned();
    let txt = trimmed.to_owned();
    let shadow = spec.with_shadow.then(|| {
        let s_txt = trimmed.to_owned();
        fframes::svgr!(
            <text
                x="3"
                y="5"
                text-anchor="middle"
                font-family={SERIF_FONT}
                font-size={spec.font_size}
                font-weight="700"
                fill="#000000"
                fill-opacity="0.42"
            >
                {s_txt}
            </text>
        )
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            {shadow}
            <text
                x="0"
                y="0"
                text-anchor="middle"
                font-family={SERIF_FONT}
                font-size={spec.font_size}
                font-weight="700"
                fill={fill}
            >
                {txt}
            </text>
        </g>
    )
}
