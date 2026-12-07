//! Geoverum Show Package typography primitives: bare lower-third subtitles, map-integrated
//! display titles, auto-measured strikethrough twists, clean floating territory labels, and
//! italic editorial annotations with curved arrows.

use fframes::Svgr;

use crate::callouts::{CurvedArrowSpec, curved_pointer_arrow};
use crate::svg::{
    ShadowedText, blur_filter, clamp_brand_stroke, estimate_text_width, glow_text, shadowed_text,
    transform_trs, visible_opacity, visible_scaled_opacity,
};
use crate::theme::{
    ACCENT_YELLOW, ANNOTATION_SERIF_FONT, CYAN_GLOW, DISPLAY_FONT, OUTLINE_DARK, STAMP_RED,
    SUBTITLE_FADE_S, SUBTITLE_FONT_SIZE_1080, SUBTITLE_Y_RATIO,
};

const SUBTITLE_IN_NUDGE_S: f32 = 1.0 / 30.0;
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

/// Renders Geoverum's bare, unboxed lower-third narrator subtitle (white `54 px` Roboto Medium
/// at `y = 72.1%`, hairline dark outline `<= 2.2 px` + grounded soft drop shadow).
pub fn lower_third_subtitle(
    text: &str,
    opacity: f32,
    width: f32,
    height: f32,
    font_family: &str,
) -> Svgr<'static> {
    lower_third_subtitle_with_id("main", text, opacity, width, height, font_family)
}

/// Same as [`lower_third_subtitle`] with an explicit filter `id_suffix` to prevent SVG ID collisions.
pub fn lower_third_subtitle_with_id(
    id_suffix: &str,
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
    let shadow_blur = (size * 0.095).clamp(3.0, 6.0);
    let fid = format!("gv-sub-sh-{id_suffix}");
    let furl = format!("url(#{fid})");
    let filter_def = blur_filter(fid, shadow_blur, "-30%", "-60%", "160%", "220%");
    let text_node = shadowed_text(&ShadowedText {
        font_family,
        font_weight: "500",
        stroke_width: clamp_brand_stroke((size * 0.044).clamp(1.8, 2.4)),
        stroke_opacity: 0.92,
        shadow_dy: 3.5,
        shadow_opacity: 0.90,
        shadow_filter_url: Some(&furl),
        ..ShadowedText::new(trimmed, width * 0.5, height * SUBTITLE_Y_RATIO, size)
    });

    fframes::svgr!(
        <g opacity={op}>
            <defs>{filter_def}</defs>
            {text_node}
        </g>
    )
}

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
    let sw = clamp_brand_stroke(stroke_width);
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
                stroke-opacity={if sw > 0.0 { stroke_opacity } else { 0.0 }}
                stroke-width={sw}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {fg_pref}
                {main_str}
            </text>
        </g>
    )
}

/// Configuration for [`display_title_callout`]: map-integrated tilted/angled bold display titles,
/// two-tone impact lines (`LARGEST lake / by surface area`), and historical year anchors (`1606`).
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

/// Renders a map-integrated geometric display headline with soft grounded drop shadow (stroke `<= 2.5 px`).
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
        clamp_brand_stroke((spec.font_size * 0.024).clamp(1.0, 2.2)),
        0.70,
        6.0,
        0.65,
        Some(&sh_url),
    );
    let sub_node = sub.map(|s| {
        shadowed_text(&ShadowedText {
            stroke_width: clamp_brand_stroke((spec.subtitle_size * 0.028).clamp(1.0, 2.0)),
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

/// Configuration for [`strike_twist_headline`]: auto-measured myth-busting strikethrough morph
/// (`Caspian Sea` -> `Caspian Lake`) with zero manual pixel-offset guessing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrikeTwistSpec<'a> {
    pub id_suffix: &'a str,
    pub prefix: &'a str,
    pub struck_word: &'a str,
    pub replacement_word: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub font_size: f32,
    pub glow_hex: &'a str,
    pub truth_hex: &'a str,
    pub strike_progress: f32,
    pub replace_progress: f32,
    pub rotate_deg: f32,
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
            font_size: 88.0,
            glow_hex: CYAN_GLOW,
            truth_hex: ACCENT_YELLOW,
            strike_progress: 0.0,
            replace_progress: 0.0,
            rotate_deg: 0.0,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders an auto-measured two-word strikethrough twist headline (`prefix + struck -> replacement`).
pub fn strike_twist_headline(spec: &StrikeTwistSpec<'_>) -> Svgr<'static> {
    let pref = spec.prefix.trim();
    let struck = spec.struck_word.trim();
    let repl = spec.replacement_word.trim();
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    if pref.is_empty() && struck.is_empty() && repl.is_empty() {
        return Svgr::empty();
    }

    let sp = spec.strike_progress.clamp(0.0, 1.0);
    let rp = spec.replace_progress.clamp(0.0, 1.0);
    let fs = spec.font_size;
    let gap = fs * 0.28;
    let pref_w = estimate_text_width(pref, fs, true);
    let active_right = if rp > 0.5 { repl } else { struck };
    let right_w = estimate_text_width(active_right, fs, true);
    let total_w = if pref.is_empty() { right_w } else { pref_w + gap + right_w };
    let split_x = -total_w * 0.5 + pref_w;
    let struck_w = estimate_text_width(struck, fs, true).max(fs * 0.8);

    let g_id = format!("gv-st-gl-{}", spec.id_suffix);
    let r_id = format!("gv-st-rd-{}", spec.id_suffix);
    let g_url = format!("url(#{g_id})");
    let r_url = format!("url(#{r_id})");
    let g_def = blur_filter(g_id, (fs * 0.14).clamp(7.0, 16.0), "-50%", "-60%", "200%", "220%");
    let r_def = blur_filter(r_id, (fs * 0.10).clamp(5.0, 12.0), "-50%", "-60%", "200%", "220%");
    let tf = transform_trs(spec.cx, spec.cy, spec.rotate_deg, spec.scale);
    let sw = clamp_brand_stroke((fs * 0.022).clamp(1.0, 2.0));

    let pref_nodes = (!pref.is_empty()).then(|| {
        let px = split_x - gap * 0.45;
        let gl = glow_text(pref, px, 0.0, "end", DISPLAY_FONT, fs, spec.glow_hex, fs * 0.10, &g_url, 0.80);
        let fg = shadowed_text(&ShadowedText {
            anchor: "end",
            font_weight: "900",
            stroke_width: sw,
            shadow_dy: 4.0,
            ..ShadowedText::new(pref, px, 0.0, fs)
        });
        fframes::svgr!(<g>{gl}{fg}</g>)
    });

    let right_x = if pref.is_empty() { 0.0 } else { split_x + gap * 0.55 };
    let right_anchor = if pref.is_empty() { "middle" } else { "start" };
    let struck_op = (1.0 - rp).clamp(0.0, 1.0);
    let struck_nodes = (struck_op > 0.01 && !struck.is_empty()).then(|| {
        let fill = if sp > 0.05 { "#FFC4CC" } else { "#FFFFFF" };
        let gcol = if sp > 0.05 { STAMP_RED } else { spec.glow_hex };
        let gl = glow_text(struck, right_x, 0.0, right_anchor, DISPLAY_FONT, fs, gcol, fs * 0.11, &r_url, 0.85);
        let fg = shadowed_text(&ShadowedText {
            anchor: right_anchor,
            font_weight: "900",
            fill_hex: fill,
            stroke_width: sw,
            shadow_dy: 4.0,
            ..ShadowedText::new(struck, right_x, 0.0, fs)
        });
        let bar_x0 = if pref.is_empty() { -struck_w * 0.5 - 8.0 } else { right_x - 8.0 };
        let bar_w = (struck_w + 16.0) * sp;
        let slash = (sp > 0.01).then(|| {
            let bar_y = -fs * 0.34;
            let bar_h = (fs * 0.105).clamp(7.0, 12.0);
            fframes::svgr!(
                <g>
                    <rect x={bar_x0} y={bar_y} width={bar_w} height={bar_h} rx={bar_h * 0.5} fill={STAMP_RED} filter={r_url.clone()} opacity="0.95" />
                    <rect x={bar_x0} y={bar_y + 1.0} width={bar_w} height={(bar_h - 2.0).max(3.0)} rx={bar_h * 0.5} fill="#FFFFFF" stroke={STAMP_RED} stroke-width="2.0" />
                </g>
            )
        });
        fframes::svgr!(<g opacity={struck_op}>{gl}{fg}{slash}</g>)
    });

    let repl_nodes = (rp > 0.01 && !repl.is_empty()).then(|| {
        let pop = 0.84 + 0.16 * rp;
        let rtf = format!("translate({right_x:.1} 0) scale({pop:.4})");
        let gl = glow_text(repl, 0.0, 0.0, right_anchor, DISPLAY_FONT, fs, spec.truth_hex, fs * 0.10, &g_url, 0.58);
        let fg = shadowed_text(&ShadowedText {
            anchor: right_anchor,
            font_weight: "900",
            fill_hex: spec.truth_hex,
            stroke_width: sw,
            shadow_dy: 4.0,
            ..ShadowedText::new(repl, 0.0, 0.0, fs)
        });
        fframes::svgr!(<g transform={rtf} opacity={rp}>{gl}{fg}</g>)
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>{g_def}{r_def}</defs>
            {pref_nodes}
            {struck_nodes}
            {repl_nodes}
        </g>
    )
}

/// Configuration for [`territory_label`]: clean floating white or two-tone map-embedded label
/// (`UNION`, `CONFEDERATION`, `Black Sea`, `North Dakota`, `Vancouver`) replacing dark-pill spam.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerritoryLabelSpec<'a> {
    pub id_suffix: &'a str,
    pub accent_prefix: &'a str,
    pub label: &'a str,
    pub x: f32,
    pub y: f32,
    pub font_size: f32,
    pub accent_hex: &'a str,
    pub glow_hex: Option<&'a str>,
    pub rotate_deg: f32,
    pub opacity: f32,
}

impl<'a> TerritoryLabelSpec<'a> {
    pub const fn new(id_suffix: &'a str, label: &'a str, x: f32, y: f32) -> Self {
        Self {
            id_suffix,
            accent_prefix: "",
            label,
            x,
            y,
            font_size: 46.0,
            accent_hex: ACCENT_YELLOW,
            glow_hex: None,
            rotate_deg: 0.0,
            opacity: 1.0,
        }
    }
}

/// Renders a clean floating map-embedded territory/city/sea label with soft drop shadow (zero pill box).
pub fn territory_label(spec: &TerritoryLabelSpec<'_>) -> Svgr<'static> {
    let prefix = spec.accent_prefix.trim();
    let label = spec.label.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if prefix.is_empty() && label.is_empty() {
        return Svgr::empty();
    }
    let sh_id = format!("gv-tl-sh-{}", spec.id_suffix);
    let sh_url = format!("url(#{sh_id})");
    let sh_def = blur_filter(sh_id, (spec.font_size * 0.09).clamp(3.0, 8.0), "-40%", "-60%", "180%", "220%");
    let (glow_def, glow_node) = match spec.glow_hex {
        Some(ghex) => {
            let gid = format!("gv-tl-gl-{}", spec.id_suffix);
            let gurl = format!("url(#{gid})");
            let combined = if prefix.is_empty() { label.to_owned() } else { format!("{prefix} {label}") };
            (
                Some(blur_filter(gid, (spec.font_size * 0.16).clamp(6.0, 14.0), "-50%", "-60%", "200%", "220%")),
                Some(glow_text(&combined, 0.0, 0.0, "middle", DISPLAY_FONT, spec.font_size, ghex, spec.font_size * 0.10, &gurl, 0.72)),
            )
        }
        None => (None, None),
    };
    let tf = transform_trs(spec.x, spec.y, spec.rotate_deg, 1.0);
    let pair = two_tone_text_pair(
        prefix,
        label,
        0.0,
        0.0,
        spec.font_size,
        spec.font_size,
        spec.accent_hex,
        clamp_brand_stroke((spec.font_size * 0.032).clamp(1.0, 2.0)),
        0.72,
        3.5,
        0.68,
        Some(&sh_url),
    );
    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>{sh_def}{glow_def}</defs>
            {glow_node}
            {pair}
        </g>
    )
}

/// Quadratic Bezier control points `(start, control, end)` for an organic pointer arrow.
pub type QuadraticArrow = ((f32, f32), (f32, f32), (f32, f32));

/// Configuration for [`organic_annotation`]: italic editorial annotation (`Paratethys`,
/// `Tristan da Cunha`, `William Glass`) using a verified italic font from `MANIFEST.json`
/// plus an optional quadratic curved pointer arrow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrganicAnnotationSpec<'a> {
    pub id_suffix: &'a str,
    pub text: &'a str,
    pub x: f32,
    pub y: f32,
    pub font_family: &'a str,
    pub font_size: f32,
    pub color_hex: &'a str,
    pub rotate_deg: f32,
    pub arrow: Option<QuadraticArrow>,
    pub arrow_progress: f32,
    pub opacity: f32,
}

impl<'a> OrganicAnnotationSpec<'a> {
    pub const fn new(id_suffix: &'a str, text: &'a str, x: f32, y: f32) -> Self {
        Self {
            id_suffix,
            text,
            x,
            y,
            font_family: ANNOTATION_SERIF_FONT,
            font_size: 48.0,
            color_hex: "#FFFFFF",
            rotate_deg: 0.0,
            arrow: None,
            arrow_progress: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders an italic editorial map annotation with optional quadratic curved open-chevron pointer.
pub fn organic_annotation(spec: &OrganicAnnotationSpec<'_>) -> Svgr<'static> {
    let txt = spec.text.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if txt.is_empty() {
        return Svgr::empty();
    }
    let sh_id = format!("gv-oa-sh-{}", spec.id_suffix);
    let sh_url = format!("url(#{sh_id})");
    let sh_def = blur_filter(sh_id, 4.0, "-40%", "-60%", "180%", "220%");
    let tf = transform_trs(spec.x, spec.y, spec.rotate_deg, 1.0);
    let label_node = shadowed_text(&ShadowedText {
        font_family: spec.font_family,
        font_weight: "400",
        font_style: "italic",
        fill_hex: spec.color_hex,
        stroke_width: clamp_brand_stroke(1.4),
        stroke_opacity: 0.65,
        shadow_dy: 3.0,
        shadow_opacity: 0.72,
        shadow_filter_url: Some(&sh_url),
        ..ShadowedText::new(txt, 0.0, 0.0, spec.font_size)
    });
    let arrow_node = spec.arrow.map(|(start, control, end)| {
        curved_pointer_arrow(&CurvedArrowSpec {
            color_hex: spec.color_hex,
            progress: spec.arrow_progress,
            opacity: 1.0,
            ..CurvedArrowSpec::new(start, control, end)
        })
    });
    fframes::svgr!(
        <g opacity={op}>
            <defs>{sh_def}</defs>
            {arrow_node}
            <g transform={tf}>{label_node}</g>
        </g>
    )
}
