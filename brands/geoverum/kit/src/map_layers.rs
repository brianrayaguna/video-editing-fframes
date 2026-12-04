//! Web Mercator projection, animated arrow/lasso/leader callouts, province cascade, and 9-frame continuity wipe helpers.

use crate::camera::{clamp01, ease_continuity_wipe, ease_out_cubic};
use crate::glow::GlowPreset;
use crate::tokens::{HEIGHT, WIDTH, colors, fonts, timing};
use fframes::{Svgr, svgr};

/// Pure Web Mercator (EPSG:3857) projection bounded to a raster/vector tile canvas.
#[derive(Debug, Clone, Copy)]
pub struct MercatorBounds {
    pub lon_min: f64,
    pub lon_max: f64,
    pub lat_min: f64,
    pub lat_max: f64,
    pub map_width: f64,
}

impl MercatorBounds {
    #[inline]
    pub fn merc_y(lat_deg: f64) -> f64 {
        let lat_r = lat_deg.clamp(-85.0, 85.0).to_radians();
        (std::f64::consts::FRAC_PI_4 + lat_r * 0.5).tan().ln()
    }

    pub fn map_height(&self) -> f64 {
        let lon_span = (self.lon_max - self.lon_min).to_radians();
        let my_span = Self::merc_y(self.lat_max) - Self::merc_y(self.lat_min);
        (self.map_width * (my_span / lon_span)).round()
    }

    pub fn lonlat_to_px(&self, lon: f64, lat: f64) -> (f64, f64) {
        let my_min = Self::merc_y(self.lat_min);
        let my_max = Self::merc_y(self.lat_max);
        let x = (lon - self.lon_min) / (self.lon_max - self.lon_min) * self.map_width;
        let y = (my_max - Self::merc_y(lat)) / (my_max - my_min) * self.map_height();
        (x, y)
    }
}

/// Direction for Geoverum's 9-frame white-bar continuity wipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WipeDirection {
    /// Sweeps right-to-left (`1080 -> 0`, e.g., Holland flood & HRE transitions).
    RightToLeft,
    /// Sweeps left-to-right (`0 -> 1080`, e.g., UAE blueprint scale comparison exit).
    LeftToRight,
}

/// Compute bi-directional continuity wipe divider X coordinate at `frame_1idx`.
pub fn continuity_wipe_x_dir(frame_1idx: f64, start_f: f64, dir: WipeDirection) -> f64 {
    let p = ease_continuity_wipe((frame_1idx - start_f) / timing::CONTINUITY_WIPE_FRAMES);
    match dir {
        WipeDirection::RightToLeft => WIDTH as f64 * (1.0 - p),
        WipeDirection::LeftToRight => WIDTH as f64 * p,
    }
}

/// Compute right-to-left continuity wipe divider X coordinate at `frame_1idx`
/// using the calibrated late-peaking 9-frame curve (peak velocity around u ≈ 0.72).
pub fn continuity_wipe_x(frame_1idx: f64, start_f: f64) -> f64 {
    continuity_wipe_x_dir(frame_1idx, start_f, WipeDirection::RightToLeft)
}

/// Render the calibrated 18px pure-white vertical divider bar during a bi-directional 9-frame wipe.
pub fn render_wipe_divider_dir<'a>(
    frame_1idx: f64,
    start_f: f64,
    dir: WipeDirection,
) -> Svgr<'a> {
    if frame_1idx < start_f || frame_1idx > start_f + timing::CONTINUITY_WIPE_FRAMES + 0.3 {
        return Svgr::empty();
    }
    let x = continuity_wipe_x_dir(frame_1idx, start_f, dir);
    let half_w = timing::CONTINUITY_WIPE_BAR_WIDTH_PX * 0.5;
    svgr!(<rect x={x - half_w} y="0" width={timing::CONTINUITY_WIPE_BAR_WIDTH_PX} height={HEIGHT} fill="#ffffff" />)
}

/// Render the calibrated 18px pure-white vertical divider bar during a right-to-left continuity wipe.
pub fn render_wipe_divider<'a>(frame_1idx: f64, start_f: f64) -> Svgr<'a> {
    render_wipe_divider_dir(frame_1idx, start_f, WipeDirection::RightToLeft)
}

/// Normalized sea-ice crystallization progress (`0.0..=1.0` over 20 frames, Diomede winter freeze).
pub fn eval_winter_freeze_progress(frame_1idx: f64, start_f: f64) -> f64 {
    ease_out_cubic((frame_1idx - start_f) / timing::WINTER_FREEZE_FRAMES)
}

/// Alternating police siren strobe color and opacity (`10 frames` red / `10 frames` blue, 1.5 Hz cycle).
/// Returns `(is_red, alpha)` where `alpha` pulses smoothly (`0.0..=0.42`).
pub fn eval_police_siren_phase(frame_1idx: f64, start_f: f64) -> (bool, f64) {
    if frame_1idx < start_f {
        return (true, 0.0);
    }
    let local = frame_1idx - start_f;
    let half = timing::POLICE_SIREN_HALF_CYCLE_FRAMES;
    let cycle_idx = (local / half).floor() as usize;
    let within = (local % half) / half;
    let pulse = (within * std::f64::consts::PI).sin();
    (cycle_idx.is_multiple_of(2), 0.42 * pulse)
}

/// Specular 6-frame lens-flare flash intensity (`0.0 -> 1.0 -> 0.0`) for transitions to real aerial photos.
pub fn eval_lens_flare_alpha(frame_1idx: f64, start_f: f64) -> f64 {
    let local = frame_1idx - start_f;
    if local <= 0.0 || local >= timing::LENS_FLARE_FLASH_FRAMES {
        return 0.0;
    }
    let t = local / timing::LENS_FLARE_FLASH_FRAMES;
    (t * std::f64::consts::PI).sin()
}

/// Render Geoverum's compact yellow-outlined population counter micro-badge (`👤 54`, `👤 1,191`)
/// anchored cleanly above a map pin stem (`Angle Inlet`, `Point Roberts`, `Diomede`).
#[allow(clippy::too_many_arguments)]
pub fn render_population_counter_badge<'a>(
    cx: f64,
    cy: f64,
    count_text: &'a str,
    width: f64,
    opacity: f64,
) -> Svgr<'a> {
    if opacity <= 0.01 {
        return Svgr::empty();
    }
    let h = 44.0;
    let x = cx - width * 0.5;
    let y = cy - h * 0.5;
    let icon_cx = x + 22.0;
    let text_x = x + 38.0;
    let text_y = cy + 11.0;

    svgr!(
        <g opacity={opacity}>
            <rect
                x={x}
                y={y}
                width={width}
                height={h}
                rx="4"
                fill="#121614"
                fill-opacity="0.76"
                stroke={colors::EMPHASIS_YELLOW}
                stroke-width="1.6"
            />
            <circle cx={icon_cx} cy={cy - 6.0} r="5.2" fill={colors::EMPHASIS_YELLOW} />
            <path
                d={format!("M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} Z", icon_cx - 8.5, cy + 11.5, icon_cx - 8.5, cy + 1.5, icon_cx + 8.5, cy + 1.5, icon_cx + 8.5, cy + 11.5)}
                fill={colors::EMPHASIS_YELLOW}
            />
            <text
                x={text_x}
                y={text_y}
                font-family={fonts::DISPLAY_NEOGROTESK}
                font-size="30"
                font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT}
                fill={colors::EMPHASIS_YELLOW}
            >
                {count_text}
            </text>
        </g>
    )
}

/// Compute normalized highlight progress `0.0..=1.0` for province/sub-region `idx` in a rapid
/// multi-province cascade wave (calibrated at 1.7 frames/province, 4-frame cubic settle).
pub fn eval_province_cascade_progress(frame_1idx: f64, start_f: f64, idx: usize) -> f64 {
    let local = frame_1idx - (start_f + idx as f64 * timing::PROVINCE_CASCADE_STEP_FRAMES);
    ease_out_cubic(local / 4.0)
}

/// Compute radial radius for an organic fractal/ink-bleed territory spread clip mask.
/// Apply inside a `<mask>` alongside `filter="url(#geo-organic-edge)"` to reproduce organic
/// contour expansion without flat opacity fades.
pub fn eval_organic_spread_radius(
    frame_1idx: f64,
    start_f: f64,
    dur_f: f64,
    max_radius_px: f64,
) -> f64 {
    let p = ease_out_cubic((frame_1idx - start_f) / dur_f.max(1.0));
    max_radius_px * p
}

/// Render a hand-drawn white oval lasso around a sub-region with calibrated 12-frame draw-in
/// and optional 12-frame reverse retraction.
#[allow(clippy::too_many_arguments)]
pub fn render_oval_lasso<'a>(
    frame_1idx: f64,
    draw_start_f: f64,
    retract_start_f: Option<f64>,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    rot_deg: f64,
    stroke_width: f64,
) -> Svgr<'a> {
    if frame_1idx < draw_start_f {
        return Svgr::empty();
    }
    // Ramanujan perimeter approximation for ellipse dasharray
    let h = ((rx - ry) / (rx + ry).max(1e-6)).powi(2);
    let perim = std::f64::consts::PI * (rx + ry) * (1.0 + (3.0 * h) / (10.0 + (4.0 - 3.0 * h).sqrt()));

    let draw_p = ease_out_cubic((frame_1idx - draw_start_f) / timing::OVAL_LASSO_FRAMES);
    let retract_p = retract_start_f
        .map(|rf| ease_out_cubic((frame_1idx - rf) / timing::OVAL_LASSO_FRAMES))
        .unwrap_or(0.0);
    let visible = clamp01(draw_p - retract_p);
    if visible <= 0.005 {
        return Svgr::empty();
    }
    let dash_offset = perim * (1.0 - visible);
    let tf = format!("rotate({rot_deg:.2} {cx:.2} {cy:.2})");

    svgr!(
        <ellipse
            cx={cx}
            cy={cy}
            rx={rx}
            ry={ry}
            fill="none"
            stroke="#ffffff"
            stroke-width={stroke_width}
            stroke-linecap="round"
            stroke-dasharray={format!("{perim:.1}")}
            stroke-dashoffset={format!("{dash_offset:.1}")}
            transform={tf}
        />
    )
}

/// Render a calibrated 5-frame bent 45° leader line + glowing neo-grotesque label
/// (e.g. `"Below Sea Level"` anchored to a coastal basin).
#[allow(clippy::too_many_arguments)]
pub fn render_bent_leader_callout<'a>(
    frame_1idx: f64,
    start_f: f64,
    anchor_x: f64,
    anchor_y: f64,
    elbow_x: f64,
    elbow_y: f64,
    end_x: f64,
    label: &'a str,
    font_size: usize,
    glow: GlowPreset,
) -> Svgr<'a> {
    if frame_1idx < start_f {
        return Svgr::empty();
    }
    let p = ease_out_cubic((frame_1idx - start_f) / timing::BENT_LEADER_FRAMES);
    if p <= 0.01 {
        return Svgr::empty();
    }
    let seg1 = ((elbow_x - anchor_x).hypot(elbow_y - anchor_y)).max(1.0);
    let seg2 = (end_x - elbow_x).abs().max(1.0);
    let total_len = seg1 + seg2;
    let dash_offset = total_len * (1.0 - p);
    let path_d = format!("M {anchor_x:.2} {anchor_y:.2} L {elbow_x:.2} {elbow_y:.2} L {end_x:.2} {elbow_y:.2}");
    let label_x = (elbow_x + end_x) * 0.5;
    let label_y = elbow_y - 10.0;
    let (_, c_mid, c_tight) = glow.colors();

    svgr!(
        <g opacity={p}>
            <path
                d={path_d}
                fill="none"
                stroke="#ffffff"
                stroke-width="2.5"
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-dasharray={format!("{total_len:.1}")}
                stroke-dashoffset={format!("{dash_offset:.1}")}
            />
            <text
                x={label_x}
                y={label_y}
                font-family={fonts::DISPLAY_NEOGROTESK}
                font-size={font_size}
                font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT}
                fill={c_mid}
                opacity="0.86"
                text-anchor="middle"
                filter="url(#geo-glow-mid)"
            >
                {label}
            </text>
            <text
                x={label_x}
                y={label_y}
                font-family={fonts::DISPLAY_NEOGROTESK}
                font-size={font_size}
                font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT}
                fill={c_tight}
                opacity="0.92"
                text-anchor="middle"
                filter="url(#geo-glow-tight)"
            >
                {label}
            </text>
            <text
                x={label_x}
                y={label_y}
                font-family={fonts::DISPLAY_NEOGROTESK}
                font-size={font_size}
                font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT}
                fill={colors::TEXT_HERO}
                text-anchor="middle"
            >
                {label}
            </text>
        </g>
    )
}

/// Render a hand-drawn curved white arrow with calibrated 13-frame shaft draw-in & 4-frame V-head pop.
#[allow(clippy::too_many_arguments)]
pub fn render_curved_arrow<'a>(
    frame_1idx: f64,
    start_f: f64,
    shaft_path: &'a str,
    head_path: &'a str,
    approx_len: f64,
    stroke_width: f64,
) -> Svgr<'a> {
    let shaft_p = ease_out_cubic((frame_1idx - start_f) / timing::ARROW_SHAFT_FRAMES);
    if shaft_p <= 0.01 {
        return Svgr::empty();
    }
    let head_p = ease_out_cubic((frame_1idx - (start_f + timing::ARROW_SHAFT_FRAMES - 1.0)) / timing::ARROW_HEAD_FRAMES);
    let dash_offset = approx_len * (1.0 - shaft_p);

    svgr!(
        <g>
            <path
                d={shaft_path}
                fill="none"
                stroke="#ffffff"
                stroke-width={stroke_width}
                stroke-linecap="round"
                stroke-dasharray={format!("{approx_len:.1}")}
                stroke-dashoffset={format!("{dash_offset:.1}")}
            />
            <g opacity={head_p}>
                <path
                    d={head_path}
                    fill="none"
                    stroke="#ffffff"
                    stroke-width={stroke_width}
                    stroke-linecap="round"
                    stroke-linejoin="round"
                />
            </g>
        </g>
    )
}
