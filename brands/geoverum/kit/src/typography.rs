//! Geoverum Show Package typography modules: sleek lower-third subtitles, soft-shadow display
//! titles, strikethrough twist headlines, atmospheric neon headlines, inline stat headlines, and
//! historical era headers.

use fframes::Svgr;

use crate::svg::{
    ShadowedText, blur_filter, glow_text, shadowed_text, transform_trs, visible_opacity,
    visible_scaled_opacity,
};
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
    let size = SUBTITLE_FONT_SIZE_1080 * (width / 1080.0);
    let shadow_blur = (size * 0.09).clamp(3.0, 6.0);
    let filter_def = blur_filter("gv-sub-shadow".to_owned(), shadow_blur, "-30%", "-60%", "160%", "220%");
    let text_node = shadowed_text(&ShadowedText {
        font_family,
        font_weight: "500",
        stroke_width: (size * 0.045).clamp(1.8, 3.0),
        stroke_opacity: 0.82,
        shadow_dy: 3.0,
        shadow_opacity: 0.72,
        shadow_filter_url: Some("url(#gv-sub-shadow)"),
        ..ShadowedText::new(trimmed, width * 0.5, height * SUBTITLE_Y_RATIO, size)
    });

    fframes::svgr!(
        <g opacity={op}>
            <defs>{filter_def}</defs>
            {text_node}
        </g>
    )
}

/// Renders a shared two-tone (`accent_prefix` + `main_text`) drop-shadow + foreground `<text>` pair.
#[allow(clippy::too_many_arguments)]
fn two_tone_text_pair(
    prefix: &str,
    main: &str,
    x: f32,
    y: f32,
    accent_size: f32,
    main_size: f32,
    accent_hex: &str,
    stroke_width: f32,
    stroke_opacity: f32,
    shadow_dy: f32,
    shadow_opacity: f32,
    shadow_filter_url: Option<&str>,
) -> Svgr<'static> {
    let make_prefix = |is_shadow: bool| {
        (!prefix.is_empty()).then(|| {
            let txt = prefix.to_owned();
            let fill = if is_shadow { "#000000".to_owned() } else { accent_hex.to_owned() };
            fframes::svgr!(<tspan fill={fill} font-size={accent_size}>{txt}</tspan>)
        })
    };
    let main_str = if main.is_empty() {
        String::new()
    } else if prefix.is_empty() {
        main.to_owned()
    } else {
        format!(" {main}")
    };
    let sh_pref = make_prefix(true);
    let fg_pref = make_prefix(false);
    let shadow_inner = fframes::svgr!(
        <text
            x={x}
            y={y + shadow_dy}
            text-anchor="middle"
            font-family={DISPLAY_FONT}
            font-size={main_size}
            font-weight="900"
            fill="#000000"
            fill-opacity={shadow_opacity}
        >
            {sh_pref}
            {main_str.clone()}
        </text>
    );
    let shadow_node = if let Some(furl) = shadow_filter_url {
        let f = furl.to_owned();
        fframes::svgr!(<g filter={f}>{shadow_inner}</g>)
    } else {
        shadow_inner
    };

    fframes::svgr!(
        <g>
            {shadow_node}
            <text
                x={x}
                y={y}
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={main_size}
                font-weight="900"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-opacity={stroke_opacity}
                stroke-width={stroke_width}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {fg_pref}
                {main_str}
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
/// second subtitle line.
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
    let sh_def = blur_filter(sh_id, (spec.font_size * 0.085).clamp(4.0, 11.0), "-40%", "-60%", "180%", "220%");
    let tf = transform_trs(spec.cx, spec.cy, spec.rotate_deg, spec.scale);

    let (glow_def, glow_node) = match spec.glow_hex {
        Some(ghex) => {
            let gid = format!("gv-dt-gl-{}", spec.id_suffix);
            let gurl = format!("url(#{gid})");
            let full_line = match (prefix.is_empty(), main.is_empty()) {
                (true, _) => main.to_owned(),
                (_, true) => prefix.to_owned(),
                _ => format!("{prefix} {main}"),
            };
            (
                Some(blur_filter(gid, (spec.font_size * 0.16).clamp(8.0, 20.0), "-50%", "-60%", "200%", "220%")),
                Some(glow_text(&full_line, 0.0, 0.0, "middle", DISPLAY_FONT, spec.font_size, ghex, spec.font_size * 0.12, &gurl, 0.78)),
            )
        }
        None => (None, None),
    };

    let main_pair = two_tone_text_pair(
        prefix,
        main,
        0.0,
        0.0,
        spec.accent_size,
        spec.font_size,
        spec.accent_hex,
        (spec.font_size * 0.028).clamp(1.2, 2.8),
        0.72,
        6.0,
        0.65,
        Some(&sh_url),
    );
    let sub_node = sub.map(|s| {
        shadowed_text(&ShadowedText {
            stroke_width: (spec.subtitle_size * 0.032).clamp(1.2, 2.4),
            stroke_opacity: 0.70,
            shadow_dy: 4.0,
            shadow_opacity: 0.62,
            shadow_filter_url: Some(&sh_url),
            ..ShadowedText::new(s, 0.0, spec.font_size * 0.62 + spec.subtitle_size * 0.35, spec.subtitle_size)
        })
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>
                {sh_def}
                {glow_def}
            </defs>
            {glow_node}
            {main_pair}
            {sub_node}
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

    let struck_op = (1.0 - rp * 1.4).clamp(0.0, 1.0);
    let repl_op = ((rp - 0.25) / 0.75).clamp(0.0, 1.0);

    let struck_node = (struck_op > 0.01 && !struck.is_empty()).then(|| {
        let base_glow_op = (1.0 - sp).clamp(0.0, 1.0) * 0.80;
        let base_glow = (base_glow_op > 0.02).then(|| {
            glow_text(struck, word_x, ty, "start", DISPLAY_FONT, spec.font_size, spec.prefix_glow_hex, 14.0, &g_pref_url, base_glow_op)
        });
        let red_glow = (sp > 0.02).then(|| {
            glow_text(struck, word_x, ty, "start", DISPLAY_FONT, spec.font_size, STAMP_RED, 14.0, &g_red_url, sp * 0.90)
        });
        let word_fg = shadowed_text(&ShadowedText {
            anchor: "start",
            font_weight: "900",
            fill_hex: if sp > 0.05 { "#FFB8BC" } else { "#FFFFFF" },
            stroke_width: 2.4,
            shadow_opacity: 0.0,
            ..ShadowedText::new(struck, word_x, ty, spec.font_size)
        });
        let strike_bar = (sp > 0.02).then(|| {
            let bar_x0 = word_x - 8.0;
            let bw = ((spec.struck_word_width + 16.0) * sp).max(2.0);
            let bar_y = ty - spec.font_size * 0.30;
            fframes::svgr!(
                <g>
                    <rect x={bar_x0} y={bar_y - 7.0} width={bw} height="14" rx="7" fill={STAMP_RED} filter={g_red_url.clone()} opacity="0.95" />
                    <rect x={bar_x0} y={bar_y - 3.25} width={bw} height="6.5" rx="3.25" fill="#FFFFFF" />
                </g>
            )
        });
        fframes::svgr!(
            <g opacity={struck_op}>
                {base_glow}
                {red_glow}
                {word_fg}
                {strike_bar}
            </g>
        )
    });

    let repl_node = (repl_op > 0.01 && !repl.is_empty()).then(|| {
        let rtf = format!("translate(0 {:.2})", (1.0 - repl_op) * 14.0);
        let repl_text = shadowed_text(&ShadowedText {
            anchor: "start",
            font_weight: "900",
            fill_hex: spec.replacement_hex,
            stroke_width: 2.6,
            shadow_dy: 4.0,
            shadow_opacity: 0.55,
            shadow_filter_url: Some(&g_pref_url),
            ..ShadowedText::new(repl, word_x, ty, spec.font_size)
        });
        fframes::svgr!(<g transform={rtf} opacity={repl_op}>{repl_text}</g>)
    });

    let pref_glow = glow_text(prefix, pref_x, ty, "end", DISPLAY_FONT, spec.font_size, spec.prefix_glow_hex, 14.0, &g_pref_url, 0.80);
    let pref_fg = shadowed_text(&ShadowedText {
        anchor: "end",
        font_weight: "900",
        stroke_width: 2.4,
        stroke_opacity: 0.65,
        shadow_opacity: 0.0,
        ..ShadowedText::new(prefix, pref_x, ty, spec.font_size)
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>
                {blur_filter(g_pref_id, 12.0, "-50%", "-60%", "200%", "220%")}
                {blur_filter(g_red_id, 10.0, "-50%", "-60%", "200%", "220%")}
            </defs>
            {pref_glow}
            {pref_fg}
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
    let txt_m = trimmed.to_owned();
    let tf = transform_trs(spec.cx, spec.cy, spec.rotate_deg, spec.scale);
    let ty = spec.font_size * 0.35;
    let glow_sw = (spec.font_size * 0.16).clamp(10.0, 26.0);
    let blur_std = if spec.backdrop_ellipse { 18.0 } else { 14.0 };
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
    let bloom = glow_text(trimmed, 0.0, ty, "middle", spec.font_family, spec.font_size, spec.glow_hex, glow_sw, &furl, 0.92);

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>
                {blur_filter(fid, blur_std, "-80%", "-80%", "260%", "260%")}
                {aura_grad}
            </defs>
            {ellipse_node}
            {bloom}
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
    let pair = two_tone_text_pair(
        num_trimmed,
        rest_trimmed,
        spec.cx,
        spec.cy,
        spec.accent_size,
        spec.rest_size,
        spec.accent_hex,
        (spec.rest_size * 0.045).clamp(1.8, 3.4),
        0.80,
        4.0,
        0.58,
        None,
    );
    fframes::svgr!(<g opacity={op}>{pair}</g>)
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
    let node = shadowed_text(&ShadowedText {
        font_family: SERIF_FONT,
        font_weight: "700",
        fill_hex: spec.fill_hex,
        shadow_dx: 3.0,
        shadow_dy: 5.0,
        shadow_opacity: if spec.with_shadow { 0.42 } else { 0.0 },
        ..ShadowedText::new(trimmed, 0.0, 0.0, spec.font_size)
    });
    fframes::svgr!(<g transform={tf} opacity={op}>{node}</g>)
}
