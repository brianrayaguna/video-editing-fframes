//! Geoverum Show Package quantitative and graphic interventions: glowing point-to-point distance
//! beams, meridian span arcs, dual-unit dimension brackets, denial/blocked X badges, vertical white
//! era-wipe bars, mercury thermometer gauges, and bordered impact stamps.

use fframes::Svgr;
use fframes_studio_kit::motion::stamp_slam_state;

use crate::svg::{transform_trs, transform_ts, visible_opacity, visible_scaled_opacity};
use crate::theme::{
    ACCENT_YELLOW, CYAN_GLOW, DISPLAY_FONT, OUTLINE_DARK, STAMP_FONT, STAMP_RED,
};

/// Configuration for [`distance_beam_callout`], unifying Geoverum's point-to-point distance arrows
/// (glowing cyan beam `2,440 km`, dual-side white double-arrow `745 mi / 1200 km`, yellow span line).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistanceBeamSpec<'a> {
    pub id_suffix: &'a str,
    pub start: (f32, f32),
    pub end: (f32, f32),
    pub primary_label: &'a str,
    pub secondary_label: Option<&'a str>,
    pub beam_hex: &'a str,
    pub label_hex: &'a str,
    pub start_node_hex: Option<&'a str>,
    pub end_node_hex: Option<&'a str>,
    pub double_headed: bool,
    pub stroke_width: f32,
    pub font_size: f32,
    /// Animated draw-on progress `0.0..=1.0`.
    pub progress: f32,
    pub opacity: f32,
}

impl<'a> DistanceBeamSpec<'a> {
    pub const fn new(
        id_suffix: &'a str,
        start: (f32, f32),
        end: (f32, f32),
        primary_label: &'a str,
    ) -> Self {
        Self {
            id_suffix,
            start,
            end,
            primary_label,
            secondary_label: None,
            beam_hex: CYAN_GLOW,
            label_hex: "#FFFFFF",
            start_node_hex: Some(CYAN_GLOW),
            end_node_hex: Some("#FF4858"),
            double_headed: false,
            stroke_width: 11.0,
            font_size: 56.0,
            progress: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders an animated glowing point-to-point distance beam or double-headed measurement arrow with
/// glowing anchor nodes and parallel rotated primary/secondary metric labels.
pub fn distance_beam_callout(spec: &DistanceBeamSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    let p = spec.progress.clamp(0.0, 1.0);
    if p <= 0.01 {
        return Svgr::empty();
    }
    let (x0, y0) = spec.start;
    let (x1, y1) = spec.end;
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;

    let cur_x = x0 + dx * p;
    let cur_y = y0 + dy * p;
    let head_len = (spec.stroke_width * 2.4).clamp(20.0, 40.0);
    let head_w = head_len * 0.72;
    let shaft_end_x = cur_x - ux * (head_len * 0.72).min(len * p * 0.4);
    let shaft_end_y = cur_y - uy * (head_len * 0.72).min(len * p * 0.4);
    let shaft_start_x = if spec.double_headed {
        x0 + ux * (head_len * 0.72).min(len * p * 0.4)
    } else {
        x0
    };
    let shaft_start_y = if spec.double_headed {
        y0 + uy * (head_len * 0.72).min(len * p * 0.4)
    } else {
        y0
    };

    let head_pts = |tip_x: f32, tip_y: f32, dir_x: f32, dir_y: f32| {
        let bx = tip_x - dir_x * head_len;
        let by = tip_y - dir_y * head_len;
        format!(
            "{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
            tip_x,
            tip_y,
            bx + px * head_w,
            by + py * head_w,
            bx - px * head_w,
            by - py * head_w
        )
    };
    let end_head = head_pts(cur_x, cur_y, ux, uy);
    let start_head = spec.double_headed.then(|| {
        let pts = head_pts(x0, y0, -ux, -uy);
        let bh = spec.beam_hex.to_owned();
        fframes::svgr!(<polygon points={pts} fill={bh} />)
    });

    let glow_id = format!("gv-db-gl-{}", spec.id_suffix);
    let glow_url = format!("url(#{glow_id})");
    let beam_col = spec.beam_hex.to_owned();

    let node_glow = |pos: (f32, f32), hex: &str| {
        let h = hex.to_owned();
        fframes::svgr!(
            <g>
                <circle cx={pos.0} cy={pos.1} r="18" fill={h.clone()} filter={glow_url.clone()} opacity="0.92" />
                <circle cx={pos.0} cy={pos.1} r="6.5" fill="#FFFFFF" stroke={h} stroke-width="2.5" />
            </g>
        )
    };
    let start_dot = spec.start_node_hex.map(|hex| node_glow(spec.start, hex));
    let end_dot = (p > 0.92)
        .then(|| spec.end_node_hex.map(|hex| node_glow(spec.end, hex)))
        .flatten();

    // Compute readable rotation along the shaft (-90..90 deg so text is never upside down).
    let mut angle_deg = dy.atan2(dx).to_degrees();
    if angle_deg > 90.0 {
        angle_deg -= 180.0;
    } else if angle_deg < -90.0 {
        angle_deg += 180.0;
    }
    let mx = f32::midpoint(x0, x1);
    let my = f32::midpoint(y0, y1);
    let label_op = ((p - 0.35) / 0.35).clamp(0.0, 1.0);
    let offset = spec.stroke_width * 0.6 + spec.font_size * 0.72;
    let p_lbl = spec.primary_label.trim();
    let s_lbl = spec.secondary_label.map(str::trim).filter(|s| !s.is_empty());

    let make_side_label = |txt: &str, sign: f32| {
        let lx = mx + px * offset * sign;
        let ly = my + py * offset * sign;
        let ltf = format!("translate({lx:.1} {ly:.1}) rotate({angle_deg:.2})");
        let lcol = spec.label_hex.to_owned();
        let s1 = txt.to_owned();
        let s2 = txt.to_owned();
        let sw = (spec.font_size * 0.045).clamp(1.6, 3.0);
        fframes::svgr!(
            <g transform={ltf} opacity={label_op}>
                <text
                    x="0"
                    y={spec.font_size * 0.34 + 3.0}
                    text-anchor="middle"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="900"
                    fill="#000000"
                    fill-opacity="0.58"
                >
                    {s1}
                </text>
                <text
                    x="0"
                    y={spec.font_size * 0.34}
                    text-anchor="middle"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="900"
                    fill={lcol}
                    stroke={OUTLINE_DARK}
                    stroke-opacity="0.78"
                    stroke-width={sw}
                    stroke-linejoin="round"
                    paint-order="stroke"
                >
                    {s2}
                </text>
            </g>
        )
    };
    let prim_node = (label_op > 0.01 && !p_lbl.is_empty()).then(|| make_side_label(p_lbl, 1.0));
    let sec_node = (label_op > 0.01)
        .then(|| s_lbl.map(|s| make_side_label(s, -1.0)))
        .flatten();

    let min_x = x0.min(x1) - 80.0;
    let min_y = y0.min(y1) - 80.0;
    let filt_w = (x0 - x1).abs() + 160.0;
    let filt_h = (y0 - y1).abs() + 160.0;

    fframes::svgr!(
        <g opacity={op}>
            <defs>
                <filter id={glow_id} filterUnits="userSpaceOnUse" x={min_x} y={min_y} width={filt_w} height={filt_h}>
                    <feGaussianBlur stdDeviation="9" />
                </filter>
            </defs>
            <line
                x1={shaft_start_x}
                y1={shaft_start_y}
                x2={shaft_end_x}
                y2={shaft_end_y}
                stroke={beam_col.clone()}
                stroke-width={spec.stroke_width * 1.9}
                stroke-linecap="round"
                filter={glow_url.clone()}
                opacity="0.55"
            />
            <line
                x1={shaft_start_x}
                y1={shaft_start_y}
                x2={shaft_end_x}
                y2={shaft_end_y}
                stroke={beam_col.clone()}
                stroke-width={spec.stroke_width}
                stroke-linecap="round"
            />
            <polygon points={end_head} fill={beam_col} />
            {start_head}
            {start_dot}
            {end_dot}
            {prim_node}
            {sec_node}
        </g>
    )
}

/// Configuration for [`denial_x_badge`], rendering Geoverum's glowing crimson refusal/blocked `X`
/// marker over blocked corridors or denied routes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DenialBadgeSpec<'a> {
    pub id_suffix: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub radius: f32,
    pub with_ring: bool,
    pub glow_hex: &'a str,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> DenialBadgeSpec<'a> {
    pub const fn new(id_suffix: &'a str, cx: f32, cy: f32) -> Self {
        Self {
            id_suffix,
            cx,
            cy,
            radius: 38.0,
            with_ring: true,
            glow_hex: STAMP_RED,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a high-contrast white `X` backed by an atmospheric crimson glow and optional thin ring.
pub fn denial_x_badge(spec: &DenialBadgeSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    let r = spec.radius.max(12.0);
    let arm = r * 0.44;
    let sw = (r * 0.24).clamp(4.0, 14.0);
    let tf = transform_ts(spec.cx, spec.cy, spec.scale);
    let gid = format!("gv-dx-gl-{}", spec.id_suffix);
    let gurl = format!("url(#{gid})");
    let gcol = spec.glow_hex.to_owned();
    let ring_node = spec.with_ring.then(|| {
        fframes::svgr!(
            <circle
                cx="0"
                cy="0"
                r={r}
                fill={gcol.clone()}
                fill-opacity="0.88"
                stroke="#FFFFFF"
                stroke-width="2.5"
            />
        )
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>
                <filter id={gid} x="-120%" y="-120%" width="340%" height="340%">
                    <feGaussianBlur stdDeviation="16" />
                </filter>
            </defs>
            <circle cx="0" cy="0" r={r * 1.45} fill={gcol} filter={gurl} opacity="0.85" />
            {ring_node}
            <line x1={-arm} y1={-arm} x2={arm} y2={arm} stroke="#FFFFFF" stroke-width={sw} stroke-linecap="round" />
            <line x1={arm} y1={-arm} x2={-arm} y2={arm} stroke="#FFFFFF" stroke-width={sw} stroke-linecap="round" />
        </g>
    )
}

/// Renders Geoverum's 8-frame pure-white vertical era-wipe bar (`x` in canvas pixels).
pub fn vertical_wipe_bar(x: f32, height: f32, bar_width: f32, opacity: f32) -> Svgr<'static> {
    let Some(op) = visible_opacity(opacity) else {
        return Svgr::empty();
    };
    let w = bar_width.max(4.0);
    fframes::svgr!(
        <g opacity={op}>
            <rect x={x - w * 0.5 - 3.0} y="0" width={w + 6.0} height={height} fill="#000000" fill-opacity="0.22" />
            <rect x={x - w * 0.5} y="0" width={w} height={height} fill="#FFFFFF" />
        </g>
    )
}

/// Configuration for [`dimension_bracket_odometer`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DimensionBracketSpec<'a> {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub bracket_y: f32,
    pub primary_num: &'a str,
    pub primary_unit: &'a str,
    pub secondary_paren: Option<&'a str>,
    pub primary_font_size: f32,
    pub accent_hex: &'a str,
    pub opacity: f32,
}

impl<'a> DimensionBracketSpec<'a> {
    pub const fn new(
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        bracket_y: f32,
        primary_num: &'a str,
        primary_unit: &'a str,
    ) -> Self {
        Self {
            x0,
            y0,
            x1,
            y1,
            bracket_y,
            primary_num,
            primary_unit,
            secondary_paren: None,
            primary_font_size: 64.0,
            accent_hex: ACCENT_YELLOW,
            opacity: 1.0,
        }
    }
}

fn bracket_frame_pass(
    spec: &DimensionBracketSpec<'_>,
    tick: f32,
    stroke: &'static str,
    stroke_opacity: f32,
    stroke_width: f32,
) -> Svgr<'static> {
    fframes::svgr!(
        <g stroke={stroke} stroke-opacity={stroke_opacity} stroke-width={stroke_width} stroke-linecap="round">
            <line x1={spec.x0} y1={spec.y0} x2={spec.x0} y2={spec.bracket_y - tick} />
            <line x1={spec.x1} y1={spec.y1} x2={spec.x1} y2={spec.bracket_y - tick} />
            <line x1={spec.x0 - tick} y1={spec.bracket_y} x2={spec.x1 + tick} y2={spec.bracket_y} />
        </g>
    )
}

/// Renders an architectural span bracket pairing an accented primary metric readout with an
/// optional parenthetical secondary unit below the bar.
pub fn dimension_bracket_odometer(spec: &DimensionBracketSpec<'_>) -> Svgr<'static> {
    let num_trimmed = spec.primary_num.trim();
    let unit_trimmed = spec.primary_unit.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if num_trimmed.is_empty() && unit_trimmed.is_empty() {
        return Svgr::empty();
    }
    let cx = f32::midpoint(spec.x0, spec.x1);
    let tick = 10.0_f32;
    let sw = (spec.primary_font_size * 0.048).clamp(1.8, 3.6);
    let num_span = (!num_trimmed.is_empty()).then(|| {
        let m_num = num_trimmed.to_owned();
        let accent = spec.accent_hex.to_owned();
        fframes::svgr!(<tspan fill={accent}>{m_num}</tspan>)
    });
    let m_unit = if unit_trimmed.is_empty() {
        String::new()
    } else if num_trimmed.is_empty() {
        unit_trimmed.to_owned()
    } else {
        format!(" {unit_trimmed}")
    };
    let sec_size = spec.primary_font_size * 0.72;
    let sec_sw = (sec_size * 0.048).clamp(1.6, 3.0);
    let sec_node = spec
        .secondary_paren
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|sec| {
            let sec_str = sec.to_owned();
            fframes::svgr!(
                <text
                    x={cx}
                    y={spec.bracket_y + sec_size * 1.18}
                    text-anchor="middle"
                    font-family={DISPLAY_FONT}
                    font-size={sec_size}
                    font-weight="900"
                    fill="#FFFFFF"
                    stroke={OUTLINE_DARK}
                    stroke-opacity="0.80"
                    stroke-width={sec_sw}
                    stroke-linejoin="round"
                    paint-order="stroke"
                >
                    {sec_str}
                </text>
            )
        });
    let shadow_pass = bracket_frame_pass(spec, tick, OUTLINE_DARK, 0.50, 4.6);
    let fg_pass = bracket_frame_pass(spec, tick, "#FFFFFF", 0.94, 2.2);

    fframes::svgr!(
        <g opacity={op}>
            {shadow_pass}
            {fg_pass}
            <text
                x={cx}
                y={spec.bracket_y - 14.0}
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={spec.primary_font_size}
                font-weight="900"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-opacity="0.82"
                stroke-width={sw}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {num_span}
                {m_unit}
            </text>
            {sec_node}
        </g>
    )
}

/// Configuration for [`mercury_thermometer_callout`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermometerCalloutSpec<'a> {
    pub cx: f32,
    pub cy: f32,
    pub scale: f32,
    pub fill_ratio: f32,
    pub mercury_hex: &'a str,
    pub label_text: &'a str,
    pub opacity: f32,
}

impl<'a> ThermometerCalloutSpec<'a> {
    pub const fn new(
        cx: f32,
        cy: f32,
        fill_ratio: f32,
        mercury_hex: &'a str,
        label_text: &'a str,
    ) -> Self {
        Self {
            cx,
            cy,
            scale: 1.0,
            fill_ratio,
            mercury_hex,
            label_text,
            opacity: 1.0,
        }
    }
}

/// Renders a crisp flat-3D white-bordered mercury thermometer gauge with live semantic fill and
/// drop-shadowed readout label.
pub fn mercury_thermometer_callout(spec: &ThermometerCalloutSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    let fr = spec.fill_ratio.clamp(0.06, 1.0);
    let tube_top = -98.0_f32;
    let tube_bot = 8.0_f32;
    let fill_h = (tube_bot - tube_top) * fr;
    let fill_y = tube_bot - fill_h;
    let mcol = spec.mercury_hex.to_owned();
    let trimmed = spec.label_text.trim();
    let label_nodes = (!trimmed.is_empty()).then(|| {
        let lbl_s = trimmed.to_owned();
        let lbl_m = trimmed.to_owned();
        fframes::svgr!(
            <g>
                <text
                    x="24"
                    y="-54"
                    text-anchor="start"
                    font-family={DISPLAY_FONT}
                    font-size="40"
                    font-weight="900"
                    fill="#000000"
                    fill-opacity="0.62"
                    transform="translate(2 3)"
                >
                    {lbl_s}
                </text>
                <text
                    x="24"
                    y="-54"
                    text-anchor="start"
                    font-family={DISPLAY_FONT}
                    font-size="40"
                    font-weight="900"
                    fill="#FFFFFF"
                >
                    {lbl_m}
                </text>
            </g>
        )
    });
    let tf = transform_ts(spec.cx, spec.cy, spec.scale);

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <g transform="translate(4 6)" opacity="0.42">
                <rect x="-12" y="-106" width="24" height="122" rx="12" fill="#000000" />
                <circle cx="0" cy="20" r="24" fill="#000000" />
            </g>
            <rect x="-12" y="-106" width="24" height="122" rx="12" fill="#F2F6FA" stroke="#FFFFFF" stroke-width="3.5" />
            <circle cx="0" cy="20" r="24" fill="#F2F6FA" stroke="#FFFFFF" stroke-width="3.5" />
            <rect x="-7" y="-100" width="14" height="110" rx="7" fill="#D5DFE8" />
            <rect x="-7" y={fill_y} width="14" height={fill_h + 10.0} rx="6" fill={mcol.clone()} />
            <circle cx="0" cy="20" r="18.5" fill={mcol} />
            <circle cx="-6" cy="14" r="5" fill="#FFFFFF" fill-opacity="0.34" />
            <g stroke="#2C3A48" stroke-opacity="0.45" stroke-width="2.0" stroke-linecap="round">
                <line x1="2" y1="-84" x2="8" y2="-84" />
                <line x1="2" y1="-64" x2="8" y2="-64" />
                <line x1="2" y1="-44" x2="8" y2="-44" />
                <line x1="2" y1="-24" x2="8" y2="-24" />
            </g>
            {label_nodes}
        </g>
    )
}

/// Configuration for [`impact_stamp`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImpactStampSpec<'a> {
    pub label: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub width: f32,
    pub height: f32,
    pub rot_deg: f32,
    pub t_s: f32,
    pub start_s: f32,
    pub fade_out_start_s: Option<f32>,
    pub fade_out_dur_s: f32,
    pub font_family: &'a str,
    pub ink_hex: &'a str,
}

impl<'a> ImpactStampSpec<'a> {
    pub const fn new(label: &'a str, cx: f32, cy: f32, t_s: f32, start_s: f32) -> Self {
        Self {
            label,
            cx,
            cy,
            width: 520.0,
            height: 175.0,
            rot_deg: -3.0,
            t_s,
            start_s,
            fade_out_start_s: None,
            fade_out_dur_s: 0.20,
            font_family: STAMP_FONT,
            ink_hex: STAMP_RED,
        }
    }
}

/// Renders a bold bordered impact stamp animated by `fframes_studio_kit::motion::stamp_slam_state`.
pub fn impact_stamp(spec: &ImpactStampSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.label.trim();
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let (scale, in_op, shake_px) = stamp_slam_state(spec.t_s, spec.start_s, 0.16, 2.75);
    let out_op = match spec.fade_out_start_s {
        Some(fs) if spec.t_s >= fs => {
            (1.0 - (spec.t_s - fs) / spec.fade_out_dur_s.max(1e-3)).clamp(0.0, 1.0)
        }
        _ => 1.0,
    };
    let Some(op) = visible_opacity(in_op * out_op) else {
        return Svgr::empty();
    };
    let hw = spec.width * 0.5;
    let hh = spec.height * 0.5;
    let font_sz = spec.height * 0.72;
    let ty = font_sz * 0.35;
    let transform = transform_trs(
        spec.cx + shake_px * 0.45,
        spec.cy + shake_px,
        spec.rot_deg,
        scale,
    );
    let iw = (spec.width - 22.0).max(4.0);
    let ih = (spec.height - 22.0).max(4.0);
    let ff = spec.font_family.to_owned();
    let ink = spec.ink_hex.to_owned();
    let txt = trimmed.to_owned();

    fframes::svgr!(
        <g transform={transform} opacity={op}>
            <rect
                x={-hw}
                y={-hh}
                width={spec.width}
                height={spec.height}
                rx="20"
                fill="none"
                stroke="#180404"
                stroke-opacity="0.55"
                stroke-width="20"
                transform="translate(4 6)"
            />
            <rect
                x={-hw}
                y={-hh}
                width={spec.width}
                height={spec.height}
                rx="20"
                fill={ink.clone()}
                fill-opacity="0.14"
                stroke={ink.clone()}
                stroke-width="15"
            />
            <rect
                x={-hw + 11.0}
                y={-hh + 11.0}
                width={iw}
                height={ih}
                rx="12"
                fill="none"
                stroke={ink.clone()}
                stroke-opacity="0.55"
                stroke-width="3"
                stroke-dasharray="18 7 6 9"
            />
            <text
                x="0"
                y={ty}
                text-anchor="middle"
                font-family={ff}
                font-size={font_sz}
                font-weight="400"
                letter-spacing="4"
                fill={ink}
                stroke="#240505"
                stroke-width="5"
                paint-order="stroke"
            >
                {txt}
            </text>
        </g>
    )
}
