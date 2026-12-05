//! Extended Geoverum visual mechanics, transitions, and world-grading SVG primitives.
//!
//! All functions are pure, deterministic, panic-free, and free of runtime I/O.

use crate::{
    camera::{clamp01, ease_in_expo, ease_in_out_cubic, ease_out_cubic},
    craft::estimate_display_text_width,
    glow::GlowPreset,
    map_layers::WipeDirection,
    tokens::{HEIGHT, WIDTH, colors, fonts, timing},
};
use fframes::{Svgr, svgr};

/// Distressed crimson or custom rubber-stamp Z-slam (`2.6x -> 1.0x` over 7 frames)
/// with optional 4-frame damped impact jitter.
#[allow(clippy::too_many_arguments)]
pub fn render_rubber_stamp_slam<'a>(
    f: f64,
    start_f: f64,
    text: &'a str,
    cx: f64,
    cy: f64,
    rot_deg: f64,
    font_size: usize,
    ink_color: &'a str,
) -> Svgr<'a> {
    if f < start_f || text.is_empty() {
        return Svgr::empty();
    }
    let dt = f - start_f;
    let p = ease_out_cubic(clamp01(dt / timing::RUBBER_STAMP_SLAM_FRAMES));
    let scale = 2.6 - 1.6 * p;
    let opacity = clamp01(dt / 2.5) * 0.94;

    // 4-frame damped micro-jitter right after contact frame
    let impact_dt = dt - timing::RUBBER_STAMP_SLAM_FRAMES;
    let (jx, jy) = if (0.0..4.0).contains(&impact_dt) {
        let decay = 1.0 - impact_dt / 4.0;
        let sign = if (impact_dt as i32) % 2 == 0 { 1.0 } else { -1.0 };
        (sign * 7.5 * decay, -sign * 4.0 * decay)
    } else {
        (0.0, 0.0)
    };

    let text_w = estimate_display_text_width(text, font_size as f64);
    let pad_x = (font_size as f64 * 0.42).max(28.0);
    let pad_y = (font_size as f64 * 0.24).max(16.0);
    let bw = text_w + pad_x * 2.0;
    let bh = font_size as f64 * 1.16 + pad_y * 2.0;
    let bx = -bw * 0.5;
    let by = -bh * 0.5;
    let baseline_y = font_size as f64 * 0.35;

    svgr!(
        <g
            opacity={format!("{opacity:.4}")}
            transform={format!(
                "translate({:.2}, {:.2}) rotate({rot_deg:.2}) scale({scale:.4})",
                cx + jx,
                cy + jy
            )}
        >
            <rect
                x={format!("{bx:.2}")}
                y={format!("{by:.2}")}
                width={format!("{bw:.2}")}
                height={format!("{bh:.2}")}
                rx="10"
                fill="none"
                stroke="#000000"
                stroke-width="11"
                opacity="0.34"
                filter="url(#geo-text-shadow)"
            />
            <rect
                x={format!("{bx:.2}")}
                y={format!("{by:.2}")}
                width={format!("{bw:.2}")}
                height={format!("{bh:.2}")}
                rx="10"
                fill="none"
                stroke={ink_color}
                stroke-width="10"
                stroke-dasharray="42 4 18 3 66 5"
            />
            <rect
                x={format!("{:.2}", bx + 11.0)}
                y={format!("{:.2}", by + 11.0)}
                width={format!("{:.2}", (bw - 22.0).max(4.0))}
                height={format!("{:.2}", (bh - 22.0).max(4.0))}
                rx="5"
                fill="none"
                stroke={ink_color}
                stroke-width="3.2"
                opacity="0.82"
            />
            <text
                x="0"
                y={format!("{:.2}", baseline_y + 3.0)}
                font-family={fonts::STAT_IMPACT}
                font-size={font_size}
                font-weight={fonts::STAT_IMPACT_WEIGHT}
                letter-spacing="4"
                fill="#000000"
                opacity="0.45"
                text-anchor="middle"
                filter="url(#geo-text-shadow)"
            >{text}</text>
            <text
                x="0"
                y={format!("{baseline_y:.2}")}
                font-family={fonts::STAT_IMPACT}
                font-size={font_size}
                font-weight={fonts::STAT_IMPACT_WEIGHT}
                letter-spacing="4"
                fill={ink_color}
                text-anchor="middle"
            >{text}</text>
        </g>
    )
}

/// Vertical 35mm celluloid film-strip roll (`24f`) and gate zoom-through (`14f`) with
/// sprocket perforations, indigo/magenta optical halation, edge codes, and era year stamp.
pub fn render_35mm_film_strip_transition<'a>(
    f: f64,
    start_f: f64,
    era_label: &'a str,
    keep_hairline_scratch: bool,
) -> Svgr<'a> {
    let dt = f - start_f;
    let roll_f = timing::FILM_STRIP_35MM_ROLL_FRAMES;
    let dive_f = timing::FILM_STRIP_35MM_GATE_DIVE_FRAMES;
    if dt < 0.0 {
        return Svgr::empty();
    }

    if dt >= roll_f + dive_f {
        if !keep_hairline_scratch {
            return Svgr::empty();
        }
        let drift_x = 342.0 + ((f * 1.7).sin() * 14.0);
        return svgr!(
            <g opacity="0.24">
                <line
                    x1={format!("{drift_x:.2}")}
                    y1="0"
                    x2={format!("{:.2}", drift_x + 3.0)}
                    y2={HEIGHT}
                    stroke="#0d0e10"
                    stroke-width="1.8"
                />
            </g>
        );
    }

    let roll_p = clamp01(dt / roll_f);
    let dive_p = clamp01((dt - roll_f) / dive_f);
    let gate_scale = 1.0 + ease_in_expo(dive_p) * 0.42;
    let frame_alpha = 1.0 - ease_in_expo(dive_p);
    let scroll_y = (1.0 - ease_out_cubic(roll_p)) * 1120.0;
    let halation_alpha = (1.0 - (roll_p - 0.45).abs() * 2.0).clamp(0.0, 1.0) * 0.42 * frame_alpha;

    let rail_w = 114.0;
    let right_rail_x = WIDTH as f64 - rail_w;
    let mut sprockets = Vec::with_capacity(28);
    let pitch = 148.0;
    let offset = scroll_y.rem_euclid(pitch);
    for i in -1..15 {
        let y = i as f64 * pitch + offset;
        if y > -60.0 && y < HEIGHT as f64 + 60.0 {
            sprockets.push(svgr!(
                <g>
                    <rect x="28" y={format!("{y:.2}")} width="58" height="74" rx="10" fill="#e8e4dc" opacity="0.88" />
                    <rect x={format!("{:.2}", right_rail_x + 28.0)} y={format!("{y:.2}")} width="58" height="74" rx="10" fill="#e8e4dc" opacity="0.88" />
                </g>
            ));
        }
    }

    let divider_y_top = (360.0 + scroll_y).rem_euclid(HEIGHT as f64);
    let label_alpha = clamp01((roll_p - 0.25) / 0.30) * frame_alpha;

    svgr!(
        <g
            opacity={format!("{frame_alpha:.4}")}
            transform={format!(
                "translate(540, 960) scale({gate_scale:.4}) translate(-540, -960)"
            )}
        >
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::FILM_PROJECTOR_INDIGO} opacity="0.58" />
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-film-halation)" opacity={format!("{halation_alpha:.4}")} />
            <rect x="0" y="0" width={format!("{rail_w:.1}")} height={HEIGHT} fill={colors::FILM_SPROCKET_BLACK} />
            <rect x={format!("{right_rail_x:.1}")} y="0" width={format!("{rail_w:.1}")} height={HEIGHT} fill={colors::FILM_SPROCKET_BLACK} />
            <rect x={format!("{rail_w:.1}")} y={format!("{divider_y_top:.2}")} width={format!("{:.1}", WIDTH as f64 - rail_w * 2.0)} height="36" fill={colors::FILM_SPROCKET_BLACK} opacity="0.86" />
            {sprockets}
            <text
                x="56"
                y="420"
                font-family={fonts::DISPLAY_NEOGROTESK}
                font-size="22"
                font-weight="700"
                fill={colors::FILM_EDGE_CODE_AMBER}
                opacity="0.72"
                transform="rotate(-90 56 420)"
            >{"50MM · X II 100"}</text>
            <g opacity={format!("{label_alpha:.4}")}>
                <text
                    x="540"
                    y="984"
                    font-family={fonts::HISTORICAL_SERIF}
                    font-size="116"
                    font-weight={fonts::HISTORICAL_SERIF_BOLD_WEIGHT}
                    fill="#000000"
                    opacity="0.58"
                    text-anchor="middle"
                    filter="url(#geo-text-shadow)"
                >{era_label}</text>
                <text
                    x="540"
                    y="980"
                    font-family={fonts::HISTORICAL_SERIF}
                    font-size="116"
                    font-weight={fonts::HISTORICAL_SERIF_BOLD_WEIGHT}
                    fill={colors::TEXT_HERO}
                    text-anchor="middle"
                >{era_label}</text>
            </g>
        </g>
    )
}

/// 4-octave additive incandescent molten-fire border or frontline seam
/// (`white core -> molten gold -> hot orange -> crimson outer bloom`) with `stroke-dashoffset` draw.
#[allow(clippy::too_many_arguments)]
pub fn render_molten_frontline_seam<'a>(
    f: f64,
    start_f: f64,
    dur_f: f64,
    path_d: &'a str,
    path_len: f64,
    base_width: f64,
    opacity: f64,
) -> Svgr<'a> {
    if f < start_f || opacity <= 0.01 || path_len <= 1.0 || path_d.is_empty() {
        return Svgr::empty();
    }
    let p = ease_out_cubic(clamp01((f - start_f) / dur_f.max(1.0)));
    let dash_offset = path_len * (1.0 - p);
    let flicker = 0.92 + 0.08 * (f * 0.85).sin();
    let op = (opacity * flicker).clamp(0.0, 1.0);
    let dash_array = format!("{path_len:.2}");
    let dash_off = format!("{dash_offset:.2}");

    svgr!(
        <g opacity={format!("{op:.4}")} stroke-linecap="round" stroke-linejoin="round" fill="none">
            <path
                d={path_d}
                stroke={colors::MOLTEN_SEAM_OUTER}
                stroke-width={format!("{:.2}", base_width * 4.4)}
                stroke-dasharray={dash_array.clone()}
                stroke-dashoffset={dash_off.clone()}
                opacity="0.62"
                filter="url(#geo-border-glow-wide)"
            />
            <path
                d={path_d}
                stroke={colors::MOLTEN_SEAM_MID}
                stroke-width={format!("{:.2}", base_width * 2.4)}
                stroke-dasharray={dash_array.clone()}
                stroke-dashoffset={dash_off.clone()}
                opacity="0.86"
                filter="url(#geo-border-glow-mid)"
            />
            <path
                d={path_d}
                stroke={colors::MOLTEN_SEAM_INNER}
                stroke-width={format!("{:.2}", base_width * 1.35)}
                stroke-dasharray={dash_array.clone()}
                stroke-dashoffset={dash_off.clone()}
                opacity="0.96"
                filter="url(#geo-border-glow-tight)"
            />
            <path
                d={path_d}
                stroke={colors::MOLTEN_SEAM_CORE}
                stroke-width={format!("{:.2}", (base_width * 0.58).max(2.0))}
                stroke-dasharray={dash_array}
                stroke-dashoffset={dash_off}
            />
        </g>
    )
}

/// 360-degree clockwise sweeping radius arm painting a 45-degree hatched comparison disc
/// with a glowing cyan center beacon and crisp outer ring.
#[allow(clippy::too_many_arguments)]
pub fn render_radar_radius_sweep<'a>(
    f: f64,
    start_f: f64,
    cx: f64,
    cy: f64,
    radius: f64,
    start_angle_deg: f64,
    distance_label: Option<&'a str>,
    opacity: f64,
) -> Svgr<'a> {
    if f < start_f || opacity <= 0.01 || radius <= 2.0 {
        return Svgr::empty();
    }
    let p = ease_in_out_cubic(clamp01((f - start_f) / timing::RADAR_RADIUS_360_SWEEP_FRAMES));
    let sweep_deg = 360.0 * p;
    let a0 = start_angle_deg.to_radians();
    let a1 = (start_angle_deg + sweep_deg).to_radians();
    let x0 = cx + radius * a0.cos();
    let y0 = cy + radius * a0.sin();
    let x1 = cx + radius * a1.cos();
    let y1 = cy + radius * a1.sin();

    let disc = if sweep_deg >= 359.5 {
        svgr!(
            <g>
                <circle cx={format!("{cx:.2}")} cy={format!("{cy:.2}")} r={format!("{radius:.2}")} fill="url(#geo-radar-hatch)" />
                <circle cx={format!("{cx:.2}")} cy={format!("{cy:.2}")} r={format!("{radius:.2}")} fill="#ffffff" opacity="0.06" />
                <circle cx={format!("{cx:.2}")} cy={format!("{cy:.2}")} r={format!("{radius:.2}")} fill="none" stroke="#ffffff" stroke-width="2.4" opacity="0.88" />
            </g>
        )
    } else if sweep_deg > 0.5 {
        let large_arc = if sweep_deg > 180.0 { 1 } else { 0 };
        let wedge_d = format!(
            "M {cx:.2} {cy:.2} L {x0:.2} {y0:.2} A {radius:.2} {radius:.2} 0 {large_arc} 1 {x1:.2} {y1:.2} Z"
        );
        let arc_d = format!(
            "M {x0:.2} {y0:.2} A {radius:.2} {radius:.2} 0 {large_arc} 1 {x1:.2} {y1:.2}"
        );
        svgr!(
            <g>
                <path d={wedge_d.clone()} fill="url(#geo-radar-hatch)" />
                <path d={wedge_d} fill="#ffffff" opacity="0.06" />
                <path d={arc_d} fill="none" stroke="#ffffff" stroke-width="2.4" opacity="0.88" />
            </g>
        )
    } else {
        Svgr::empty()
    };

    let lbl = if let Some(text) = distance_label {
        let mx = cx + radius * 0.54 * a0.cos();
        let my = cy + radius * 0.54 * a0.sin() - 14.0;
        svgr!(
            <g>
                <text x={format!("{mx:.2}")} y={format!("{:.2}", my + 2.0)} font-family={fonts::DISPLAY_HEAVY} font-size="34" font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill="#041520" opacity="0.72" text-anchor="middle" filter="url(#geo-text-shadow)">{text}</text>
                <text x={format!("{mx:.2}")} y={format!("{my:.2}")} font-family={fonts::DISPLAY_HEAVY} font-size="34" font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={colors::TEXT_HERO} text-anchor="middle">{text}</text>
            </g>
        )
    } else {
        Svgr::empty()
    };

    svgr!(
        <g opacity={format!("{opacity:.4}")}>
            {disc}
            <line
                x1={format!("{cx:.2}")}
                y1={format!("{cy:.2}")}
                x2={format!("{x1:.2}")}
                y2={format!("{y1:.2}")}
                stroke={colors::BEACON_CYAN}
                stroke-width="3.2"
                opacity="0.92"
            />
            <circle cx={format!("{cx:.2}")} cy={format!("{cy:.2}")} r="14" fill={colors::BEACON_CYAN} opacity="0.34" filter="url(#geo-glow-tight)" />
            <circle cx={format!("{cx:.2}")} cy={format!("{cy:.2}")} r="6.5" fill={colors::TEXT_HERO} />
            {lbl}
        </g>
    )
}

/// Volumetric dark-slate Fog-of-War cloud canopy over historical parchment maps with
/// soft-feathered circular reveal openings (e.g. along an explorer vessel path or continent unveil).
pub fn render_fog_of_war_mask<'a>(
    mask_id: &str,
    reveal_circles: &[(f64, f64, f64)],
    opacity: f64,
) -> Svgr<'a> {
    if opacity <= 0.01 {
        return Svgr::empty();
    }
    let holes: Vec<Svgr<'a>> = reveal_circles
        .iter()
        .filter(|(_, _, r)| *r > 1.0)
        .map(|(x, y, r)| {
            svgr!(
                <circle
                    cx={format!("{x:.2}")}
                    cy={format!("{y:.2}")}
                    r={format!("{r:.2}")}
                    fill="#000000"
                    filter="url(#geo-fog-feather)"
                />
            )
        })
        .collect();

    svgr!(
        <g opacity={format!("{opacity:.4}")}>
            <defs>
                <mask id={mask_id.to_string()}>
                    <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="#ffffff" />
                    {holes}
                </mask>
            </defs>
            <g mask={format!("url(#{mask_id})")}>
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::FOG_OF_WAR_DARK} opacity="0.92" />
                <ellipse cx="260" cy="420" rx="460" ry="320" fill={colors::FOG_OF_WAR_MID} opacity="0.48" filter="url(#geo-glow-wide-fast)" />
                <ellipse cx="860" cy="960" rx="480" ry="360" fill={colors::FOG_OF_WAR_MID} opacity="0.44" filter="url(#geo-glow-wide-fast)" />
                <ellipse cx="380" cy="1520" rx="520" ry="340" fill={colors::FOG_OF_WAR_MID} opacity="0.46" filter="url(#geo-glow-wide-fast)" />
            </g>
        </g>
    )
}

/// Radial constellation of underlined labels arranged around a focal hub with staggered
/// glowing additive starlight chords linking every node pair.
#[allow(clippy::too_many_arguments)]
pub fn render_radial_chord_network<'a>(
    f: f64,
    nodes_start_f: f64,
    chords_start_f: f64,
    cx: f64,
    cy: f64,
    radius: f64,
    labels: &[&'a str],
    center_stat: Option<&'a str>,
    opacity: f64,
) -> Svgr<'a> {
    if f < nodes_start_f || opacity <= 0.01 || labels.is_empty() {
        return Svgr::empty();
    }
    let n = labels.len();
    let mut coords = Vec::with_capacity(n);
    for i in 0..n {
        let angle = -std::f64::consts::FRAC_PI_2 + (i as f64 / n as f64) * std::f64::consts::TAU;
        coords.push((cx + radius * angle.cos(), cy + radius * angle.sin()));
    }

    let mut chord_nodes = Vec::new();
    let mut chord_idx = 0usize;
    for i in 0..n {
        for j in (i + 1)..n {
            let cs = chords_start_f + chord_idx as f64 * 1.8;
            chord_idx += 1;
            if f < cs {
                continue;
            }
            let p = ease_out_cubic(clamp01((f - cs) / 10.0));
            let (x0, y0) = coords[i];
            let (x1, y1) = coords[j];
            let xe = x0 + (x1 - x0) * p;
            let ye = y0 + (y1 - y0) * p;
            chord_nodes.push(svgr!(
                <g opacity={format!("{:.4}", 0.72 * p)}>
                    <line x1={format!("{x0:.2}")} y1={format!("{y0:.2}")} x2={format!("{xe:.2}")} y2={format!("{ye:.2}")} stroke="#ffffff" stroke-width="5.0" opacity="0.24" filter="url(#geo-line-glow-mid)" />
                    <line x1={format!("{x0:.2}")} y1={format!("{y0:.2}")} x2={format!("{xe:.2}")} y2={format!("{ye:.2}")} stroke="#ffffff" stroke-width="1.8" opacity="0.92" />
                </g>
            ));
        }
    }

    let mut label_nodes = Vec::with_capacity(n);
    for (i, &lbl) in labels.iter().enumerate() {
        let ns = nodes_start_f + i as f64 * 4.5;
        if f < ns {
            continue;
        }
        let p = ease_out_cubic(clamp01((f - ns) / 8.0));
        let (x, y) = coords[i];
        let half_w = (lbl.chars().count() as f64 * 11.5).max(34.0);
        label_nodes.push(svgr!(
            <g opacity={format!("{p:.4}")} transform={format!("translate({x:.2}, {y:.2}) scale({:.4})", 0.72 + 0.28 * p)}>
                <text x="0" y="0" font-family={fonts::ANNOTATION_HANDWRITTEN} font-size="44" font-style="italic" font-weight={fonts::ANNOTATION_HANDWRITTEN_WEIGHT} fill="#000000" opacity="0.65" text-anchor="middle" filter="url(#geo-text-shadow)">{lbl}</text>
                <text x="0" y="-2" font-family={fonts::ANNOTATION_HANDWRITTEN} font-size="44" font-style="italic" font-weight={fonts::ANNOTATION_HANDWRITTEN_WEIGHT} fill={colors::TEXT_HERO} text-anchor="middle">{lbl}</text>
                <line x1={format!("{:.2}", -half_w)} y1="10" x2={format!("{half_w:.2}")} y2="10" stroke="#ffffff" stroke-width="2.0" opacity="0.82" />
            </g>
        ));
    }

    let hub = if let Some(stat) = center_stat {
        svgr!(
            <g>
                <text x={format!("{cx:.2}")} y={format!("{:.2}", cy + 20.0)} font-family={fonts::STAT_IMPACT} font-size="68" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#000000" opacity="0.72" text-anchor="middle" filter="url(#geo-text-shadow)">{stat}</text>
                <text x={format!("{cx:.2}")} y={format!("{:.2}", cy + 18.0)} font-family={fonts::STAT_IMPACT} font-size="68" font-weight={fonts::STAT_IMPACT_WEIGHT} fill={colors::EMPHASIS_YELLOW} text-anchor="middle">{stat}</text>
            </g>
        )
    } else {
        Svgr::empty()
    };

    svgr!(
        <g opacity={format!("{opacity:.4}")}>
            {chord_nodes}
            {hub}
            {label_nodes}
        </g>
    )
}

/// Dual-color single-line hero title where prefix and suffix carry independent 3-octave
/// Deep Glow hues and smoothly re-center when the prefix enters (e.g. `El Niño` -> `Super El Niño`).
#[allow(clippy::too_many_arguments)]
pub fn render_dual_glow_hero_title<'a>(
    f: f64,
    base_start_f: f64,
    prefix_start_f: f64,
    prefix: &'a str,
    base: &'a str,
    cx: f64,
    cy: f64,
    font_size: usize,
    prefix_glow: GlowPreset,
    base_glow: GlowPreset,
) -> Svgr<'a> {
    if f < base_start_f {
        return Svgr::empty();
    }
    let base_p = ease_out_cubic(clamp01((f - base_start_f) / 10.0));
    let pref_p = ease_out_cubic(clamp01((f - prefix_start_f) / 11.0));

    let fs = font_size as f64;
    let pref_w = estimate_display_text_width(prefix, fs);
    let base_w = estimate_display_text_width(base, fs);
    let gap = fs * 0.48;
    let total_w = pref_w + gap + base_w;

    // Smoothly shift `base` rightward as `prefix` slides in so the pair stays centered on `cx`
    let base_center_solo = cx;
    let base_center_pair = cx - total_w * 0.5 + pref_w + gap + base_w * 0.5;
    let base_x = base_center_solo + (base_center_pair - base_center_solo) * pref_p;
    let pref_x = cx - total_w * 0.5 + pref_w * 0.5;

    let base_scale = 1.8 - 0.8 * base_p;
    let pref_scale = 2.2 - 1.2 * pref_p;

    let (bw, bm, bt) = base_glow.colors();
    let (pw, pm, pt) = prefix_glow.colors();

    let prefix_node = if f >= prefix_start_f && !prefix.is_empty() {
        svgr!(
            <g opacity={format!("{pref_p:.4}")} transform={format!("translate({pref_x:.2}, {cy:.2}) scale({pref_scale:.4})")}>
                <text x="0" y="0" font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={pw} opacity="0.64" text-anchor="middle" filter="url(#geo-glow-wide)">{prefix}</text>
                <text x="0" y="0" font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={pm} opacity="0.88" text-anchor="middle" filter="url(#geo-glow-mid)">{prefix}</text>
                <text x="0" y="0" font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={pt} opacity="0.96" text-anchor="middle" filter="url(#geo-glow-tight)">{prefix}</text>
                <text x="0" y="0" font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={colors::TEXT_HERO} text-anchor="middle">{prefix}</text>
            </g>
        )
    } else {
        Svgr::empty()
    };

    svgr!(
        <g>
            {prefix_node}
            <g opacity={format!("{base_p:.4}")} transform={format!("translate({base_x:.2}, {cy:.2}) scale({base_scale:.4})")}>
                <text x="0" y="0" font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={bw} opacity="0.64" text-anchor="middle" filter="url(#geo-glow-wide)">{base}</text>
                <text x="0" y="0" font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={bm} opacity="0.88" text-anchor="middle" filter="url(#geo-glow-mid)">{base}</text>
                <text x="0" y="0" font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={bt} opacity="0.96" text-anchor="middle" filter="url(#geo-glow-tight)">{base}</text>
                <text x="0" y="0" font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={colors::TEXT_HERO} text-anchor="middle">{base}</text>
            </g>
        </g>
    )
}

/// Strikethrough word-swap hook title: `6f` crimson diagonal brush slash across `old_word`,
/// `21f` tension hold, `7f` collapse of `old_word`, and `7f` golden replacement pop (`new_word`).
#[allow(clippy::too_many_arguments)]
pub fn render_strikethrough_swap_title<'a>(
    f: f64,
    slash_start_f: f64,
    prefix: &'a str,
    old_word: &'a str,
    new_word: &'a str,
    cx: f64,
    cy: f64,
    font_size: usize,
) -> Svgr<'a> {
    let fs = font_size as f64;
    let pref_w = estimate_display_text_width(prefix, fs);
    let old_w = estimate_display_text_width(old_word, fs);
    let gap = fs * 0.28;
    let seam_x = cx + (pref_w - old_w) * 0.5;

    let dt = f - slash_start_f;
    let slash_p = ease_out_cubic(clamp01(dt / 6.0));
    let collapse_p = ease_in_expo(clamp01((dt - 27.0) / 7.0));
    let new_p = ease_out_cubic(clamp01((dt - 34.0) / 7.0));

    let word_x = seam_x + gap;
    let old_node = if collapse_p < 0.99 {
        let old_sc = (1.0 - collapse_p).max(0.01);
        let old_fill = if slash_p > 0.05 { "#ff8890" } else { colors::TEXT_HERO };
        let sx0 = word_x - 6.0;
        let sx1 = sx0 + (old_w + 12.0) * slash_p;
        let sy0 = cy - fs * 0.24;
        let sy1 = sy0 - fs * 0.14 * slash_p;
        let slash = if slash_p > 0.01 {
            svgr!(
                <line
                    x1={format!("{sx0:.2}")}
                    y1={format!("{sy0:.2}")}
                    x2={format!("{sx1:.2}")}
                    y2={format!("{sy1:.2}")}
                    stroke={colors::CRIMSON_GLOW}
                    stroke-width={format!("{:.2}", (fs * 0.13).max(6.0))}
                    stroke-linecap="round"
                />
            )
        } else {
            Svgr::empty()
        };
        svgr!(
            <g opacity={format!("{:.4}", 1.0 - collapse_p)} transform={format!("translate({word_x:.2}, {cy:.2}) scale({old_sc:.4}) translate({:.2}, {:.2})", -word_x, -cy)}>
                <text x={format!("{word_x:.2}")} y={format!("{:.2}", cy + 3.0)} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill="#000000" opacity="0.65" text-anchor="start" filter="url(#geo-text-shadow)">{old_word}</text>
                <text x={format!("{word_x:.2}")} y={format!("{cy:.2}")} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={old_fill} text-anchor="start">{old_word}</text>
                {slash}
            </g>
        )
    } else {
        Svgr::empty()
    };

    let new_node = if new_p > 0.01 {
        let sc = 0.2 + 0.8 * new_p + (1.0 - new_p) * new_p * 0.35;
        svgr!(
            <g opacity={format!("{new_p:.4}")} transform={format!("translate({word_x:.2}, {cy:.2}) scale({sc:.4}) translate({:.2}, {:.2})", -word_x, -cy)}>
                <text x={format!("{word_x:.2}")} y={format!("{:.2}", cy + 3.0)} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill="#000000" opacity="0.68" text-anchor="start" filter="url(#geo-text-shadow)">{new_word}</text>
                <text x={format!("{word_x:.2}")} y={format!("{cy:.2}")} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={colors::EDITORIAL_GOLD} text-anchor="start">{new_word}</text>
            </g>
        )
    } else {
        Svgr::empty()
    };

    svgr!(
        <g>
            <text x={format!("{seam_x:.2}")} y={format!("{:.2}", cy + 3.0)} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill="#000000" opacity="0.65" text-anchor="end" filter="url(#geo-text-shadow)">{prefix}</text>
            <text x={format!("{seam_x:.2}")} y={format!("{cy:.2}")} font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={colors::TEXT_HERO} text-anchor="end">{prefix}</text>
            {old_node}
            {new_node}
        </g>
    )
}

/// Cobalt technical blueprint grid backdrop (`#0858a8`, 108px major grid + subtle corner depth)
/// for species/object fact-sheets and ranked continental comparisons.
pub fn render_blueprint_fact_sheet_backdrop<'a>(opacity: f64) -> Svgr<'a> {
    if opacity <= 0.01 {
        return Svgr::empty();
    }
    svgr!(
        <g opacity={format!("{opacity:.4}")}>
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::BLUEPRINT_FACT_BG} />
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-blueprint-grid)" />
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette)" opacity="0.65" />
        </g>
    )
}

/// Sharp `rx=0` solid color-matched region or landform tape tag anchored via a thin hairline leader.
#[allow(clippy::too_many_arguments)]
pub fn render_color_matched_region_tag<'a>(
    f: f64,
    start_f: f64,
    anchor_x: f64,
    anchor_y: f64,
    tag_cx: f64,
    tag_cy: f64,
    label: &'a str,
    tag_fill: &'a str,
    ink_fill: &'a str,
    font_size: usize,
) -> Svgr<'a> {
    if f < start_f || label.is_empty() {
        return Svgr::empty();
    }
    let p = ease_out_cubic(clamp01((f - start_f) / 10.0));
    let w = estimate_display_text_width(label, font_size as f64) + 34.0;
    let h = font_size as f64 * 1.32 + 10.0;
    let x = tag_cx - w * 0.5;
    let y = tag_cy - h * 0.5;
    let lx = anchor_x + (tag_cx - anchor_x) * p;
    let ly = anchor_y + (tag_cy - anchor_y) * p;

    svgr!(
        <g opacity={format!("{p:.4}")}>
            <line
                x1={format!("{anchor_x:.2}")}
                y1={format!("{anchor_y:.2}")}
                x2={format!("{lx:.2}")}
                y2={format!("{ly:.2}")}
                stroke="#ffffff"
                stroke-width="1.8"
                opacity="0.86"
            />
            <circle cx={format!("{anchor_x:.2}")} cy={format!("{anchor_y:.2}")} r="4.0" fill="#ffffff" />
            <rect
                x={format!("{:.2}", x + 4.0)}
                y={format!("{:.2}", y + 6.0)}
                width={format!("{w:.2}")}
                height={format!("{h:.2}")}
                rx="0"
                fill="#000000"
                opacity="0.38"
                filter="url(#geo-text-shadow)"
            />
            <rect
                x={format!("{x:.2}")}
                y={format!("{y:.2}")}
                width={format!("{w:.2}")}
                height={format!("{h:.2}")}
                rx="0"
                fill={tag_fill}
            />
            <text
                x={format!("{tag_cx:.2}")}
                y={format!("{:.2}", tag_cy + font_size as f64 * 0.34)}
                font-family={fonts::DISPLAY_NEOGROTESK}
                font-size={font_size}
                font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT}
                fill={ink_fill}
                text-anchor="middle"
            >{label}</text>
        </g>
    )
}

/// Feathered daylight circular spotlight over `#040d14` abyssal ocean for micro-territories.
pub fn render_abyss_spotlight_mask<'a>(
    mask_id: &str,
    cx: f64,
    cy: f64,
    spotlight_radius: f64,
    opacity: f64,
) -> Svgr<'a> {
    if opacity <= 0.01 {
        return Svgr::empty();
    }
    svgr!(
        <g opacity={format!("{opacity:.4}")}>
            <defs>
                <mask id={mask_id.to_string()}>
                    <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="#ffffff" />
                    <circle
                        cx={format!("{cx:.2}")}
                        cy={format!("{cy:.2}")}
                        r={format!("{spotlight_radius:.2}")}
                        fill="#000000"
                        filter="url(#geo-fog-feather)"
                    />
                </mask>
            </defs>
            <rect
                x="0"
                y="0"
                width={WIDTH}
                height={HEIGHT}
                fill={colors::ABYSS_OCEAN_VOID}
                mask={format!("url(#{mask_id})")}
            />
        </g>
    )
}

/// 12-frame soft feathered dark shadow-curtain sweep bridging major historical eras.
pub fn render_shadow_curtain_wipe<'a>(
    f: f64,
    start_f: f64,
    dir: WipeDirection,
) -> Svgr<'a> {
    let dur = timing::SHADOW_CURTAIN_WIPE_FRAMES;
    if f < start_f || f > start_f + dur {
        return Svgr::empty();
    }
    let p = ease_in_out_cubic(clamp01((f - start_f) / dur));
    let band_w = 1360.0;
    let x = match dir {
        WipeDirection::RightToLeft => (WIDTH as f64 + 120.0) - (WIDTH as f64 + band_w + 240.0) * p,
        WipeDirection::LeftToRight => -(band_w + 120.0) + (WIDTH as f64 + band_w + 240.0) * p,
    };
    svgr!(
        <rect
            x={format!("{x:.2}")}
            y="0"
            width={format!("{band_w:.1}")}
            height={HEIGHT}
            fill="url(#geo-shadow-wipe-grad)"
        />
    )
}

/// Single row specification for `render_animated_leaderboard`.
#[derive(Debug, Clone, Copy)]
pub struct LeaderboardRow<'a> {
    pub label: &'a str,
    pub value_label: &'a str,
    pub start_rank: usize,
    pub end_rank: usize,
    pub start_bar_frac: f64,
    pub end_bar_frac: f64,
    pub highlighted: bool,
}

/// Translucent navy-grid horizontal bar ranking panel with animated 18-frame rank overtake
/// and glowing `#f2ee22` highlight row.
#[allow(clippy::too_many_arguments)]
pub fn render_animated_leaderboard<'a>(
    f: f64,
    panel_in_f: f64,
    climb_start_f: f64,
    title: &'a str,
    top_y: f64,
    rows: &[LeaderboardRow<'a>],
) -> Svgr<'a> {
    if f < panel_in_f || rows.is_empty() {
        return Svgr::empty();
    }
    let panel_p = ease_out_cubic(clamp01((f - panel_in_f) / 12.0));
    let climb_p = ease_in_out_cubic(clamp01((f - climb_start_f) / timing::LEADERBOARD_OVERTAKE_FRAMES));
    let slide_y = (1.0 - panel_p) * 260.0;
    let panel_x = 92.0;
    let panel_w = WIDTH as f64 - panel_x * 2.0;
    let row_h = 62.0;
    let header_h = 74.0;
    let panel_h = header_h + rows.len() as f64 * row_h + 26.0;
    let bar_max_w = panel_w - 310.0;

    let mut base_rows = Vec::with_capacity(rows.len());
    let mut hi_rows = Vec::with_capacity(2);
    for row in rows {
        let cur_rank = row.start_rank as f64 + (row.end_rank as f64 - row.start_rank as f64) * climb_p;
        let ry = top_y + header_h + cur_rank * row_h;
        let bar_frac = (row.start_bar_frac + (row.end_bar_frac - row.start_bar_frac) * climb_p).clamp(0.02, 1.0);
        let bw = bar_max_w * bar_frac;
        let bar_fill = if row.highlighted {
            colors::LEADERBOARD_HIGHLIGHT_YELLOW
        } else {
            "#d4e6f5"
        };
        let text_fill = if row.highlighted {
            colors::LEADERBOARD_HIGHLIGHT_YELLOW
        } else {
            colors::TEXT_HERO
        };
        let bar_op = if row.highlighted { "0.96" } else { "0.52" };
        let row_bg = if row.highlighted {
            svgr!(
                <rect
                    x={format!("{:.2}", panel_x + 12.0)}
                    y={format!("{:.2}", ry + 4.0)}
                    width={format!("{:.2}", panel_w - 24.0)}
                    height={format!("{:.2}", row_h - 8.0)}
                    rx="0"
                    fill="#0d3a62"
                    opacity="0.95"
                />
            )
        } else {
            Svgr::empty()
        };

        let node = svgr!(
            <g>
                {row_bg}
                <text
                    x={format!("{:.2}", panel_x + 26.0)}
                    y={format!("{:.2}", ry + 38.0)}
                    font-family={fonts::DISPLAY_NEOGROTESK}
                    font-size="28"
                    font-weight="800"
                    fill={text_fill}
                >{row.label}</text>
                <rect
                    x={format!("{:.2}", panel_x + 230.0)}
                    y={format!("{:.2}", ry + 16.0)}
                    width={format!("{bw:.2}")}
                    height="26"
                    rx="0"
                    fill={bar_fill}
                    opacity={bar_op}
                />
                <text
                    x={format!("{:.2}", panel_x + panel_w - 24.0)}
                    y={format!("{:.2}", ry + 38.0)}
                    font-family={fonts::DISPLAY_NEOGROTESK}
                    font-size="26"
                    font-weight="800"
                    fill={text_fill}
                    text-anchor="end"
                >{row.value_label}</text>
            </g>
        );
        if row.highlighted {
            hi_rows.push(node);
        } else {
            base_rows.push(node);
        }
    }

    svgr!(
        <g opacity={format!("{panel_p:.4}")} transform={format!("translate(0, {slide_y:.2})")}>
            <rect
                x={format!("{panel_x:.2}")}
                y={format!("{top_y:.2}")}
                width={format!("{panel_w:.2}")}
                height={format!("{panel_h:.2}")}
                rx="0"
                fill={colors::LEADERBOARD_BG_NAVY}
                opacity="0.90"
            />
            <text
                x={format!("{:.2}", panel_x + 26.0)}
                y={format!("{:.2}", top_y + 48.0)}
                font-family={fonts::DISPLAY_HEAVY}
                font-size="30"
                font-weight={fonts::DISPLAY_HEAVY_WEIGHT}
                letter-spacing="1.5"
                fill="#c8e2f8"
            >{title}</text>
            <line
                x1={format!("{:.2}", panel_x + 24.0)}
                y1={format!("{:.2}", top_y + 62.0)}
                x2={format!("{:.2}", panel_x + panel_w - 24.0)}
                y2={format!("{:.2}", top_y + 62.0)}
                stroke="#ffffff"
                stroke-width="1.2"
                opacity="0.22"
            />
            {base_rows}
            {hi_rows}
        </g>
    )
}
