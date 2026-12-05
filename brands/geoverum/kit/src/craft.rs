//! Typed Choreography DSL & Anti-Slop Craft Primitives for Geoverum (`fframes-geoverum-kit`).
//!
//! Encodes Geoverum's 30 FPS corpus craft directly in Rust's type system so episodes cannot fall
//! back to lazy opacity fades, clamped/skating map labels, or continuously floaty cameras:
//! - Three explicit text planes (`MapSurface3D`, `AnchoredCallout`, `ScreenHero`)
//! - Mandatory kinetic entrances & motivated exits (no `OpacityFadeOnly`)
//! - Mechanical clipped clock/stat drum-roll ticker
//! - Calibrated UAE-style `-7.5 deg` diagonal split-screen bars & Holland-style archival page-peel
//! - Deterministic per-frame `FrameTrace` telemetry for `verify_craft.py` (`MoVer` predicates)

use crate::{
    camera::{clamp01, ease_in_expo, ease_in_out_cubic, ease_out_cubic},
    drone3d::{Drone3dRig, Drone3dWaypoint, PacingUrgency},
    glow::GlowPreset,
    tokens::{HEIGHT, WIDTH, colors, fonts, safe_zone, timing},
    typography::{eval_scale_collapse_exit, render_z_slam_title_with_exit},
};
use fframes::{Svgr, svgr};

/// Kinetic entrance curves permitted on Geoverum typography (excludes bare opacity fade).
#[derive(Debug, Clone, Copy)]
pub enum TextEntrance {
    /// Per-character 4-frame scale pop with staggered cadence (1.1f/char words, 3.0f/char acronyms).
    CharPop { start_f: f64, stagger_f: f64 },
    /// 13-frame left-to-right sharp `rx=0` highlighter tape wipe.
    HighlighterWipe13f { start_f: f64 },
    /// 5-frame bent 45-degree leader line draw-in + crisp pop.
    LeaderDraw5f { start_f: f64 },
    /// Camera-plane Z-Slam (`4.5x -> 1.0x`) over `dur_f` frames (`12f` fast hook, `23f` hero).
    ZSlam { start_f: f64, dur_f: f64 },
    /// Crisp masked slide-up over `dur_f` frames (`8..12f`).
    MaskedSlideUp { start_f: f64, dur_f: f64 },
}

/// Motivated exit patterns permitted on Geoverum typography.
#[derive(Debug, Clone, Copy)]
pub enum TextExit {
    /// 8-frame exponential Reverse Z-Slam (`1.0x -> 4.5x`) accelerating past the camera lens.
    ReverseZSlam8f { start_f: f64 },
    /// 5-frame Anticipatory Scale Collapse (`1.0x -> 0.0x`) around element center.
    ScaleCollapse5f { start_f: f64 },
    /// 6-frame reverse stroke retraction for leader lines / highlighters.
    StrokeRetract6f { start_f: f64 },
    /// World-locked map text that exits naturally across the viewport edge during camera flight.
    PanOff,
}

/// Visual anchor style for `AnchoredCallout` (physically ties a screen-upright callout to a 3D map dot).
#[derive(Debug, Clone, Copy)]
pub enum AnchoredCalloutStyle<'a> {
    /// Sharp-cornered (`rx=0`, zero border stroke) `#ebf832` editorial yellow highlighter ribbon.
    HighlighterTape {
        ribbon_fill: &'a str,
        ink_fill: &'a str,
        leader_dx: f64,
        leader_dy: f64,
    },
    /// Crisp 2.5px bent 45-degree glowing leader line from ground dot to horizontal underline.
    BentLeader45 {
        line_color: &'a str,
        dx: f64,
        dy: f64,
    },
}

/// Telemetry record emitted for one active label on a rendered frame (consumed by `verify_craft.py`).
#[derive(Debug, Clone)]
pub struct LabelTrace {
    pub id: String,
    pub plane: &'static str,
    pub anchor_x: f64,
    pub anchor_y: f64,
    pub label_x: f64,
    pub label_y: f64,
    pub bbox: [f64; 4], // [x_min, y_min, x_max, y_max]
    pub skating_px: f64,
    pub has_kinetic_motion: bool,
}

/// Telemetry record emitted per frame for `MoVer` spatio-temporal craft verification.
#[derive(Debug, Clone)]
pub struct FrameTrace {
    pub frame: usize,
    pub beat_id: String,
    pub camera_regime: &'static str, // "hold_micro_creep" | "whip_swoop" | "orbital"
    pub camera_vel_px: f64,
    pub mechanics: Vec<String>,
    pub labels: Vec<LabelTrace>,
}

impl FrameTrace {
    /// Serialize to compact single-line JSON (zero extra crate dependencies).
    pub fn to_json_line(&self) -> String {
        let mechs = self
            .mechanics
            .iter()
            .map(|m| format!("\"{}\"", m.replace('"', "\\\"")))
            .collect::<Vec<_>>()
            .join(",");
        let lbls = self
            .labels
            .iter()
            .map(|l| {
                format!(
                    "{{\"id\":\"{}\",\"plane\":\"{}\",\"anchor\":[{:.2},{:.2}],\"pos\":[{:.2},{:.2}],\"bbox\":[{:.1},{:.1},{:.1},{:.1}],\"skating_px\":{:.2},\"kinetic\":{}}}",
                    l.id.replace('"', "\\\""),
                    l.plane,
                    l.anchor_x,
                    l.anchor_y,
                    l.label_x,
                    l.label_y,
                    l.bbox[0],
                    l.bbox[1],
                    l.bbox[2],
                    l.bbox[3],
                    l.skating_px,
                    l.has_kinetic_motion
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"frame\":{},\"beat\":\"{}\",\"camera_regime\":\"{}\",\"camera_vel_px\":{:.2},\"mechanics\":[{}],\"labels\":[{}]}}",
            self.frame,
            self.beat_id.replace('"', "\\\""),
            self.camera_regime,
            self.camera_vel_px,
            mechs,
            lbls
        )
    }
}

/// Pure deterministic kinetic text entrance preserving native Skia/HarfBuzz kerning.
///
/// - Short codes (`<= 5` chars, e.g. `WIB`, `WITA`, `1988`): per-character 4f scale-pop stagger.
/// - Phrases (`> 5` chars): rendered as ONE intact `<text>` element (100% native font kerning,
///   zero manual monospace advance distortion) revealed via crisp masked wipe + subtle lift.
#[allow(clippy::too_many_arguments)]
fn render_char_pop_pure<'a>(
    f: f64,
    start_f: f64,
    stagger_f: f64,
    clip_key: &str,
    text: &'a str,
    cx: f64,
    cy: f64,
    font_family: &'a str,
    font_size: usize,
    fill: &'a str,
    glow: Option<GlowPreset>,
) -> Svgr<'a> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() || f < start_f {
        return Svgr::empty();
    }

    let font_weight: u16 = if font_family == fonts::HISTORICAL_SERIF {
        fonts::HISTORICAL_SERIF_BOLD_WEIGHT
    } else {
        fonts::DISPLAY_NEOGROTESK_WEIGHT
    };
    let tracking = if font_family == fonts::HISTORICAL_SERIF { "2.5" } else { "0.4" };

    // Phrases >5 chars: keep intact native kerning via crisp masked horizontal reveal + micro-lift
    if chars.len() > 5 {
        let dur = (chars.len() as f64 * stagger_f * 0.55).clamp(8.0, 16.0);
        let p = ease_out_cubic(clamp01((f - start_f) / dur));
        if p <= 0.01 {
            return Svgr::empty();
        }
        let est_w = (chars.len() as f64 * font_size as f64 * 0.68 + 60.0).max(240.0);
        let clip_w = est_w * p;
        let clip_x = cx - est_w * 0.5;
        let clip_y = cy - font_size as f64 * 1.15;
        let clip_h = font_size as f64 * 1.65;
        let lift_y = (1.0 - p) * 14.0;
        let safe_key: String = clip_key
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(18)
            .collect();
        let clip_id = format!(
            "txt-reveal-{safe_key}-{}-{}",
            start_f.round() as i64,
            chars.len()
        );

        let body = if let Some(preset) = glow {
            let (cw, cm, ct) = preset.colors();
            svgr!(
                <g>
                    <text x={format!("{cx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} letter-spacing={tracking} fill={cw} opacity="0.56" text-anchor="middle" filter="url(#geo-glow-wide)">{text}</text>
                    <text x={format!("{cx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} letter-spacing={tracking} fill={cm} opacity="0.82" text-anchor="middle" filter="url(#geo-glow-mid)">{text}</text>
                    <text x={format!("{cx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} letter-spacing={tracking} fill={ct} opacity="0.92" text-anchor="middle" filter="url(#geo-glow-tight)">{text}</text>
                    <text x={format!("{cx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} letter-spacing={tracking} fill={fill} text-anchor="middle">{text}</text>
                </g>
            )
        } else {
            svgr!(
                <g>
                    <text x={format!("{:.2}", cx + 1.5)} y={format!("{:.2}", cy + 4.5)} font-family={font_family} font-size={font_size} font-weight={font_weight} letter-spacing={tracking} fill="#040c14" opacity="0.72" text-anchor="middle" filter="url(#geo-extrude-shadow)">{text}</text>
                    <text x={format!("{:.2}", cx + 1.5)} y={format!("{:.2}", cy + 2.5)} font-family={font_family} font-size={font_size} font-weight={font_weight} letter-spacing={tracking} fill="#061018" opacity="0.88" text-anchor="middle" filter="url(#geo-text-shadow)">{text}</text>
                    <text x={format!("{cx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} letter-spacing={tracking} fill={fill} text-anchor="middle">{text}</text>
                </g>
            )
        };

        return svgr!(
            <g>
                <defs>
                    <clipPath id={clip_id.clone()}>
                        <rect x={format!("{clip_x:.2}")} y={format!("{clip_y:.2}")} width={format!("{clip_w:.2}")} height={format!("{clip_h:.2}")} />
                    </clipPath>
                </defs>
                <g clip-path={format!("url(#{clip_id})")} transform={format!("translate(0, {lift_y:.2})")}>
                    {body}
                </g>
            </g>
        );
    }

    // Short codes (<= 5 chars, e.g. WIB, WITA, 1988): crisp per-character scale pop
    let advances: Vec<f64> = chars
        .iter()
        .map(|&ch| {
            let factor = match ch {
                ' ' => 0.34,
                'I' | 'i' | 'l' | '1' => 0.36,
                'M' | 'W' => 0.88,
                'A' | 'B' | 'T' => 0.66,
                _ => 0.62,
            };
            font_size as f64 * factor
        })
        .collect();
    let total_w: f64 = advances.iter().sum();
    let mut cursor = cx - total_w * 0.5;
    let mut non_space_idx = 0usize;
    let mut nodes: Vec<Svgr<'a>> = Vec::with_capacity(chars.len());

    for (ch, adv) in chars.into_iter().zip(advances) {
        let gx = cursor + adv * 0.5;
        cursor += adv;
        if ch == ' ' {
            continue;
        }
        let ch_start = start_f + non_space_idx as f64 * stagger_f;
        non_space_idx += 1;
        let sc = ease_out_cubic(clamp01((f - ch_start) / timing::CHAR_SCALE_DUR_FRAMES));
        if sc <= 0.01 {
            continue;
        }
        let glyph = ch.to_string();
        let pivot_y = cy - font_size as f64 * 0.32;
        let inner = if let Some(preset) = glow {
            let (cw, cm, ct) = preset.colors();
            svgr!(
                <g>
                    <text x={format!("{gx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} fill={cw} opacity="0.56" text-anchor="middle" filter="url(#geo-glow-wide)">{glyph.clone()}</text>
                    <text x={format!("{gx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} fill={cm} opacity="0.82" text-anchor="middle" filter="url(#geo-glow-mid)">{glyph.clone()}</text>
                    <text x={format!("{gx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} fill={ct} opacity="0.92" text-anchor="middle" filter="url(#geo-glow-tight)">{glyph.clone()}</text>
                    <text x={format!("{:.2}", gx + 1.5)} y={format!("{:.2}", cy + 3.0)} font-family={font_family} font-size={font_size} font-weight={font_weight} fill="#061018" opacity="0.84" text-anchor="middle" filter="url(#geo-text-shadow)">{glyph.clone()}</text>
                    <text x={format!("{gx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} fill={fill} text-anchor="middle">{glyph}</text>
                </g>
            )
        } else {
            svgr!(
                <g>
                    <text x={format!("{:.2}", gx + 1.5)} y={format!("{:.2}", cy + 4.0)} font-family={font_family} font-size={font_size} font-weight={font_weight} fill="#061018" opacity="0.86" text-anchor="middle" filter="url(#geo-text-shadow)">{glyph.clone()}</text>
                    <text x={format!("{gx:.2}")} y={format!("{cy:.2}")} font-family={font_family} font-size={font_size} font-weight={font_weight} fill={fill} text-anchor="middle">{glyph}</text>
                </g>
            )
        };
        nodes.push(svgr!(
            <g transform={format!("translate({gx:.2}, {pivot_y:.2}) scale({sc:.4}) translate({:.2}, {:.2})", -gx, -pivot_y)}>
                {inner}
            </g>
        ));
    }

    svgr!(<g>{nodes}</g>)
}

/// Plane 1: **Map-Surface Perspective Label** (`map_surface_3d`).
///
/// Scales dynamically by `ref_depth_m / depth_m`, inherits the live `camera_roll_deg` + optional
/// `align_angle_deg`, uses **zero screen-edge clamping** (exits naturally via camera pan-off), and
/// enforces kinetic entrance + exit curves.
#[allow(clippy::too_many_arguments)]
pub fn render_map_surface_label<'a>(
    f: f64,
    id: &str,
    sx: f64,
    sy: f64,
    depth_m: f64,
    ref_depth_m: f64,
    camera_roll_deg: f64,
    align_angle_deg: f64,
    title: &'a str,
    sub: Option<(&'a str, &'a str)>,
    base_font_size: f64,
    fill: &'a str,
    glow: Option<GlowPreset>,
    entrance: TextEntrance,
    exit: TextExit,
) -> (Svgr<'a>, Option<LabelTrace>) {
    if depth_m <= 0.1 || sx < -260.0 || sx > WIDTH as f64 + 260.0 || sy < -160.0 || sy > HEIGHT as f64 + 160.0 {
        return (Svgr::empty(), None);
    }

    let exit_scale = match exit {
        TextExit::ScaleCollapse5f { start_f } => eval_scale_collapse_exit(f, start_f),
        TextExit::StrokeRetract6f { start_f } => {
            if f < start_f {
                1.0
            } else {
                1.0 - ease_in_expo((f - start_f) / 6.0)
            }
        }
        TextExit::ReverseZSlam8f { start_f } => {
            if f < start_f {
                1.0
            } else if f >= start_f + timing::Z_SLAM_REVERSE_EXIT_FRAMES {
                0.0
            } else {
                1.0
            }
        }
        TextExit::PanOff => 1.0,
    };
    if exit_scale <= 0.01 {
        return (Svgr::empty(), None);
    }

    let (start_f, ent_scale, ent_dy) = match entrance {
        TextEntrance::CharPop { start_f, .. } => (start_f, 1.0, 0.0),
        TextEntrance::MaskedSlideUp { start_f, dur_f } => {
            let p = ease_out_cubic((f - start_f) / dur_f.max(1.0));
            (start_f, p.max(0.01), (1.0 - p) * 28.0)
        }
        TextEntrance::ZSlam { start_f, dur_f } => {
            let p = ease_out_cubic((f - start_f) / dur_f.max(1.0));
            (start_f, 1.0 + (1.0 - p) * 2.4, 0.0)
        }
        TextEntrance::HighlighterWipe13f { start_f } | TextEntrance::LeaderDraw5f { start_f } => {
            let p = ease_out_cubic((f - start_f) / 6.0);
            (start_f, p.max(0.01), 0.0)
        }
    };
    if f < start_f {
        return (Svgr::empty(), None);
    }

    let persp = (ref_depth_m / depth_m).clamp(0.62, 1.75);
    let total_scale = persp * ent_scale * exit_scale;
    let total_rot = camera_roll_deg + align_angle_deg;
    let font_sz = base_font_size.round() as usize;

    let main_node = match entrance {
        TextEntrance::CharPop { start_f, stagger_f } => render_char_pop_pure(
            f,
            start_f,
            stagger_f,
            id,
            title,
            0.0,
            0.0,
            fonts::DISPLAY_NEOGROTESK,
            font_sz,
            fill,
            glow,
        ),
        _ => {
            if let Some(preset) = glow {
                let (cw, cm, ct) = preset.colors();
                svgr!(
                    <g>
                        <text x="0" y="0" font-family={fonts::DISPLAY_NEOGROTESK} font-size={font_sz} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={cw} opacity="0.60" text-anchor="middle" filter="url(#geo-glow-wide)">{title}</text>
                        <text x="0" y="0" font-family={fonts::DISPLAY_NEOGROTESK} font-size={font_sz} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={cm} opacity="0.84" text-anchor="middle" filter="url(#geo-glow-mid)">{title}</text>
                        <text x="0" y="0" font-family={fonts::DISPLAY_NEOGROTESK} font-size={font_sz} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={ct} opacity="0.94" text-anchor="middle" filter="url(#geo-glow-tight)">{title}</text>
                        <text x="0" y="0" font-family={fonts::DISPLAY_NEOGROTESK} font-size={font_sz} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={fill} text-anchor="middle">{title}</text>
                    </g>
                )
            } else {
                svgr!(
                    <g>
                        <text x="2.5" y="4.0" font-family={fonts::DISPLAY_NEOGROTESK} font-size={font_sz} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.78" text-anchor="middle" filter="url(#geo-text-shadow)">{title}</text>
                        <text x="0" y="0" font-family={fonts::DISPLAY_NEOGROTESK} font-size={font_sz} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={fill} text-anchor="middle">{title}</text>
                    </g>
                )
            }
        }
    };

    let sub_node = if let Some((sub_txt, sub_fill)) = sub {
        let sub_sz = ((base_font_size * 0.68).round() as usize).max(26);
        let sub_y = base_font_size * 0.92;
        let sub_p = ease_out_cubic((f - (start_f + 4.0)) / 6.0);
        if sub_p > 0.01 {
            svgr!(
                <g opacity={format!("{sub_p:.4}")} transform={format!("translate(0, {sub_y:.2})")}>
                    <text x="2.0" y="3.0" font-family={fonts::STAT_IMPACT} font-size={sub_sz} font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#000000" opacity="0.78" text-anchor="middle" filter="url(#geo-text-shadow)">{sub_txt}</text>
                    <text x="0" y="0" font-family={fonts::STAT_IMPACT} font-size={sub_sz} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={sub_fill} text-anchor="middle">{sub_txt}</text>
                </g>
            )
        } else {
            Svgr::empty()
        }
    } else {
        Svgr::empty()
    };

    let half_w = title.chars().count() as f64 * base_font_size * 0.30 * persp;
    let half_h = base_font_size * 0.65 * persp;
    let rendered_x = sx;
    let rendered_y = sy + ent_dy;
    let skating_px = (rendered_x - sx).hypot(rendered_y - sy);
    let trace = LabelTrace {
        id: id.to_string(),
        plane: "map_surface_3d",
        anchor_x: sx,
        anchor_y: sy,
        label_x: rendered_x,
        label_y: rendered_y,
        bbox: [rendered_x - half_w, rendered_y - half_h, rendered_x + half_w, rendered_y + half_h * 1.8],
        skating_px,
        has_kinetic_motion: true,
    };

    let svg = svgr!(
        <g transform={format!("translate({rendered_x:.2}, {rendered_y:.2}) rotate({total_rot:.3}) scale({total_scale:.4})")}>
            {main_node}
            {sub_node}
        </g>
    );
    (svg, Some(trace))
}

/// Plane 2: **Physically Anchored Editorial Callout** (`anchored_callout`).
///
/// Connects an exact 3D ground dot `(anchor_x, anchor_y)` to an upright screen callout via either:
/// - **13-frame Sharp `rx=0` Yellow Highlighter Tape Wipe** (`#ebf832` + `#262820` ink, zero border), or
/// - **5-frame Bent 45° Leader Line** (`2.5px` angled stem + horizontal underline).
///
/// Exits cleanly with 5-frame Scale Collapse or 6-frame Stroke Retraction before camera swoops.
fn eval_reverse_z_slam_exit(f: f64, start_f: f64) -> (f64, f64) {
    if f < start_f {
        return (1.0, 1.0);
    }
    if f >= start_f + timing::Z_SLAM_REVERSE_EXIT_FRAMES {
        return (0.0, 0.0);
    }
    let out_p = ease_in_expo((f - start_f) / timing::Z_SLAM_REVERSE_EXIT_FRAMES);
    let scale = 1.0 + (timing::Z_SLAM_START_SCALE - 1.0) * out_p;
    let alpha = clamp01(1.0 - (out_p - 0.65).max(0.0) / 0.35);
    (scale, alpha)
}

/// Estimate proportional display text width in pixels for `Montserrat` / `Inter` ExtraBold-Black.
///
/// Accounts for wide geometric uppercase glyphs (`M`, `W`, `R`, `A`, `K`, `S`, `O`) rather than
/// assuming narrow condensed advances so callout ribbons, bounding boxes, and suffix-morph seams
/// never clip or collide.
pub fn estimate_display_text_width(text: &str, font_size: f64) -> f64 {
    let mut sum = 0.0;
    for ch in text.chars() {
        let adv = match ch {
            ' ' => 0.30,
            'I' | 'i' | 'l' | '!' | '|' | '.' | ',' | ':' | ';' | '\'' => 0.34,
            'J' | 'f' | 'j' | 'r' | 't' | '-' | '·' => 0.46,
            'M' | 'W' => 0.96,
            'Q' | 'O' | 'G' | 'D' | 'H' | 'N' | 'U' | 'A' | 'R' | 'K' | 'V' | 'X' | 'Y' => 0.76,
            'B' | 'C' | 'E' | 'F' | 'L' | 'P' | 'S' | 'T' | 'Z' => 0.69,
            'm' | 'w' => 0.86,
            '?' | '%' | '×' | '<' | '>' | '=' => 0.64,
            '0'..='9' => 0.66,
            _ => 0.58,
        };
        sum += adv * font_size;
    }
    sum
}

/// Compute safe-zone-clamped callout offset `(leader_dx, leader_dy)` from a 3D map anchor
/// `(anchor_x, anchor_y)` so the full ribbon and optional sublabel stay strictly inside
/// Geoverum's asymmetric cross-platform 9:16 organic safe bounds (`safe_zone`).
pub fn clamped_callout_offset(
    anchor_x: f64,
    anchor_y: f64,
    title: &str,
    font_size: usize,
    pref_dx: f64,
    pref_dy: f64,
    has_sub: bool,
) -> (f64, f64) {
    let est_w = (estimate_display_text_width(title, font_size as f64) + 52.0).max(132.0);
    let est_h = font_size as f64 * 1.44;
    let half_w = est_w * 0.5;
    let half_h = est_h * 0.5;
    let sub_extra = if has_sub { 48.0 } else { 0.0 };

    let min_cy = safe_zone::ORGANIC_TOP + half_h + 10.0;
    let max_cy = (timing::SUBTITLE_CALIBRATED_Y - 64.0) - half_h - sub_extra;
    let cy = (anchor_y + pref_dy).clamp(min_cy, max_cy.max(min_cy));
    let bottom_y = cy + half_h + sub_extra;
    let cx = safe_zone::clamp_centered_x(anchor_x + pref_dx, bottom_y, half_w + 8.0, false);
    (cx - anchor_x, cy - anchor_y)
}

#[allow(clippy::too_many_arguments)]
pub fn render_anchored_callout<'a>(
    f: f64,
    id: &str,
    anchor_x: f64,
    anchor_y: f64,
    title: &'a str,
    sub: Option<(&'a str, &'a str)>,
    font_size: usize,
    style: AnchoredCalloutStyle<'a>,
    start_f: f64,
    exit: TextExit,
) -> (Svgr<'a>, Option<LabelTrace>) {
    if f < start_f {
        return (Svgr::empty(), None);
    }
    let (rev_scale, rev_alpha) = match exit {
        TextExit::ReverseZSlam8f { start_f: ef } => eval_reverse_z_slam_exit(f, ef),
        _ => (1.0, 1.0),
    };
    if rev_alpha <= 0.01 {
        return (Svgr::empty(), None);
    }
    let exit_k = match exit {
        TextExit::ScaleCollapse5f { start_f: ef } => eval_scale_collapse_exit(f, ef),
        TextExit::StrokeRetract6f { start_f: ef } => {
            if f < ef {
                1.0
            } else {
                1.0 - ease_in_expo((f - ef) / 6.0)
            }
        }
        TextExit::ReverseZSlam8f { .. } | TextExit::PanOff => 1.0,
    };
    if exit_k <= 0.01 {
        return (Svgr::empty(), None);
    }

    let est_w = (estimate_display_text_width(title, font_size as f64) + 52.0).max(132.0);
    let est_h = font_size as f64 * 1.44;

    let (svg, trace) = match style {
        AnchoredCalloutStyle::HighlighterTape {
            ribbon_fill,
            ink_fill,
            leader_dx,
            leader_dy,
        } => {
            let wipe = ease_out_cubic((f - start_f) / timing::HIGHLIGHTER_WIPE_FRAMES) * exit_k;
            let stem_p = ease_out_cubic((f - start_f) / timing::BENT_LEADER_FRAMES) * exit_k;
            let cx = anchor_x + leader_dx;
            let cy = anchor_y + leader_dy;
            let rx0 = cx - est_w * 0.5;
            let ry0 = cy - est_h * 0.5;
            let text_baseline_y = ry0 + est_h * 0.5 + font_size as f64 * 0.34;
            let clip_w = est_w * wipe;
            let clip_id = format!("hl-clip-{id}");

            // Subtle short connector pin stem from ground anchor dot to nearest tape edge
            let stem_target_y = if leader_dy >= 0.0 { ry0 } else { ry0 + est_h };
            let stem_x2 = anchor_x + (cx - anchor_x) * stem_p;
            let stem_y2 = anchor_y + (stem_target_y - anchor_y) * stem_p;

            let sub_node = if let Some((sub_txt, sub_fill)) = sub {
                let sub_p = ease_out_cubic((f - (start_f + 6.0)) / 6.0) * exit_k;
                let sub_sz = (font_size * 68 / 100).max(24);
                let sub_y = ry0 + est_h + sub_sz as f64 * 1.24;
                svgr!(
                    <g opacity={format!("{sub_p:.4}")}>
                        <text x={format!("{:.2}", cx + 1.5)} y={format!("{:.2}", sub_y + 4.0)} font-family={fonts::STAT_IMPACT} font-size={sub_sz} font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#040c14" opacity="0.72" text-anchor="middle" filter="url(#geo-extrude-shadow)">{sub_txt}</text>
                        <text x={format!("{:.2}", cx + 1.5)} y={format!("{:.2}", sub_y + 2.5)} font-family={fonts::STAT_IMPACT} font-size={sub_sz} font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#061018" opacity="0.88" text-anchor="middle" filter="url(#geo-text-shadow)">{sub_txt}</text>
                        <text x={format!("{cx:.2}")} y={format!("{sub_y:.2}")} font-family={fonts::STAT_IMPACT} font-size={sub_sz} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={sub_fill} text-anchor="middle">{sub_txt}</text>
                    </g>
                )
            } else {
                Svgr::empty()
            };

            let trace = LabelTrace {
                id: id.to_string(),
                plane: "anchored_callout",
                anchor_x,
                anchor_y,
                label_x: cx,
                label_y: cy,
                bbox: [rx0, ry0, rx0 + est_w, ry0 + est_h + if sub.is_some() { 44.0 } else { 0.0 }],
                skating_px: 0.0,
                has_kinetic_motion: true,
            };

            let svg = svgr!(
                <g>
                    <defs>
                        <clipPath id={clip_id.clone()}>
                            <rect x={format!("{rx0:.2}")} y={format!("{:.2}", ry0 - 6.0)} width={format!("{clip_w:.2}")} height={format!("{:.2}", est_h + 12.0)} />
                        </clipPath>
                    </defs>
                    // Crisp white ground dot & thin pin stem linking tape physically to 3D point
                    <line x1={format!("{anchor_x:.2}")} y1={format!("{anchor_y:.2}")} x2={format!("{stem_x2:.2}")} y2={format!("{stem_y2:.2}")} stroke="#ffffff" stroke-width="2.5" opacity={format!("{:.3}", 0.90 * exit_k)} />
                    <circle cx={format!("{anchor_x:.2}")} cy={format!("{anchor_y:.2}")} r={format!("{:.2}", 5.5 * exit_k)} fill="#ffffff" />
                    // Sharp-cornered (rx=0, zero stroke) Geoverum editorial highlighter ribbon + optical padding
                    <g clip-path={format!("url(#{clip_id})")}>
                        <rect x={format!("{:.2}", rx0 + 4.0)} y={format!("{:.2}", ry0 + 6.0)} width={format!("{est_w:.2}")} height={format!("{est_h:.2}")} rx="0" fill="#000000" opacity="0.42" filter="url(#geo-text-shadow)" />
                        <rect x={format!("{rx0:.2}")} y={format!("{ry0:.2}")} width={format!("{est_w:.2}")} height={format!("{est_h:.2}")} rx="0" fill={ribbon_fill} />
                        <text x={format!("{cx:.2}")} y={format!("{text_baseline_y:.2}")} font-family={fonts::DISPLAY_NEOGROTESK} font-size={font_size} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} letter-spacing="0.4" fill={ink_fill} text-anchor="middle">{title}</text>
                    </g>
                    {sub_node}
                </g>
            );
            (svg, Some(trace))
        }
        AnchoredCalloutStyle::BentLeader45 { line_color, dx, dy } => {
            let line_p = ease_out_cubic((f - start_f) / timing::BENT_LEADER_FRAMES) * exit_k;
            let text_p = ease_out_cubic((f - (start_f + 3.0)) / 5.0) * exit_k;

            let elbow_x = anchor_x + dx * 0.42;
            let elbow_y = anchor_y + dy;
            let end_x = anchor_x + dx + if dx >= 0.0 { est_w * 0.88 } else { -est_w * 0.88 };
            let end_y = elbow_y;

            let seg1_len = (elbow_x - anchor_x).hypot(elbow_y - anchor_y);
            let seg2_len = (end_x - elbow_x).abs();
            let total_len = (seg1_len + seg2_len).max(1.0);
            let dash_offset = total_len * (1.0 - line_p);

            let label_cx = f64::midpoint(elbow_x, end_x);
            let label_y = end_y - 16.0;
            let sub_node = if let Some((sub_txt, sub_fill)) = sub {
                let sub_sz = (font_size * 68 / 100).max(24);
                let sub_y = end_y + sub_sz as f64 * 1.24;
                svgr!(
                    <g opacity={format!("{text_p:.4}")}>
                        <text x={format!("{:.2}", label_cx + 1.5)} y={format!("{:.2}", sub_y + 4.0)} font-family={fonts::STAT_IMPACT} font-size={sub_sz} font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#040c14" opacity="0.72" text-anchor="middle" filter="url(#geo-extrude-shadow)">{sub_txt}</text>
                        <text x={format!("{:.2}", label_cx + 1.5)} y={format!("{:.2}", sub_y + 2.5)} font-family={fonts::STAT_IMPACT} font-size={sub_sz} font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#061018" opacity="0.88" text-anchor="middle" filter="url(#geo-text-shadow)">{sub_txt}</text>
                        <text x={format!("{label_cx:.2}")} y={format!("{sub_y:.2}")} font-family={fonts::STAT_IMPACT} font-size={sub_sz} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={sub_fill} text-anchor="middle">{sub_txt}</text>
                    </g>
                )
            } else {
                Svgr::empty()
            };

            let x_min = elbow_x.min(end_x);
            let x_max = elbow_x.max(end_x);
            let trace = LabelTrace {
                id: id.to_string(),
                plane: "anchored_callout",
                anchor_x,
                anchor_y,
                label_x: label_cx,
                label_y,
                bbox: [x_min, label_y - font_size as f64, x_max, end_y + if sub.is_some() { 36.0 } else { 8.0 }],
                skating_px: 0.0,
                has_kinetic_motion: true,
            };

            let path_d = format!("M {anchor_x:.2} {anchor_y:.2} L {elbow_x:.2} {elbow_y:.2} L {end_x:.2} {end_y:.2}");
            let svg = svgr!(
                <g>
                    <circle cx={format!("{anchor_x:.2}")} cy={format!("{anchor_y:.2}")} r={format!("{:.2}", 6.5 * exit_k)} fill={line_color} />
                    <circle cx={format!("{anchor_x:.2}")} cy={format!("{anchor_y:.2}")} r={format!("{:.2}", 3.0 * exit_k)} fill="#ffffff" />
                    <path d={path_d.clone()} fill="none" stroke="#000000" stroke-width="5.5" opacity={format!("{:.3}", 0.55 * exit_k)} stroke-dasharray={format!("{total_len:.2}")} stroke-dashoffset={format!("{dash_offset:.2}")} />
                    <path d={path_d} fill="none" stroke={line_color} stroke-width="3.0" stroke-dasharray={format!("{total_len:.2}")} stroke-dashoffset={format!("{dash_offset:.2}")} />
                    <g opacity={format!("{text_p:.4}")} transform={format!("translate({:.2}, {:.2}) scale({:.4})", label_cx, label_y, 0.85 + 0.15 * text_p)}>
                        <text x="2.5" y="4.0" font-family={fonts::DISPLAY_NEOGROTESK} font-size={font_size} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.82" text-anchor="middle" filter="url(#geo-text-shadow)">{title}</text>
                        <text x="0" y="0" font-family={fonts::DISPLAY_NEOGROTESK} font-size={font_size} font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{title}</text>
                    </g>
                    {sub_node}
                </g>
            );
            (svg, Some(trace))
        }
    };
    if (rev_scale - 1.0).abs() > 1e-4 || rev_alpha < 0.999 {
        let tf = format!(
            "translate({anchor_x:.2}, {anchor_y:.2}) scale({rev_scale:.4}) translate({:.2}, {:.2})",
            -anchor_x, -anchor_y
        );
        return (
            svgr!(<g opacity={format!("{rev_alpha:.4}")} transform={tf}>{svg}</g>),
            trace,
        );
    }
    (svg, trace)
}

/// Plane 3: **Screen-Space Hero Title** (`screen_hero`) with mandatory kinetic entrance & exit.
#[allow(clippy::too_many_arguments)]
pub fn render_screen_hero<'a>(
    f: f64,
    id: &str,
    title: &'a str,
    x: f64,
    y: f64,
    font_family: &'a str,
    font_size: usize,
    fill: &'a str,
    glow: Option<GlowPreset>,
    entrance: TextEntrance,
    exit: TextExit,
) -> (Svgr<'a>, Option<LabelTrace>) {
    let svg = match entrance {
        TextEntrance::ZSlam { start_f, dur_f } => {
            let rev_exit = match exit {
                TextExit::ReverseZSlam8f { start_f: ef } => Some(ef),
                _ => None,
            };
            let collapse_k = match exit {
                TextExit::ScaleCollapse5f { start_f: ef } => eval_scale_collapse_exit(f, ef),
                _ => 1.0,
            };
            if f < start_f || collapse_k <= 0.01 {
                return (Svgr::empty(), None);
            }
            if let Some(ef) = rev_exit
                && f >= ef + timing::Z_SLAM_REVERSE_EXIT_FRAMES
            {
                return (Svgr::empty(), None);
            }
            let node = render_z_slam_title_with_exit(
                f, start_f, dur_f, rev_exit, title, x, y, font_family, font_size, fill, glow,
            );
            if collapse_k < 0.999 {
                svgr!(<g transform={format!("translate({x:.2}, {y:.2}) scale({collapse_k:.4}) translate({:.2}, {:.2})", -x, -y)}>{node}</g>)
            } else {
                node
            }
        }
        TextEntrance::CharPop { start_f, stagger_f } => {
            let (scale, alpha) = match exit {
                TextExit::ScaleCollapse5f { start_f: ef } => {
                    (eval_scale_collapse_exit(f, ef), 1.0)
                }
                TextExit::ReverseZSlam8f { start_f: ef } => eval_reverse_z_slam_exit(f, ef),
                _ => (1.0, 1.0),
            };
            if f < start_f || scale <= 0.01 || alpha <= 0.01 {
                return (Svgr::empty(), None);
            }
            let node = render_char_pop_pure(
                f, start_f, stagger_f, id, title, x, y, font_family, font_size, fill, glow,
            );
            svgr!(<g opacity={format!("{alpha:.4}")} transform={format!("translate({x:.2}, {y:.2}) scale({scale:.4}) translate({:.2}, {:.2})", -x, -y)}>{node}</g>)
        }
        _ => {
            let start_f = match entrance {
                TextEntrance::MaskedSlideUp { start_f, .. }
                | TextEntrance::HighlighterWipe13f { start_f }
                | TextEntrance::LeaderDraw5f { start_f } => start_f,
                _ => 0.0,
            };
            let collapse_k = match exit {
                TextExit::ScaleCollapse5f { start_f: ef } => eval_scale_collapse_exit(f, ef),
                _ => 1.0,
            };
            if f < start_f || collapse_k <= 0.01 {
                return (Svgr::empty(), None);
            }
            let p = ease_out_cubic((f - start_f) / 10.0) * collapse_k;
            svgr!(
                <g opacity={format!("{p:.4}")} transform={format!("translate({x:.2}, {:.2})", y + (1.0 - p) * 24.0)}>
                    <text x="3" y="5" font-family={font_family} font-size={font_size} font-weight="900" fill="#000000" opacity="0.75" text-anchor="middle" filter="url(#geo-text-shadow)">{title}</text>
                    <text x="0" y="0" font-family={font_family} font-size={font_size} font-weight="900" fill={fill} text-anchor="middle">{title}</text>
                </g>
            )
        }
    };

    let half_w = title.chars().count() as f64 * font_size as f64 * 0.30;
    let trace = LabelTrace {
        id: id.to_string(),
        plane: "screen_hero",
        anchor_x: x,
        anchor_y: y,
        label_x: x,
        label_y: y,
        bbox: [x - half_w, y - font_size as f64 * 0.8, x + half_w, y + font_size as f64 * 0.2],
        skating_px: 0.0,
        has_kinetic_motion: true,
    };
    (svg, Some(trace))
}

/// Mechanical vertical clipped drum-roll clock/value ticker (`from_text` rolls smoothly into `to_text`).
#[allow(clippy::too_many_arguments)]
pub fn render_mechanical_clock_ticker<'a>(
    f: f64,
    id: &str,
    cx: f64,
    cy: f64,
    from_text: &'a str,
    to_text: &'a str,
    from_color: &'a str,
    to_color: &'a str,
    font_size: usize,
    shift_start_f: f64,
    shift_dur_f: f64,
    roll_up: bool,
    opacity: f64,
) -> Svgr<'a> {
    if opacity <= 0.01 {
        return Svgr::empty();
    }
    let p = ease_in_out_cubic(clamp01((f - shift_start_f) / shift_dur_f.max(1.0)));
    let h = font_size as f64 * 1.25;
    let w = (from_text.len().max(to_text.len()) as f64 * font_size as f64 * 0.72).max(240.0);
    let dir = if roll_up { -1.0 } else { 1.0 };
    let y_from = cy + dir * p * h;
    let y_to = cy - dir * (1.0 - p) * h;
    let clip_id = format!("ticker-clip-{id}");

    svgr!(
        <g opacity={format!("{opacity:.4}")}>
            <defs>
                <clipPath id={clip_id.clone()}>
                    <rect x={format!("{:.2}", cx - w * 0.5)} y={format!("{:.2}", cy - h * 0.78)} width={format!("{w:.2}")} height={format!("{h:.2}")} />
                </clipPath>
            </defs>
            <g clip-path={format!("url(#{clip_id})")}>
                <text x={format!("{:.2}", cx + 2.5)} y={format!("{:.2}", y_from + 3.5)} font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#000000" opacity="0.80" text-anchor="middle" filter="url(#geo-text-shadow)">{from_text}</text>
                <text x={format!("{cx:.2}")} y={format!("{y_from:.2}")} font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={from_color} text-anchor="middle">{from_text}</text>
                <text x={format!("{:.2}", cx + 2.5)} y={format!("{:.2}", y_to + 3.5)} font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#000000" opacity="0.80" text-anchor="middle" filter="url(#geo-text-shadow)">{to_text}</text>
                <text x={format!("{cx:.2}")} y={format!("{y_to:.2}")} font-family={fonts::STAT_IMPACT} font-size={font_size} font-weight={fonts::STAT_IMPACT_WEIGHT} fill={to_color} text-anchor="middle">{to_text}</text>
            </g>
        </g>
    )
}

/// UAE-calibrated `-7.5 deg` tilted crisp white diagonal split-screen comparison panel (`10f` in / `12f` collapse out).
///
/// Renders a bold split-screen comparison band cleanly inside the 9:16 frame, pairing two
/// contrasting cities/states before collapsing swiftly back into the full-bleed 3D world.
#[allow(clippy::too_many_arguments)]
pub fn render_diagonal_split_comparison<'a>(
    f: f64,
    start_f: f64,
    exit_f: f64,
    left_city: &'a str,
    left_sub: &'a str,
    left_accent: &'a str,
    right_city: &'a str,
    right_sub: &'a str,
    right_accent: &'a str,
    center_symbol: &'a str,
) -> Svgr<'a> {
    if f < start_f || f >= exit_f + timing::SPLIT_SCREEN_OUT_FRAMES {
        return Svgr::empty();
    }
    let p_in = ease_out_cubic((f - start_f) / timing::SPLIT_SCREEN_IN_FRAMES);
    let p_out = if f >= exit_f {
        1.0 - ease_in_expo((f - exit_f) / timing::SPLIT_SCREEN_OUT_FRAMES)
    } else {
        1.0
    };
    let active = p_in * p_out;
    if active <= 0.01 {
        return Svgr::empty();
    }

    // Full-bleed edge-to-edge diagonal split (-7.5 deg tilted crisp white bar from y=-60 to y=1980, matching UAE exemplar)
    let slide_left = (1.0 - active) * -680.0;
    let slide_right = (1.0 - active) * 680.0;
    let sym_scale = ease_out_cubic((f - (start_f + 6.0)) / 8.0) * p_out;

    svgr!(
        <g>
            // Full-bleed left pane wash (y=-60..1980, zero mid-screen cutoff box!)
            <g transform={format!("translate({slide_left:.2}, 0)")}>
                <polygon points="-120,-60 660,-60 400,1980 -120,1980" fill={left_accent} opacity="0.16" />
                <text x="279.5" y="644.5" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#040c14" opacity="0.72" text-anchor="middle" filter="url(#geo-extrude-shadow)">{left_city}</text>
                <text x="279" y="642" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#061018" opacity="0.86" text-anchor="middle" filter="url(#geo-text-shadow)">{left_city}</text>
                <text x="278" y="640" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{left_city}</text>
                <text x="279.5" y="709.5" font-family={fonts::STAT_IMPACT} font-size="44" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#040c14" opacity="0.72" text-anchor="middle" filter="url(#geo-extrude-shadow)">{left_sub}</text>
                <text x="279" y="707.5" font-family={fonts::STAT_IMPACT} font-size="44" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#061018" opacity="0.86" text-anchor="middle" filter="url(#geo-text-shadow)">{left_sub}</text>
                <text x="278" y="706" font-family={fonts::STAT_IMPACT} font-size="44" font-weight={fonts::STAT_IMPACT_WEIGHT} fill={left_accent} text-anchor="middle">{left_sub}</text>
            </g>
            // Full-bleed right pane wash (y=-60..1980)
            <g transform={format!("translate({slide_right:.2}, 0)")}>
                <polygon points="660,-60 1200,-60 1200,1980 400,1980" fill={right_accent} opacity="0.16" />
                <text x="763.5" y="794.5" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#040c14" opacity="0.72" text-anchor="middle" filter="url(#geo-extrude-shadow)">{right_city}</text>
                <text x="763" y="792" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#061018" opacity="0.86" text-anchor="middle" filter="url(#geo-text-shadow)">{right_city}</text>
                <text x="762" y="790" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{right_city}</text>
                <text x="763.5" y="859.5" font-family={fonts::STAT_IMPACT} font-size="44" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#040c14" opacity="0.72" text-anchor="middle" filter="url(#geo-extrude-shadow)">{right_sub}</text>
                <text x="763" y="857.5" font-family={fonts::STAT_IMPACT} font-size="44" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#061018" opacity="0.86" text-anchor="middle" filter="url(#geo-text-shadow)">{right_sub}</text>
                <text x="762" y="856" font-family={fonts::STAT_IMPACT} font-size="44" font-weight={fonts::STAT_IMPACT_WEIGHT} fill={right_accent} text-anchor="middle">{right_sub}</text>
            </g>
            // Edge-to-edge 16px tilted white divider bar sweeping clean from top edge to bottom edge
            <line
                x1={format!("{:.2}", 660.0 + slide_left * 0.35)}
                y1="-60"
                x2={format!("{:.2}", 400.0 + slide_right * 0.35)}
                y2="1980"
                stroke="#ffffff"
                stroke-width="16"
                opacity={format!("{active:.4}")}
            />
            // Center operator symbol ("=" or "≠") popping with Deep Glow
            <g transform={format!("translate(530, 725) scale({sym_scale:.4})")}>
                <text x="0" y="34" font-family={fonts::STAT_IMPACT} font-size="140" font-weight={fonts::STAT_IMPACT_WEIGHT} fill={colors::CYAN_GLOW} opacity="0.78" text-anchor="middle" filter="url(#geo-glow-mid)">{center_symbol}</text>
                <text x="2" y="38" font-family={fonts::STAT_IMPACT} font-size="140" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#040c14" opacity="0.82" text-anchor="middle" filter="url(#geo-text-shadow)">{center_symbol}</text>
                <text x="0" y="34" font-family={fonts::STAT_IMPACT} font-size="140" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#ffffff" text-anchor="middle">{center_symbol}</text>
            </g>
        </g>
    )
}

/// Holland-calibrated **Full-Bleed 1080×1920 Archival Page Swipe** (`archival_page_peel.jpg` DNA).
///
/// Sweeps the **entire full-bleed archival map world** (`archival_world`) diagonally off the
/// upper-left corner over `dur_f` frames (`8..12f`) with a subtle paper tilt, crisp cream paper
/// edge, and grounded drop shadow cast directly onto `underneath_world` — never a small floating
/// card pasted over the map.
pub fn render_full_bleed_archival_page_swipe<'a>(
    f: f64,
    swipe_start_f: f64,
    dur_f: f64,
    archival_world: Svgr<'a>,
    underneath_world: Svgr<'a>,
) -> Svgr<'a> {
    let p = ease_in_expo(clamp01((f - swipe_start_f) / dur_f.max(1.0)));
    if p <= 0.001 {
        return archival_world;
    }
    if p >= 0.999 {
        return underneath_world;
    }

    // Whole 1080x1920 archival world lifts slightly and sweeps diagonally off upper-left
    let tx = -p * 1380.0;
    let ty = -p * 980.0;
    let rot = -p * 16.0;
    let sc = 1.0 + p * 0.05;
    let shadow_op = (0.58 * (1.0 - p * 0.55)).max(0.0);

    svgr!(
        <g>
            // Modern sunlit world revealed cleanly underneath
            {underneath_world}
            // Full-bleed 1080x1920 archival world sheet swiping diagonally off upper-left
            <g transform={format!("translate({tx:.2}, {ty:.2}) rotate({rot:.3}, 540, 960) scale({sc:.4})")}>
                // Grounded paper shadow cast by the peeling sheet onto the sunlit map beneath
                <rect x="24" y="28" width={WIDTH} height={HEIGHT} fill="#000000" opacity={format!("{shadow_op:.4}")} filter="url(#geo-extrude-shadow)" />
                // Thin cream archival paper backing & crisp deckle border along full 1080x1920 sheet
                <rect x="-10" y="-10" width={WIDTH + 20} height={HEIGHT + 20} fill={colors::ARCHIVAL_PAPER_BG} />
                {archival_world}
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="none" stroke="#f2ead2" stroke-width="10" opacity="0.88" />
            </g>
        </g>
    )
}

/// Declarative camera beat enforcing Geoverum's **63% Calm Micro-Creep + 15% Punchy Whip-Swoop**
/// cadence (eliminating continuously floaty orbits while reading text).
#[derive(Debug, Clone, Copy)]
pub struct CameraBeat {
    /// First frame when the camera arrives at this reading hold (after a quick whip-swoop).
    pub arrive_frame: f64,
    /// Last frame of the calm micro-creep reading hold before whipping to the next beat.
    pub hold_end_frame: f64,
    pub target: [f64; 3],
    pub distance: f64,
    pub azimuth_deg: f64,
    pub elevation_deg: f64,
    pub fov_deg: f64,
    pub roll_deg: f64,
    /// Subtle continuous micro-creep zoom-in & roll drift during the reading hold (`< 1.5 px/f`).
    pub creep_zoom_delta: f64,
    pub creep_az_delta_deg: f64,
    pub creep_roll_delta_deg: f64,
}

/// Compile a list of structured `CameraBeat` holds into a `Drone3dRig` with crisp `WhipCut`
/// arrivals followed by `Contemplative` micro-creep holds (matching the 22,532-frame corpus cadence).
pub fn compile_camera_beats(beats: &[CameraBeat], fps: f64) -> Drone3dRig {
    let mut wps = Vec::with_capacity(beats.len() * 2);
    for (i, b) in beats.iter().enumerate() {
        wps.push(Drone3dWaypoint {
            frame: b.arrive_frame,
            target: b.target,
            distance: b.distance,
            azimuth_deg: b.azimuth_deg,
            elevation_deg: b.elevation_deg,
            fov_deg: b.fov_deg,
            roll_deg: b.roll_deg,
            focus_blur: 0.0,
            urgency: if i == 0 {
                PacingUrgency::Narrative
            } else {
                PacingUrgency::WhipCut
            },
        });
        if b.hold_end_frame > b.arrive_frame + 4.0 {
            wps.push(Drone3dWaypoint {
                frame: b.hold_end_frame,
                target: b.target,
                distance: (b.distance + b.creep_zoom_delta).max(3.0),
                azimuth_deg: b.azimuth_deg + b.creep_az_delta_deg,
                elevation_deg: b.elevation_deg,
                fov_deg: b.fov_deg,
                roll_deg: b.roll_deg + b.creep_roll_delta_deg,
                focus_blur: 0.0,
                urgency: PacingUrgency::Contemplative,
            });
        }
    }
    Drone3dRig::new(wps, fps)
}

/// Camera-first 9:16 auto-framing helper: computes a `target` and `distance` so all 3D world XZ
/// anchors land comfortably inside the cross-platform 9:16 organic safe zone (shifted slightly west
/// to leave room for the TikTok/Reels/Shorts lower-right interaction rail without clamping labels!).
pub fn auto_frame_xz_for_9x16(
    points_xz: &[[f32; 2]],
    fov_deg: f64,
    elevation_deg: f64,
    padding: f64,
) -> ([f64; 3], f64) {
    if points_xz.is_empty() {
        return ([0.0, 0.3, 0.0], 20.0);
    }
    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_z, mut max_z) = (f64::INFINITY, f64::NEG_INFINITY);
    for &[x, z] in points_xz {
        let (xf, zf) = (f64::from(x), f64::from(z));
        min_x = min_x.min(xf);
        max_x = max_x.max(xf);
        min_z = min_z.min(zf);
        max_z = max_z.max(zf);
    }
    let span_x = (max_x - min_x).max(2.5);
    let span_z = (max_z - min_z).max(2.5);
    let half_vfov = (fov_deg * 0.5).to_radians();
    // 9:16 usable safe width (~76% of 1080px -> aspect ~0.43) and usable height (~58% of 1920px)
    let half_hfov_safe = (half_vfov.tan() * 0.44).atan();
    let dist_x = (span_x * 0.5 * padding) / half_hfov_safe.tan().max(0.15);
    let sin_el = elevation_deg.to_radians().sin().max(0.35);
    let dist_z = (span_z * 0.5 * padding * sin_el) / (half_vfov.tan() * 0.62).max(0.15);
    let dist = dist_x.max(dist_z).max(9.5);

    // Shift camera target slightly east (+X) so subjects naturally sit slightly left of the lower-right social rail
    let cx = f64::midpoint(min_x, max_x) + span_x * 0.08;
    let cz = f64::midpoint(min_z, max_z);
    ([cx, 0.35, cz], dist)
}

fn lerp_hex(a: &str, b: &str, t: f64) -> String {
    let parse = |s: &str| -> (f64, f64, f64) {
        let h = s.trim_start_matches('#');
        if h.len() >= 6 {
            let r = f64::from(u8::from_str_radix(&h[0..2], 16).unwrap_or(255));
            let g = f64::from(u8::from_str_radix(&h[2..4], 16).unwrap_or(255));
            let bl = f64::from(u8::from_str_radix(&h[4..6], 16).unwrap_or(255));
            (r, g, bl)
        } else {
            (255.0, 255.0, 255.0)
        }
    };
    let (ar, ag, ab) = parse(a);
    let (br, bg, bb) = parse(b);
    let u = clamp01(t);
    let r = (ar + (br - ar) * u).round().clamp(0.0, 255.0) as u8;
    let g = (ag + (bg - ag) * u).round().clamp(0.0, 255.0) as u8;
    let bl = (ab + (bb - ab) * u).round().clamp(0.0, 255.0) as u8;
    format!("#{r:02x}{g:02x}{bl:02x}")
}

/// Render a reference-grade translucent country highlight over satellite relief:
/// organic fractal spread mask, glowing white perimeter rim, and polygon-clipped tonal-in-fill
/// territory typography in a darker saturated shade of the country fill.
#[allow(clippy::too_many_arguments)]
pub fn render_tonal_infill_territory<'a>(
    f: f64,
    start_f: f64,
    id: &str,
    path_d: impl Into<String>,
    fill_color: &'a str,
    ink_color: &'a str,
    rim_glow_color: &'a str,
    label_text: &'a str,
    label_x: f64,
    label_y: f64,
    label_rot_deg: f64,
    label_font_size: usize,
    spread_origin: (f64, f64),
    spread_max_r: f64,
) -> Svgr<'a> {
    if f < start_f {
        return Svgr::empty();
    }
    let path_d = path_d.into();
    let spread_p = ease_out_cubic(clamp01((f - start_f) / timing::ORGANIC_SPREAD_FRAMES));
    let spread_r = (spread_max_r * spread_p).max(1.0);
    let safe_id: String = id.chars().filter(char::is_ascii_alphanumeric).take(18).collect();
    let mask_id = format!("tonal-spread-{safe_id}");
    let clip_id = format!("tonal-clip-{safe_id}");
    let lbl = render_tonal_infill_label(
        f,
        start_f + 4.0,
        label_text,
        label_x,
        label_y,
        label_rot_deg,
        label_font_size,
        ink_color,
        ink_color,
        0.92,
    );
    let rim_op = clamp01((f - start_f) / 6.0);

    svgr!(
        <g>
            <defs>
                <mask id={mask_id.clone()}>
                    <circle
                        cx={format!("{:.2}", spread_origin.0)}
                        cy={format!("{:.2}", spread_origin.1)}
                        r={format!("{spread_r:.2}")}
                        fill="#ffffff"
                        filter="url(#geo-organic-edge)"
                    />
                </mask>
                <clipPath id={clip_id.clone()}>
                    <path d={path_d.clone()} />
                </clipPath>
            </defs>
            // Glowing crisp white/tinted coastline perimeter
            <g opacity={format!("{rim_op:.4}")}>
                <path
                    d={path_d.clone()}
                    fill="none"
                    stroke={rim_glow_color}
                    stroke-width="10"
                    opacity="0.48"
                    filter="url(#geo-border-glow-wide)"
                />
                <path
                    d={path_d.clone()}
                    fill="none"
                    stroke="#ffffff"
                    stroke-width="2.6"
                    stroke-linejoin="round"
                />
            </g>
            // Organic fractal infill wash + polygon-clipped dark tonal typography
            <g mask={format!("url(#{mask_id})")}>
                <path d={path_d} fill={fill_color} fill-opacity="0.56" />
                <g clip-path={format!("url(#{clip_id})")}>
                    {lbl}
                </g>
            </g>
        </g>
    )
}

/// Tonal-in-fill territory label rendered in a darker saturated shade of the country fill color
/// (zero cartoon white/black outline glare), calibrated for opposing polygon pairs.
#[allow(clippy::too_many_arguments)]
pub fn render_tonal_infill_label<'a>(
    f: f64,
    start_f: f64,
    text: &'a str,
    sx: f64,
    sy: f64,
    rot_deg: f64,
    font_size: usize,
    ink_color: &'a str,
    shadow_color: &'a str,
    opacity: f64,
) -> Svgr<'a> {
    if f < start_f || opacity <= 0.01 {
        return Svgr::empty();
    }
    let p = ease_out_cubic(clamp01((f - start_f) / 8.0));
    let sc = 0.88 + 0.12 * p;
    let op = p * opacity;
    svgr!(
        <g
            opacity={format!("{op:.4}")}
            transform={format!("translate({sx:.2}, {sy:.2}) rotate({rot_deg:.2}) scale({sc:.4})")}
        >
            <text
                x="2.0"
                y="3.5"
                font-family={fonts::DISPLAY_NEOGROTESK}
                font-size={font_size}
                font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT}
                fill={shadow_color}
                opacity="0.34"
                text-anchor="middle"
                filter="url(#geo-text-shadow)"
            >
                {text}
            </text>
            <text
                x="0"
                y="0"
                font-family={fonts::DISPLAY_NEOGROTESK}
                font-size={font_size}
                font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT}
                fill={ink_color}
                text-anchor="middle"
            >
                {text}
            </text>
        </g>
    )
}

/// Earth-plane tilted headline that morphs cleanly across semantic states
/// (e.g. Emerald `"SIMPLE"` -> Crimson `"SIMPLE?"` synced to a narrative reversal).
/// When `text_after` extends `text_before` with a suffix (e.g. `"?"`), interpolates glow hues
/// smoothly in place without crossfaded double-text ghosting while popping the suffix with overshoot.
#[allow(clippy::too_many_arguments)]
pub fn render_state_color_morph_title<'a>(
    f: f64,
    start_f: f64,
    morph_f: f64,
    text_before: &'a str,
    text_after: &'a str,
    cx: f64,
    cy: f64,
    rot_deg: f64,
    font_size: usize,
    glow_before: GlowPreset,
    glow_after: GlowPreset,
) -> Svgr<'a> {
    if f < start_f {
        return Svgr::empty();
    }
    let in_p = ease_out_cubic(clamp01((f - start_f) / 12.0));
    let morph_p = ease_in_out_cubic(clamp01((f - morph_f) / timing::STATE_COLOR_MORPH_FRAMES));
    let slide_dy = (1.0 - in_p) * 32.0;

    let (bw, bm, bt) = glow_before.colors();
    let (aw, am, at) = glow_after.colors();
    let punch_scale = if f >= morph_f {
        1.0 + 0.08 * (1.0 - morph_p) * (morph_p * std::f64::consts::PI).sin()
    } else {
        1.0
    };

    if let Some(suffix) = text_after.strip_prefix(text_before)
        && !suffix.is_empty()
    {
        let cw = lerp_hex(bw, aw, morph_p);
        let cm = lerp_hex(bm, am, morph_p);
        let ct = lerp_hex(bt, at, morph_p);
        let suffix_t = clamp01((f - (morph_f + 2.0)) / 7.0);
        let suffix_sc = if suffix_t <= 0.01 {
            0.0
        } else if suffix_t < 0.55 {
            ease_out_cubic(suffix_t / 0.55) * 1.24
        } else {
            1.24 - 0.24 * ease_out_cubic((suffix_t - 0.55) / 0.45)
        };

        // Seam-locked layout: `text_before` ends exactly at `seam_x` (`text-anchor="end"`) and
        // `suffix` starts at `seam_x + gap` (`text-anchor="start"`), scaling around its left edge
        // so proportional font metrics and 1.24x overshoot pop can NEVER overlap the final glyph.
        let est_base_w = estimate_display_text_width(text_before, font_size as f64);
        let est_suffix_w = estimate_display_text_width(suffix, font_size as f64);
        let gap = font_size as f64 * 0.045;
        let suffix_span = est_suffix_w + gap;
        let slide_p = ease_out_cubic(suffix_t);
        let seam_x = est_base_w * 0.5 - 0.5 * suffix_span * slide_p;
        let suffix_x = seam_x + gap;
        let sy_mid = -(font_size as f64) * 0.34;

        let suffix_node = if suffix_sc > 0.02 {
            svgr!(
                <g transform={format!("translate({suffix_x:.2}, {sy_mid:.2}) scale({suffix_sc:.4}) translate(0, {:.2})", -sy_mid)}>
                    <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={cw.clone()} opacity="0.68" text-anchor="start" filter="url(#geo-glow-wide-fast)">{suffix}</text>
                    <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={cm.clone()} opacity="0.90" text-anchor="start" filter="url(#geo-glow-mid-fast)">{suffix}</text>
                    <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={ct.clone()} opacity="0.95" text-anchor="start" filter="url(#geo-glow-tight)">{suffix}</text>
                    <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill="#ffffff" text-anchor="start">{suffix}</text>
                </g>
            )
        } else {
            Svgr::empty()
        };

        return svgr!(
            <g opacity={format!("{in_p:.4}")} transform={format!("translate({cx:.2}, {:.2}) rotate({rot_deg:.2}) scale({punch_scale:.4})", cy + slide_dy)}>
                <g transform={format!("translate({seam_x:.2}, 0)")}>
                    <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={cw} opacity="0.68" text-anchor="end" filter="url(#geo-glow-wide-fast)">{text_before}</text>
                    <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={cm} opacity="0.90" text-anchor="end" filter="url(#geo-glow-mid-fast)">{text_before}</text>
                    <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={ct} opacity="0.95" text-anchor="end" filter="url(#geo-glow-tight)">{text_before}</text>
                    <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill="#ffffff" text-anchor="end">{text_before}</text>
                </g>
                {suffix_node}
            </g>
        );
    }

    let op_before = in_p * (1.0 - morph_p);
    let op_after = in_p * morph_p;
    svgr!(
        <g transform={format!("translate({cx:.2}, {:.2}) rotate({rot_deg:.2}) scale({punch_scale:.4})", cy + slide_dy)}>
            <g opacity={format!("{op_before:.4}")}>
                <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={bw} opacity="0.65" text-anchor="middle" filter="url(#geo-glow-wide-fast)">{text_before}</text>
                <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={bm} opacity="0.88" text-anchor="middle" filter="url(#geo-glow-mid-fast)">{text_before}</text>
                <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={bt} opacity="0.94" text-anchor="middle" filter="url(#geo-glow-tight)">{text_before}</text>
                <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill="#ffffff" text-anchor="middle">{text_before}</text>
            </g>
            <g opacity={format!("{op_after:.4}")}>
                <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={aw} opacity="0.68" text-anchor="middle" filter="url(#geo-glow-wide-fast)">{text_after}</text>
                <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={am} opacity="0.90" text-anchor="middle" filter="url(#geo-glow-mid-fast)">{text_after}</text>
                <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill={at} opacity="0.95" text-anchor="middle" filter="url(#geo-glow-tight)">{text_after}</text>
                <text x="0" y="0" font-family={fonts::DISPLAY_HEAVY} font-size={font_size} font-weight={fonts::DISPLAY_HEAVY_WEIGHT} fill="#ffffff" text-anchor="middle">{text_after}</text>
            </g>
        </g>
    )
}

/// 15-frame camera fly-through exit: exponentially scales a foreground overlay (`1.0x -> 6.5x`)
/// outward past the camera lens edge as the drone dives forward into the next scene.
pub fn render_camera_flythrough_exit(
    f: f64,
    exit_start_f: f64,
    anchor_x: f64,
    anchor_y: f64,
    content: Svgr<'_>,
) -> Svgr<'_> {
    if f < exit_start_f {
        return content;
    }
    let t = clamp01((f - exit_start_f) / timing::CAMERA_FLYTHROUGH_EXIT_FRAMES);
    if t >= 0.999 {
        return Svgr::empty();
    }
    let p = ease_in_expo(t);
    let scale = 1.0 + p * 5.5;
    let dx = (anchor_x - WIDTH as f64 * 0.5) * p * 1.35;
    let dy = (anchor_y - HEIGHT as f64 * 0.5) * p * 1.35;
    let op = (1.0 - (t - 0.65).max(0.0) / 0.35).clamp(0.0, 1.0);
    svgr!(
        <g
            opacity={format!("{op:.4}")}
            transform={format!(
                "translate({:.2}, {:.2}) scale({scale:.4}) translate({:.2}, {:.2})",
                anchor_x + dx,
                anchor_y + dy,
                -anchor_x,
                -anchor_y
            )}
        >
            {content}
        </g>
    )
}

/// Vertical dashed depth-measurement ruler for 2D geological cross-sections
/// (`945 M (3100 FT)` vs `75 M (246 FT)`).
#[allow(clippy::too_many_arguments)]
pub fn render_depth_dimension_ruler<'a>(
    f: f64,
    start_f: f64,
    x: f64,
    top_y: f64,
    bottom_y: f64,
    label_y: f64,
    metric_text: &'a str,
    imperial_text: &'a str,
) -> Svgr<'a> {
    if f < start_f || bottom_y <= top_y + 10.0 {
        return Svgr::empty();
    }
    let p = ease_out_cubic(clamp01((f - start_f) / 10.0));
    let cur_bottom = top_y + (bottom_y - top_y) * p;
    let txt_op = ease_out_cubic(clamp01((f - (start_f + 3.0)) / 7.0));
    svgr!(
        <g>
            <line
                x1={format!("{x:.2}")}
                y1={format!("{top_y:.2}")}
                x2={format!("{x:.2}")}
                y2={format!("{cur_bottom:.2}")}
                stroke="#ffffff"
                stroke-width="2.6"
                stroke-dasharray="7 7"
                opacity={format!("{:.4}", 0.90 * p)}
            />
            <g opacity={format!("{txt_op:.4}")}>
                <text x={format!("{x:.2}")} y={format!("{label_y:.2}")} font-family={fonts::STAT_IMPACT} font-size="46" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#06121b" opacity="0.78" text-anchor="middle" filter="url(#geo-text-shadow)">{metric_text}</text>
                <text x={format!("{x:.2}")} y={format!("{:.2}", label_y - 2.0)} font-family={fonts::STAT_IMPACT} font-size="46" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#ffffff" text-anchor="middle">{metric_text}</text>
                <text x={format!("{x:.2}")} y={format!("{:.2}", label_y + 38.0)} font-family={fonts::STAT_IMPACT} font-size="30" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#06121b" opacity="0.70" text-anchor="middle" filter="url(#geo-text-shadow)">{imperial_text}</text>
                <text x={format!("{x:.2}")} y={format!("{:.2}", label_y + 36.0)} font-family={fonts::STAT_IMPACT} font-size="30" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#e8f2fa" text-anchor="middle">{imperial_text}</text>
            </g>
        </g>
    )
}

/// 2D side-profile cross-section cutaway frame matching the editorial Strait of Gibraltar
/// diagram: warm daylight sky (`#FBFBF7`) with golden radial sun, 3 wavy translucent sea strata,
/// organic pebble bedrock pattern, amber uppercase region headers, and optional vertical
/// comparison bar (`#E6B800`).
#[allow(clippy::too_many_arguments)]
pub fn render_cross_section_frame<'a>(
    waterline_y: f64,
    seabed_y: f64,
    split_x: Option<f64>,
    left_label: &'a str,
    right_label: &'a str,
    children: Svgr<'a>,
) -> Svgr<'a> {
    let sky_h = waterline_y.max(0.0);
    let sea_h = (seabed_y - waterline_y).max(0.0);
    let rock_h = (HEIGHT as f64 - seabed_y).max(0.0);

    let wave1_d = format!(
        "M -20,{wy:.1} Q 260,{w1:.1} 540,{w2:.1} T 1100,{wy:.1} L 1100,{sb:.1} L -20,{sb:.1} Z",
        wy = waterline_y + 8.0,
        w1 = waterline_y - 18.0,
        w2 = waterline_y + 14.0,
        sb = seabed_y + 20.0
    );
    let wave2_d = format!(
        "M -20,{wy:.1} Q 280,{w1:.1} 560,{w2:.1} T 1100,{wy:.1} L 1100,{sb:.1} L -20,{sb:.1} Z",
        wy = waterline_y + sea_h * 0.16,
        w1 = waterline_y + sea_h * 0.24,
        w2 = waterline_y + sea_h * 0.12,
        sb = seabed_y + 20.0
    );
    let wave3_d = format!(
        "M -20,{wy:.1} Q 300,{w1:.1} 620,{w2:.1} T 1100,{wy:.1} L 1100,{sb:.1} L -20,{sb:.1} Z",
        wy = waterline_y + sea_h * 0.44,
        w1 = waterline_y + sea_h * 0.36,
        w2 = waterline_y + sea_h * 0.50,
        sb = seabed_y + 20.0
    );

    let (left_x, right_x) = match split_x {
        Some(sx) => (sx * 0.48, sx + (WIDTH as f64 - sx) * 0.52),
        None => (240.0, 840.0),
    };
    let header_y = 355.0;

    let split_bar = if let Some(sx) = split_x {
        svgr!(
            <line
                x1={format!("{sx:.2}")}
                y1="0"
                x2={format!("{sx:.2}")}
                y2={HEIGHT}
                stroke="#e6b800"
                stroke-width="11"
            />
        )
    } else {
        Svgr::empty()
    };

    svgr!(
        <g>
            // Warm daylight sky + radial golden top-left sun
            <rect x="0" y="0" width={WIDTH} height={format!("{:.2}", sky_h + 40.0)} fill="#fbfbf7" />
            <circle cx="90" cy="210" r="240" fill="url(#geo-cutaway-sun)" />

            // 3 wavy ocean depth strata
            <path d={wave1_d} fill="#619dc0" />
            <path d={wave2_d} fill="#1e5b80" />
            <path d={wave3_d} fill="#0d314a" />

            // Organic pebble bedrock stratum
            <rect x="0" y={format!("{seabed_y:.2}")} width={WIDTH} height={format!("{rock_h:.2}")} fill="url(#geo-bedrock-pebbles)" />

            // Cliffs, bridges, tunnels, landmarks & depth rulers supplied by scene
            {children}

            {split_bar}

            // Editorial warm-amber regional headers matching reference typography
            <text x={format!("{left_x:.2}")} y={format!("{header_y:.2}")} font-family={fonts::DISPLAY_NEOGROTESK} font-size="38" font-weight="800" fill="#e58518" text-anchor="middle">{left_label}</text>
            <text x={format!("{right_x:.2}")} y={format!("{header_y:.2}")} font-family={fonts::DISPLAY_NEOGROTESK} font-size="38" font-weight="800" fill="#e58518" text-anchor="middle">{right_label}</text>
        </g>
    )
}
