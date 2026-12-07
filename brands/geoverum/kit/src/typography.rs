//! Geoverum Show Package typography modules: sleek lower-third subtitles, soft-shadow display
//! titles, strikethrough twist headlines, atmospheric neon headlines, inline stat headlines, and
//! historical era headers.

use fframes::Svgr;

use crate::svg::{transform_trs, visible_opacity, visible_scaled_opacity};
use crate::theme::{
    ACCENT_YELLOW, CYAN_GLOW, DISPLAY_FONT, OUTLINE_DARK, PARCHMENT_INK, SERIF_FONT, STAMP_RED,
    SUBTITLE_FADE_S, SUBTITLE_FONT_SIZE_1080, SUBTITLE_Y_RATIO,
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
/// `54 px` sans at `y = 72.1%` with sleek hairline dark edge and soft grounded drop shadow).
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
    let size = SUBTITLE_FONT_SIZE_1080 * (width / 1080.0);
    let stroke_w = (size * 0.045).clamp(1.8, 3.0);
    let shadow_blur = (size * 0.09).clamp(3.0, 6.0);
    let ff = font_family.to_owned();
    let txt_shadow = trimmed.to_owned();
    let txt_main = trimmed.to_owned();

    fframes::svgr!(
        <g opacity={op}>
            <defs>
                <filter id="gv-sub-shadow" x="-30%" y="-60%" width="160%" height="220%">
                    <feGaussianBlur stdDeviation={shadow_blur} />
                </filter>
            </defs>
            <text
                x={cx}
                y={cy + 3.0}
                text-anchor="middle"
                font-family={ff.clone()}
                font-size={size}
                font-weight="500"
                fill="#000000"
                fill-opacity="0.72"
                stroke="#000000"
                stroke-opacity="0.55"
                stroke-width={stroke_w * 1.4}
                stroke-linejoin="round"
                filter="url(#gv-sub-shadow)"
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
                stroke-opacity="0.82"
                stroke-width={stroke_w}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {txt_main}
            </text>
        </g>
    )
}

/// Configuration for [`display_title_callout`], rendering Geoverum's soft-shadow geometric display
/// titles, two-tone territory headers, and bold sans historical year anchors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisplayTitleSpec<'a> {
    pub id_suffix: &'a str,
    pub accent_prefix: &'a str,
    pub main_text: &'a str,
    pub subtitle_line: Option<&'a str>,
    pub cx: f32,
    pub cy: f32,
    pub font_size: f32,
    pub accent_size: f32,
    pub subtitle_size: f32,
    pub accent_hex: &'a str,
    pub glow_hex: Option<&'a str>,
    pub rotate_deg: f32,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> DisplayTitleSpec<'a> {
    pub const fn new(id_suffix: &'a str, main_text: &'a str, cx: f32, cy: f32) -> Self {
        Self {
            id_suffix,
            accent_prefix: "",
            main_text,
            subtitle_line: None,
            cx,
            cy,
            font_size: 86.0,
            accent_size: 98.0,
            subtitle_size: 52.0,
            accent_hex: ACCENT_YELLOW,
            glow_hex: None,
            rotate_deg: 0.0,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a crisp bold geometric display title with soft grounded drop shadow (zero heavy comic
/// outline), optional accent-colored modifier prefix, optional outer color glow, and optional
/// second subtitle line (e.g., `"LARGEST lake / by surface area"`, `"Civil War / (1861-1865)"`,
/// `"1863"`).
pub fn display_title_callout(spec: &DisplayTitleSpec<'_>) -> Svgr<'static> {
    let prefix = spec.accent_prefix.trim();
    let main = spec.main_text.trim();
    let sub = spec.subtitle_line.map(str::trim).filter(|s| !s.is_empty());
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    if prefix.is_empty() && main.is_empty() && sub.is_none() {
        return Svgr::empty();
    }
    let sh_id = format!("gv-dt-sh-{}", spec.id_suffix);
    let sh_url = format!("url(#{sh_id})");
    let sh_blur = (spec.font_size * 0.085).clamp(4.0, 11.0);
    let tf = transform_trs(spec.cx, spec.cy, spec.rotate_deg, spec.scale);
    let thin_sw = (spec.font_size * 0.028).clamp(1.2, 2.8);

    let glow_def_and_node = spec.glow_hex.map(|ghex| {
        let gid = format!("gv-dt-gl-{}", spec.id_suffix);
        let gurl = format!("url(#{gid})");
        let gcol = ghex.to_owned();
        let gblur = (spec.font_size * 0.16).clamp(8.0, 20.0);
        let full_line = if prefix.is_empty() {
            main.to_owned()
        } else if main.is_empty() {
            prefix.to_owned()
        } else {
            format!("{prefix} {main}")
        };
        (
            fframes::svgr!(
                <filter id={gid} x="-50%" y="-60%" width="200%" height="220%">
                    <feGaussianBlur stdDeviation={gblur} />
                </filter>
            ),
            fframes::svgr!(
                <text
                    x="0"
                    y="0"
                    text-anchor="middle"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="900"
                    fill={gcol.clone()}
                    stroke={gcol}
                    stroke-width={spec.font_size * 0.12}
                    stroke-linejoin="round"
                    filter={gurl}
                    opacity="0.78"
                >
                    {full_line}
                </text>
            ),
        )
    });
    let (glow_def, glow_node) = match glow_def_and_node {
        Some((d, n)) => (Some(d), Some(n)),
        None => (None, None),
    };

    let build_spans = |is_shadow: bool| {
        let pref_span = (!prefix.is_empty()).then(|| {
            let txt = prefix.to_owned();
            let fill = if is_shadow {
                "#000000".to_owned()
            } else {
                spec.accent_hex.to_owned()
            };
            fframes::svgr!(<tspan fill={fill} font-size={spec.accent_size}>{txt}</tspan>)
        });
        let main_str = if main.is_empty() {
            String::new()
        } else if prefix.is_empty() {
            main.to_owned()
        } else {
            format!(" {main}")
        };
        (pref_span, main_str)
    };
    let (sh_pref, sh_main) = build_spans(true);
    let (fg_pref, fg_main) = build_spans(false);

    let sub_y = spec.font_size * 0.62 + spec.subtitle_size * 0.35;
    let sub_sw = (spec.subtitle_size * 0.032).clamp(1.2, 2.4);
    let sub_shadow = sub.map(|s| {
        let txt = s.to_owned();
        fframes::svgr!(
            <text
                x="0"
                y={sub_y + 4.0}
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={spec.subtitle_size}
                font-weight="800"
                fill="#000000"
                fill-opacity="0.62"
                filter={sh_url.clone()}
            >
                {txt}
            </text>
        )
    });
    let sub_fg = sub.map(|s| {
        let txt = s.to_owned();
        fframes::svgr!(
            <text
                x="0"
                y={sub_y}
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={spec.subtitle_size}
                font-weight="800"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-opacity="0.70"
                stroke-width={sub_sw}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {txt}
            </text>
        )
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>
                <filter id={sh_id} x="-40%" y="-60%" width="180%" height="220%">
                    <feGaussianBlur stdDeviation={sh_blur} />
                </filter>
                {glow_def}
            </defs>
            {glow_node}
            <text
                x="0"
                y="6"
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={spec.font_size}
                font-weight="900"
                fill="#000000"
                fill-opacity="0.65"
                filter={sh_url}
            >
                {sh_pref}
                {sh_main}
            </text>
            <text
                x="0"
                y="0"
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={spec.font_size}
                font-weight="900"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-opacity="0.72"
                stroke-width={thin_sw}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {fg_pref}
                {fg_main}
            </text>
            {sub_shadow}
            {sub_fg}
        </g>
    )
}

/// Configuration for [`strike_twist_headline`], animating a myth-busting strikethrough morph
/// (e.g., `"Caspian Sea"` -> struck crimson `"Sea"` -> vivid yellow `"Caspian Lake"`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrikeTwistSpec<'a> {
    pub id_suffix: &'a str,
    pub prefix: &'a str,
    pub struck_word: &'a str,
    pub replacement_word: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub font_size: f32,
    /// Horizontal offset from `cx` where the prefix ends (negative) and twist word begins.
    pub split_offset_x: f32,
    /// Approximate pixel width of `struck_word` for the glowing crimson strikethrough bar.
    pub struck_word_width: f32,
    /// Progress `0.0..=1.0` of the red strikethrough bar slashing across `struck_word`.
    pub strike_progress: f32,
    /// Progress `0.0..=1.0` of morphing from `struck_word` into vivid yellow `replacement_word`.
    pub replace_progress: f32,
    pub prefix_glow_hex: &'a str,
    pub replacement_hex: &'a str,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> StrikeTwistSpec<'a> {
    pub const fn new(
        id_suffix: &'a str,
        prefix: &'a str,
        struck_word: &'a str,
        replacement_word: &'a str,
        cx: f32,
        cy: f32,
    ) -> Self {
        Self {
            id_suffix,
            prefix,
            struck_word,
            replacement_word,
            cx,
            cy,
            font_size: 92.0,
            split_offset_x: 78.0,
            struck_word_width: 190.0,
            strike_progress: 0.0,
            replace_progress: 0.0,
            prefix_glow_hex: CYAN_GLOW,
            replacement_hex: ACCENT_YELLOW,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders Geoverum's signature myth-busting headline: luminous white prefix with soft cyan bloom
/// next to a word that turns coral-red under a glowing crimson-rimmed white strikethrough slash,
/// then morphs cleanly into a vivid yellow truth word.
pub fn strike_twist_headline(spec: &StrikeTwistSpec<'_>) -> Svgr<'static> {
    let prefix = spec.prefix.trim();
    let struck = spec.struck_word.trim();
    let repl = spec.replacement_word.trim();
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    if prefix.is_empty() && struck.is_empty() && repl.is_empty() {
        return Svgr::empty();
    }
    let sp = spec.strike_progress.clamp(0.0, 1.0);
    let rp = spec.replace_progress.clamp(0.0, 1.0);
    let tf = transform_trs(spec.cx, spec.cy, 0.0, spec.scale);
    let ty = spec.font_size * 0.34;
    let gap = spec.font_size * 0.24;
    let pref_x = spec.split_offset_x - gap * 0.5;
    let word_x = spec.split_offset_x + gap * 0.5;

    let g_pref_id = format!("gv-st-gp-{}", spec.id_suffix);
    let g_pref_url = format!("url(#{g_pref_id})");
    let g_red_id = format!("gv-st-gr-{}", spec.id_suffix);
    let g_red_url = format!("url(#{g_red_id})");
    let p_glow = spec.prefix_glow_hex.to_owned();
    let r_hex = spec.replacement_hex.to_owned();
    let pref_str = prefix.to_owned();
    let pref_glow_str = prefix.to_owned();

    let struck_op = (1.0 - rp * 1.4).clamp(0.0, 1.0);
    let repl_op = ((rp - 0.25) / 0.75).clamp(0.0, 1.0);
    let struck_fill = if sp > 0.05 { "#FFB8BC" } else { "#FFFFFF" };

    let struck_node = (struck_op > 0.01 && !struck.is_empty()).then(|| {
        let st_txt = struck.to_owned();
        let st_g_base = struck.to_owned();
        let st_g_red = struck.to_owned();
        let bar_x0 = word_x - 8.0;
        let bar_x1 = bar_x0 + (spec.struck_word_width + 16.0) * sp;
        let bar_y = ty - spec.font_size * 0.30;
        let base_glow_op = (1.0 - sp).clamp(0.0, 1.0) * 0.80;
        let base_glow = (base_glow_op > 0.02).then(|| {
            fframes::svgr!(
                <text
                    x={word_x}
                    y={ty}
                    text-anchor="start"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="900"
                    fill={p_glow.clone()}
                    stroke={p_glow.clone()}
                    stroke-width="14"
                    stroke-linejoin="round"
                    filter={g_pref_url.clone()}
                    opacity={base_glow_op}
                >
                    {st_g_base}
                </text>
            )
        });
        let red_glow = (sp > 0.02).then(|| {
            fframes::svgr!(
                <text
                    x={word_x}
                    y={ty}
                    text-anchor="start"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="900"
                    fill={STAMP_RED}
                    stroke={STAMP_RED}
                    stroke-width="14"
                    filter={g_red_url.clone()}
                    opacity={sp * 0.90}
                >
                    {st_g_red}
                </text>
            )
        });
        let strike_bar = (sp > 0.02).then(|| {
            let bw = (bar_x1 - bar_x0).max(2.0);
            fframes::svgr!(
                <g>
                    <rect
                        x={bar_x0}
                        y={bar_y - 7.0}
                        width={bw}
                        height="14"
                        rx="7"
                        fill={STAMP_RED}
                        filter={g_red_url.clone()}
                        opacity="0.95"
                    />
                    <rect
                        x={bar_x0}
                        y={bar_y - 3.25}
                        width={bw}
                        height="6.5"
                        rx="3.25"
                        fill="#FFFFFF"
                    />
                </g>
            )
        });
        fframes::svgr!(
            <g opacity={struck_op}>
                {base_glow}
                {red_glow}
                <text
                    x={word_x}
                    y={ty}
                    text-anchor="start"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="900"
                    fill={struck_fill}
                    stroke={OUTLINE_DARK}
                    stroke-opacity="0.72"
                    stroke-width="2.4"
                    stroke-linejoin="round"
                    paint-order="stroke"
                >
                    {st_txt}
                </text>
                {strike_bar}
            </g>
        )
    });

    let repl_node = (repl_op > 0.01 && !repl.is_empty()).then(|| {
        let rp_txt = repl.to_owned();
        let rp_sh = repl.to_owned();
        let lift_y = (1.0 - repl_op) * 14.0;
        let rtf = format!("translate(0 {lift_y:.2})");
        fframes::svgr!(
            <g transform={rtf} opacity={repl_op}>
                <text
                    x={word_x}
                    y={ty + 4.0}
                    text-anchor="start"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="900"
                    fill="#000000"
                    fill-opacity="0.55"
                    filter={g_pref_url.clone()}
                >
                    {rp_sh}
                </text>
                <text
                    x={word_x}
                    y={ty}
                    text-anchor="start"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="900"
                    fill={r_hex}
                    stroke={OUTLINE_DARK}
                    stroke-opacity="0.72"
                    stroke-width="2.6"
                    stroke-linejoin="round"
                    paint-order="stroke"
                >
                    {rp_txt}
                </text>
            </g>
        )
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>
                <filter id={g_pref_id} x="-50%" y="-60%" width="200%" height="220%">
                    <feGaussianBlur stdDeviation="12" />
                </filter>
                <filter id={g_red_id} x="-50%" y="-60%" width="200%" height="220%">
                    <feGaussianBlur stdDeviation="10" />
                </filter>
            </defs>
            <text
                x={pref_x}
                y={ty}
                text-anchor="end"
                font-family={DISPLAY_FONT}
                font-size={spec.font_size}
                font-weight="900"
                fill={p_glow.clone()}
                stroke={p_glow}
                stroke-width="14"
                stroke-linejoin="round"
                filter={g_pref_url}
                opacity="0.80"
            >
                {pref_glow_str}
            </text>
            <text
                x={pref_x}
                y={ty}
                text-anchor="end"
                font-family={DISPLAY_FONT}
                font-size={spec.font_size}
                font-weight="900"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-opacity="0.65"
                stroke-width="2.4"
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {pref_str}
            </text>
            {struck_node}
            {repl_node}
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

/// Renders an inline map stat headline pairing an oversized accented numeral with a white label
/// using sleek hairline contrast and soft shadow.
pub fn stat_accent_headline(spec: &StatHeadlineSpec<'_>) -> Svgr<'static> {
    let num_trimmed = spec.accent_num.trim();
    let rest_trimmed = spec.rest_text.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if num_trimmed.is_empty() && rest_trimmed.is_empty() {
        return Svgr::empty();
    }
    let build_span = |is_shadow: bool| {
        (!num_trimmed.is_empty()).then(|| {
            let num = num_trimmed.to_owned();
            let col = if is_shadow {
                "#000000".to_owned()
            } else {
                spec.accent_hex.to_owned()
            };
            fframes::svgr!(<tspan fill={col} font-size={spec.accent_size}>{num}</tspan>)
        })
    };
    let rest = if rest_trimmed.is_empty() {
        String::new()
    } else if num_trimmed.is_empty() {
        rest_trimmed.to_owned()
    } else {
        format!(" {rest_trimmed}")
    };
    let sw = (spec.rest_size * 0.045).clamp(1.8, 3.4);

    fframes::svgr!(
        <g opacity={op}>
            <text
                x={spec.cx}
                y={spec.cy + 4.0}
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={spec.rest_size}
                font-weight="900"
                fill="#000000"
                fill-opacity="0.58"
            >
                {build_span(true)}
                {rest.clone()}
            </text>
            <text
                x={spec.cx}
                y={spec.cy}
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={spec.rest_size}
                font-weight="900"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-opacity="0.80"
                stroke-width={sw}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {build_span(false)}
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

/// Renders Geoverum's classic-serif historical era anchor (e.g., archival parchment headers).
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
