//! Geoverum signature typography & per-unit text animations (calibrated at 30 FPS).

use crate::camera::{clamp01, ease_in_expo, ease_in_out_cubic, ease_out_cubic, ease_out_expo, lerp};
use crate::glow::GlowPreset;
use crate::tokens::{colors, fonts, timing};
use fframes::{FFramesContext, FontQuery, Frame, Svgr, svgr};

/// Timed phrase cue for Geoverum's clean editorial subtitle track.
#[derive(Debug, Clone, Copy)]
pub struct EditorialCue<'a> {
    pub start_f: f64,
    pub end_f: f64,
    pub text: &'a str,
}

/// Render Geoverum's calibrated editorial subtitle track at default 46px size:
/// - 4-frame cubic ease-out fade-in, 0-frame hard cut-out
/// - Roboto Medium 46px, crisp tight dark drop shadow, zero pill box.
pub fn render_editorial_subtitle<'a>(
    frame_1idx: f64,
    cues: &[EditorialCue<'a>],
    y: f64,
) -> Svgr<'a> {
    render_editorial_subtitle_sized(frame_1idx, cues, y, fonts::SUBTITLE_EDITORIAL_SIZE)
}

/// Render Geoverum's calibrated editorial subtitle track at an explicit font size.
pub fn render_editorial_subtitle_sized<'a>(
    frame_1idx: f64,
    cues: &[EditorialCue<'a>],
    y: f64,
    font_size: usize,
) -> Svgr<'a> {
    cues.iter()
        .find(|c| frame_1idx >= c.start_f && frame_1idx <= c.end_f)
        .map_or_else(Svgr::empty, |cue| {
            let op = ease_out_cubic((frame_1idx - cue.start_f + 1.0) / timing::SUBTITLE_FADE_IN_FRAMES);
            svgr!(
                <g opacity={op}>
                    <text
                        x="540"
                        y={y + 2.2}
                        font-family={fonts::SUBTITLE_EDITORIAL}
                        font-size={font_size}
                        font-weight={fonts::SUBTITLE_EDITORIAL_WEIGHT}
                        letter-spacing="-0.2"
                        fill="#040c12"
                        opacity="0.92"
                        text-anchor="middle"
                        filter="url(#geo-sub-shadow)"
                    >
                        {cue.text}
                    </text>
                    <text
                        x="540"
                        y={y}
                        font-family={fonts::SUBTITLE_EDITORIAL}
                        font-size={font_size}
                        font-weight={fonts::SUBTITLE_EDITORIAL_WEIGHT}
                        letter-spacing="-0.2"
                        fill={colors::TEXT_SUBTITLE}
                        text-anchor="middle"
                    >
                        {cue.text}
                    </text>
                </g>
            )
        })
}

/// Progressive per-character reveal string slice (UTF-8 safe) for map-integrated labels
/// such as `Rocky Mountains`, `Cascade Range`, `Pacific Ocean`, and `Gulf of Mexico`.
pub fn reveal_prefix(text: &str, progress: f64) -> &str {
    let total = text.chars().count();
    let count = ((clamp01(progress) * total as f64).ceil() as usize).min(total);
    if count == 0 {
        return "";
    }
    match text.char_indices().nth(count) {
        Some((byte_idx, _)) => &text[..byte_idx],
        None => text,
    }
}

/// Render a map-integrated geographic label (water or terrain) that feels physically fused to
/// the surface: NO harsh thick black outline — instead uses soft tinted ambient drop shadow +
/// subtle hairline rim and a sliding `<clipPath>` horizontal wipe synced with `reveal_p`
/// (preserving native `HarfBuzz` kerning with zero horizontal center shift).
#[allow(clippy::too_many_arguments)]
pub fn render_map_integrated_label<'a>(
    text: &'a str,
    reveal_p: f64,
    x: f64,
    y: f64,
    font_size: usize,
    rot_deg: f64,
    fill: &'a str,
    shadow_color: &'a str,
    shadow_opacity: f64,
    hairline_stroke: Option<(&'a str, f64)>,
    opacity: f64,
) -> Svgr<'a> {
    let p = clamp01(reveal_p);
    if text.is_empty() || p <= 0.01 || opacity <= 0.01 {
        return Svgr::empty();
    }
    let tf = format!("rotate({rot_deg:.2} {x:.1} {y:.1})");
    let (stroke_c, stroke_w) = hairline_stroke.unwrap_or(("none", 0.0));
    let est_w = (text.chars().count() as f64 * font_size as f64 * 0.72 + 48.0).max(160.0);
    let clip_x = x - est_w * 0.5;
    let clip_y = y - font_size as f64 * 1.15;
    let clip_h = font_size as f64 * 1.65;
    let clip_w = est_w * p;
    let safe_id: String = text
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(16)
        .collect();
    let clip_id = format!("map-lbl-{safe_id}-{}", x.round() as i64);

    svgr!(
        <g opacity={opacity} transform={tf}>
            <defs>
                <clipPath id={clip_id.clone()}>
                    <rect x={format!("{clip_x:.2}")} y={format!("{clip_y:.2}")} width={format!("{clip_w:.2}")} height={format!("{clip_h:.2}")} />
                </clipPath>
            </defs>
            <g clip-path={format!("url(#{clip_id})")}>
                <text
                    x={x + 2.5}
                    y={y + 4.5}
                    font-family={fonts::DISPLAY_HEAVY}
                    font-size={font_size}
                    font-weight={fonts::DISPLAY_HEAVY_WEIGHT}
                    fill={shadow_color}
                    opacity={shadow_opacity}
                    text-anchor="middle"
                    filter="url(#geo-text-shadow)"
                >
                    {text}
                </text>
                <text
                    x={x}
                    y={y}
                    font-family={fonts::DISPLAY_HEAVY}
                    font-size={font_size}
                    font-weight={fonts::DISPLAY_HEAVY_WEIGHT}
                    fill={fill}
                    stroke={stroke_c}
                    stroke-width={stroke_w}
                    paint-order="stroke"
                    text-anchor="middle"
                >
                    {text}
                </text>
            </g>
        </g>
    )
}

/// Render per-character 0 -> 1 scale-pop staggered callout line with optional selective Deep Glow
/// on the first `glow_first_n_chars` characters (e.g. `"NOT"` in `"NOT as simple"`).
/// Place inside the map camera `<g>` so it rotates & zooms natively in map-space.
#[allow(clippy::too_many_arguments)]
pub fn render_char_stagger_line<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    frame_1idx: f64,
    start_f: f64,
    text: &'a str,
    start_x: f64,
    baseline_y: f64,
    font_size: usize,
    glow_first_n_chars: usize,
    glow: GlowPreset,
) -> Svgr<'a> {
    let font = FontQuery {
        family: fonts::DISPLAY_HEAVY,
        size: font_size,
        weight: fonts::DISPLAY_HEAVY_WEIGHT,
        ..Default::default()
    };
    let (c_wide, c_mid, c_tight) = glow.colors();
    let tracking = -1.2;

    let mut nodes: Vec<Svgr<'a>> = Vec::new();
    let mut cursor_x = start_x;
    let mut active_idx: usize = 0;

    for (raw_idx, (byte_idx, ch)) in text.char_indices().enumerate() {
        let ch_slice = &text[byte_idx..byte_idx + ch.len_utf8()];
        let adv = if ch == ' ' {
            font_size as f64 * 0.27
        } else {
            frame
                .text_width(ctx, font, ch_slice)
                .map_or(font_size as f64 * 0.56, |w| w as f64)
                + tracking
        };

        if ch != ' ' {
            let local_t = (frame_1idx - (start_f + active_idx as f64 * timing::CHAR_STAGGER_STEP_FRAMES))
                / timing::CHAR_SCALE_DUR_FRAMES;
            active_idx += 1;

            if local_t > 0.0 {
                let s = ease_out_cubic(local_t);
                let cx = cursor_x + adv * 0.5;
                let cy = baseline_y - font_size as f64 * 0.34;
                let tf = format!(
                    "translate({cx:.2} {cy:.2}) scale({s:.4}) translate({nx:.2} {ny:.2})",
                    nx = -cx,
                    ny = -cy
                );

                if raw_idx < glow_first_n_chars {
                    nodes.push(svgr!(
                        <g transform={tf}>
                            <text x={cursor_x} y={baseline_y} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={c_wide} opacity="0.68" filter="url(#geo-glow-wide)">{ch_slice}</text>
                            <text x={cursor_x} y={baseline_y} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={c_mid} opacity="0.92" filter="url(#geo-glow-mid)">{ch_slice}</text>
                            <text x={cursor_x} y={baseline_y} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={c_tight} opacity="0.98" filter="url(#geo-glow-tight)">{ch_slice}</text>
                            <text x={cursor_x} y={baseline_y} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={colors::TEXT_HERO}>{ch_slice}</text>
                        </g>
                    ));
                } else {
                    nodes.push(svgr!(
                        <g transform={tf}>
                            <text x={cursor_x} y={baseline_y} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill="#000000" opacity="0.62" filter="url(#geo-text-shadow)">{ch_slice}</text>
                            <text x={cursor_x} y={baseline_y} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={colors::TEXT_HERO}>{ch_slice}</text>
                        </g>
                    ));
                }
            }
        }
        cursor_x += adv;
    }

    Svgr::from(nodes)
}

/// Camera-plane Z-Slam title (4.5x -> 1.0x exponential ease-out over 23 frames with Deep Glow,
/// e.g. `"Darién Gap"`, `"1845"`, `"1907"`).
#[allow(clippy::too_many_arguments)]
pub fn render_z_slam_title(
    frame_1idx: f64,
    start_f: f64,
    text: &str,
    cx: f64,
    cy: f64,
    font_size: usize,
    glow: GlowPreset,
) -> Svgr<'_> {
    if frame_1idx < start_f {
        return Svgr::empty();
    }
    let p = ease_out_expo((frame_1idx - start_f) / timing::Z_SLAM_DUR_FRAMES);
    let scale = lerp(timing::Z_SLAM_START_SCALE, 1.0, p);
    let alpha = clamp01((frame_1idx - start_f + 1.0) / 4.0);
    let (c_wide, c_mid, c_tight) = glow.colors();
    let tf = format!(
        "translate({cx:.2} {cy:.2}) scale({scale:.4}) translate({nx:.2} {ny:.2})",
        nx = -cx,
        ny = -cy
    );

    svgr!(
        <g opacity={alpha} transform={tf}>
            <text x={cx} y={cy} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={c_wide} opacity="0.72" text-anchor="middle" filter="url(#geo-glow-wide)">{text}</text>
            <text x={cx} y={cy} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={c_mid} opacity="0.92" text-anchor="middle" filter="url(#geo-glow-mid)">{text}</text>
            <text x={cx} y={cy} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={c_tight} opacity="0.96" text-anchor="middle" filter="url(#geo-glow-tight)">{text}</text>
            <text x={cx} y={cy} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={colors::TEXT_HERO} text-anchor="middle">{text}</text>
        </g>
    )
}

/// Compute ease-out numeric ticker value (e.g. 0 -> 80 over 30 frames).
pub fn eval_number_ticker(frame_1idx: f64, start_f: f64, dur_f: f64, from: f64, to: f64) -> f64 {
    let p = ease_out_cubic((frame_1idx - start_f) / dur_f.max(1.0));
    lerp(from, to, p)
}

/// Compute traveling overshoot wave scale for icon `idx` (0 -> 1.55x -> 1.0x).
pub fn eval_icon_wave_scale(frame_1idx: f64, start_f: f64, idx: usize) -> f64 {
    let local = frame_1idx - (start_f + idx as f64 * timing::ICON_WAVE_STEP_FRAMES);
    if local <= 0.0 {
        return 0.0;
    }
    let t = clamp01(local / timing::ICON_WAVE_SETTLE_FRAMES);
    if t < 0.35 {
        let up = ease_out_cubic(t / 0.35);
        lerp(0.0, timing::ICON_WAVE_OVERSHOOT, up)
    } else {
        let down = ease_out_cubic((t - 0.35) / 0.65);
        lerp(timing::ICON_WAVE_OVERSHOOT, 1.0, down)
    }
}

/// Camera-plane Z-Slam title supporting calibrated fast hook slams (`12f`), hero slams (`23f`),
/// neo-grotesque typography, optional Deep Glow or drop shadow, and optional 8-frame reverse
/// Z-slam exit flying back past the camera lens.
#[allow(clippy::too_many_arguments)]
pub fn render_z_slam_title_with_exit<'a>(
    frame_1idx: f64,
    start_f: f64,
    slam_dur_f: f64,
    exit_start_f: Option<f64>,
    text: &'a str,
    cx: f64,
    cy: f64,
    font_family: &'a str,
    font_size: usize,
    fill: &'a str,
    glow: Option<GlowPreset>,
) -> Svgr<'a> {
    if frame_1idx < start_f {
        return Svgr::empty();
    }
    if let Some(ef) = exit_start_f
        && frame_1idx >= ef + timing::Z_SLAM_REVERSE_EXIT_FRAMES
    {
        return Svgr::empty();
    }

    let in_p = ease_out_expo((frame_1idx - start_f) / slam_dur_f.max(1.0));
    let mut scale = lerp(timing::Z_SLAM_START_SCALE, 1.0, in_p);
    let mut alpha = clamp01((frame_1idx - start_f + 1.0) / 3.0);

    if let Some(ef) = exit_start_f
        && frame_1idx >= ef
    {
        let out_p = ease_in_expo((frame_1idx - ef) / timing::Z_SLAM_REVERSE_EXIT_FRAMES);
        scale = lerp(1.0, timing::Z_SLAM_START_SCALE, out_p);
        alpha *= clamp01(1.0 - (out_p - 0.65).max(0.0) / 0.35);
    }

    let tf = format!(
        "translate({cx:.2} {cy:.2}) scale({scale:.4}) translate({nx:.2} {ny:.2})",
        nx = -cx,
        ny = -cy
    );

    if let Some(preset) = glow {
        let (c_wide, c_mid, c_tight) = preset.colors();
        svgr!(
            <g opacity={alpha} transform={tf}>
                <text x={cx} y={cy} font-family={font_family} font-size={font_size} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={c_wide} opacity="0.72" text-anchor="middle" filter="url(#geo-glow-wide)">{text}</text>
                <text x={cx} y={cy} font-family={font_family} font-size={font_size} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={c_mid} opacity="0.90" text-anchor="middle" filter="url(#geo-glow-mid)">{text}</text>
                <text x={cx} y={cy} font-family={font_family} font-size={font_size} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={c_tight} opacity="0.96" text-anchor="middle" filter="url(#geo-glow-tight)">{text}</text>
                <text x={cx} y={cy} font-family={font_family} font-size={font_size} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={fill} text-anchor="middle">{text}</text>
            </g>
        )
    } else {
        svgr!(
            <g opacity={alpha} transform={tf}>
                <text x={cx + 3.0} y={cy + 5.0} font-family={font_family} font-size={font_size} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.65" text-anchor="middle" filter="url(#geo-text-shadow)">{text}</text>
                <text x={cx} y={cy} font-family={font_family} font-size={font_size} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={fill} text-anchor="middle">{text}</text>
            </g>
        )
    }
}

/// Render an authentic sharp-cornered (`rx=0`, zero border stroke) yellow editorial highlighter
/// tape label wiping left-to-right over 13 frames (`North Holland`, `Amsterdam`, `Rotterdam`).
#[allow(clippy::too_many_arguments)]
pub fn render_highlighter_tape_label<'a>(
    frame_1idx: f64,
    start_f: f64,
    clip_id: &'a str,
    text: &'a str,
    left_x: f64,
    baseline_y: f64,
    bar_width: f64,
    font_size: usize,
) -> Svgr<'a> {
    if frame_1idx < start_f {
        return Svgr::empty();
    }
    let p = ease_out_cubic((frame_1idx - start_f) / timing::HIGHLIGHTER_WIPE_FRAMES);
    if p <= 0.01 {
        return Svgr::empty();
    }
    let bar_h = font_size as f64 * 1.38;
    let bar_y = baseline_y - font_size as f64 * 1.02;
    let cur_w = bar_width * p;
    let text_x = left_x + font_size as f64 * 0.34;
    let clip_url = format!("url(#{clip_id})");

    svgr!(
        <g>
            <defs>
                <clipPath id={clip_id}>
                    <rect x={left_x} y={bar_y - 4.0} width={cur_w} height={bar_h + 14.0} />
                </clipPath>
            </defs>
            <rect
                x={left_x + 3.0}
                y={bar_y + 5.0}
                width={cur_w}
                height={bar_h}
                fill="#000000"
                opacity="0.45"
                filter="url(#geo-text-shadow)"
            />
            <rect
                x={left_x}
                y={bar_y}
                width={cur_w}
                height={bar_h}
                fill={colors::HIGHLIGHTER_YELLOW}
            />
            <g clip-path={clip_url}>
                <text
                    x={text_x}
                    y={baseline_y}
                    font-family={fonts::DISPLAY_NEOGROTESK}
                    font-size={font_size}
                    font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT}
                    fill={colors::HIGHLIGHTER_INK}
                >
                    {text}
                </text>
            </g>
        </g>
    )
}

/// Phase progress for Geoverum's 16-frame etymology word-morph animation (`Deutsch -> Dutch`):
/// returns `(dropped_scale, slash_opacity, kerning_close_progress)`.
pub fn eval_word_morph_collapse(frame_1idx: f64, start_f: f64) -> (f64, f64, f64) {
    let local = frame_1idx - start_f;
    if local <= 0.0 {
        return (1.0, 0.0, 0.0);
    }
    let slash_p = clamp01(local / timing::WORD_MORPH_SLASH_FRAMES);
    let dropped_scale = 1.0 - ease_out_cubic(slash_p);
    let slash_opacity = if slash_p < 1.0 {
        (1.0 - (slash_p - 0.7).max(0.0) / 0.3).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let close_p = ease_in_out_cubic((local - timing::WORD_MORPH_SLASH_FRAMES) / timing::WORD_MORPH_CLOSE_FRAMES);
    (dropped_scale, slash_opacity, close_p)
}

/// Staggered 28-frame horizontal acronym expansion progress (`UAE -> United Arab Emirates`):
/// returns `(left_expand_p, right_expand_p, completion_alpha)`.
pub fn eval_acronym_expansion(frame_1idx: f64, start_f: f64) -> (f64, f64, f64) {
    let local = frame_1idx - start_f;
    if local <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let half = timing::ACRONYM_EXPAND_FRAMES * 0.5;
    let left_p = ease_out_cubic(local / half);
    let right_p = ease_out_cubic((local - half * 0.75) / (timing::ACRONYM_EXPAND_FRAMES * 0.625));
    let completion_alpha = clamp01((local - 3.0) / 8.0);
    (left_p, right_p, completion_alpha)
}

/// Anticipatory scale-collapse exit factor (`1.0 -> 0.0` over 5 frames) for clearing icons,
/// metrics, and props cleanly before the next visual beat.
pub fn eval_scale_collapse_exit(frame_1idx: f64, exit_start_f: f64) -> f64 {
    if frame_1idx < exit_start_f {
        return 1.0;
    }
    let p = ease_in_expo((frame_1idx - exit_start_f) / timing::SCALE_COLLAPSE_EXIT_FRAMES);
    clamp01(1.0 - p)
}

/// Render a vintage `PT Serif` historical era chapter title or year stamp (`19TH CENTURY EUROPE`, `1809`)
/// in warm parchment cream (`#f0e2c2`) strictly inside historical atlas cutaways.
pub fn render_historical_serif_stamp(
    text: &str,
    cx: f64,
    cy: f64,
    font_size: usize,
    letter_spacing: f64,
    opacity: f64,
) -> Svgr<'_> {
    if opacity <= 0.01 {
        return Svgr::empty();
    }
    svgr!(
        <g opacity={opacity}>
            <text
                x={cx + 2.0}
                y={cy + 3.0}
                font-family={fonts::HISTORICAL_SERIF}
                font-size={font_size}
                font-weight={fonts::HISTORICAL_SERIF_WEIGHT}
                letter-spacing={letter_spacing}
                fill="#000000"
                opacity="0.45"
                text-anchor="middle"
                filter="url(#geo-text-shadow)"
            >
                {text}
            </text>
            <text
                x={cx}
                y={cy}
                font-family={fonts::HISTORICAL_SERIF}
                font-size={font_size}
                font-weight={fonts::HISTORICAL_SERIF_WEIGHT}
                letter-spacing={letter_spacing}
                fill={colors::SERIF_CREAM_INK}
                text-anchor="middle"
            >
                {text}
            </text>
        </g>
    )
}

/// Crisp naked editorial typography with calibrated double soft drop shadow (zero cartoon outline).
#[allow(clippy::too_many_arguments)]
pub fn render_crisp_text<'a>(
    text: &'a str,
    x: f64,
    y: f64,
    family: &'a str,
    size: usize,
    weight: u16,
    fill: &'a str,
    opacity: f64,
) -> Svgr<'a> {
    if opacity <= 0.01 {
        return Svgr::empty();
    }
    svgr!(
        <g opacity={format!("{opacity:.4}")}>
            <text
                x={format!("{:.2}", x + 2.5)}
                y={format!("{:.2}", y + 4.0)}
                font-family={family}
                font-size={size}
                font-weight={weight}
                fill="#040c14"
                opacity="0.72"
                text-anchor="middle"
                filter="url(#geo-extrude-shadow)"
            >
                {text}
            </text>
            <text
                x={format!("{:.2}", x + 1.2)}
                y={format!("{:.2}", y + 2.0)}
                font-family={family}
                font-size={size}
                font-weight={weight}
                fill="#06121c"
                opacity="0.88"
                text-anchor="middle"
                filter="url(#geo-text-shadow)"
            >
                {text}
            </text>
            <text
                x={format!("{x:.2}")}
                y={format!("{y:.2}")}
                font-family={family}
                font-size={size}
                font-weight={weight}
                fill={fill}
                text-anchor="middle"
            >
                {text}
            </text>
        </g>
    )
}
