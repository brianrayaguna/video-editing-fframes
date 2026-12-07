//! Geoverum Show Package quantitative graphics: dual-unit dimension brackets, semantic mercury
//! thermometer gauges, and bordered impact stamps.

use fframes::Svgr;
use fframes_studio_kit::motion::stamp_slam_state;

use crate::svg::{transform_trs, transform_ts, visible_opacity, visible_scaled_opacity};
use crate::theme::{ACCENT_YELLOW, DISPLAY_FONT, OUTLINE_DARK, STAMP_FONT, STAMP_RED};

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
    let sw = (spec.primary_font_size * 0.14).clamp(4.0, 9.0);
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
    let sec_sw = (sec_size * 0.14).clamp(3.0, 7.0);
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
                    stroke-width={sec_sw}
                    stroke-linejoin="round"
                    paint-order="stroke"
                >
                    {sec_str}
                </text>
            )
        });
    let shadow_pass = bracket_frame_pass(spec, tick, OUTLINE_DARK, 0.55, 5.2);
    let fg_pass = bracket_frame_pass(spec, tick, "#FFFFFF", 0.92, 2.2);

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
