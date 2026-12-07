//! Geoverum Show Package map callout primitives: auto-sized dark-glass time/value pills,
//! auto-sized color-rimmed category pills, clean hairline pin callouts, and curved pointer arrows.

use fframes::Svgr;

use crate::svg::{
    ShadowedText, clamp_brand_stroke, estimate_text_width, outlined_line, outlined_path,
    shadowed_text, transform_trs, transform_ts, visible_opacity, visible_scaled_opacity,
};
use crate::theme::{BODY_FONT, DISPLAY_FONT, GLASS_DARK, OUTLINE_DARK};

/// Configuration for [`dark_glass_pill`]: translucent charcoal pill reserved for compact clock-time
/// or numeric map badges (`10 AM`, `1:30 PM`, `2,010 mi`). Width auto-expands to prevent clipping.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DarkGlassPillSpec<'a> {
    pub label: &'a str,
    pub x: f32,
    pub y: f32,
    pub min_width: f32,
    pub height: f32,
    pub font_size: f32,
    pub bg_opacity: f32,
    pub with_rim: bool,
    pub with_notch: bool,
    pub pin_dot_below: bool,
    pub rotate_deg: f32,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> DarkGlassPillSpec<'a> {
    pub const fn new(label: &'a str, x: f32, y: f32) -> Self {
        Self {
            label,
            x,
            y,
            min_width: 96.0,
            height: 54.0,
            font_size: 32.0,
            bg_opacity: 0.84,
            with_rim: true,
            with_notch: false,
            pin_dot_below: false,
            rotate_deg: 0.0,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders an auto-sized translucent dark-glass pill with optional meridian rotation.
pub fn dark_glass_pill(spec: &DarkGlassPillSpec<'_>) -> Svgr<'static> {
    let txt = spec.label.trim();
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    if txt.is_empty() {
        return Svgr::empty();
    }
    let width = spec
        .min_width
        .max(estimate_text_width(txt, spec.font_size, true) + spec.font_size * 1.15);
    let hw = width * 0.5;
    let hh = spec.height * 0.5;
    let tf = transform_trs(spec.x, spec.y, spec.rotate_deg, spec.scale);
    let rim_op = if spec.with_rim { 0.34_f32 } else { 0.0_f32 };
    let notch = spec.with_notch.then(|| {
        let d = format!("M-8,{:.1} L0,{:.1} L8,{:.1} Z", hh - 1.0, hh + 9.0, hh - 1.0);
        fframes::svgr!(<path d={d} fill={GLASS_DARK} fill-opacity={spec.bg_opacity.clamp(0.0, 1.0)} />)
    });
    let pin = spec.pin_dot_below.then(|| {
        let py = hh + if spec.with_notch { 20.0 } else { 14.0 };
        fframes::svgr!(
            <g>
                <circle cx="0" cy={py} r="7.5" fill="#FFFFFF" opacity="0.95" />
                <circle cx="0" cy={py} r="3.4" fill={OUTLINE_DARK} />
            </g>
        )
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <rect x={-hw} y={-hh + 4.0} width={width} height={spec.height} rx="9" fill="#000000" opacity="0.34" />
            <rect
                x={-hw}
                y={-hh}
                width={width}
                height={spec.height}
                rx="9"
                fill={GLASS_DARK}
                fill-opacity={spec.bg_opacity.clamp(0.0, 1.0)}
                stroke="#FFFFFF"
                stroke-opacity={rim_op}
                stroke-width="1.5"
            />
            {notch}
            {pin}
            <text
                x="0"
                y={spec.font_size * 0.34}
                text-anchor="middle"
                font-family={BODY_FONT}
                font-size={spec.font_size}
                font-weight="700"
                fill="#FFFFFF"
            >
                {txt.to_owned()}
            </text>
        </g>
    )
}

/// Configuration for [`placard_label`]: auto-sized vibrant category badge (`UTC-8`, `MINES`, `FARMS`)
/// with crisp `1.5 px` white rim and optional map leader line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacardSpec<'a> {
    pub label: &'a str,
    pub fill_hex: &'a str,
    pub x: f32,
    pub y: f32,
    pub min_width: f32,
    pub height: f32,
    pub font_size: f32,
    pub scale: f32,
    pub opacity: f32,
    pub leader_target: Option<(f32, f32)>,
}

impl<'a> PlacardSpec<'a> {
    pub const fn new(label: &'a str, fill_hex: &'a str, x: f32, y: f32) -> Self {
        Self {
            label,
            fill_hex,
            x,
            y,
            min_width: 112.0,
            height: 54.0,
            font_size: 34.0,
            scale: 1.0,
            opacity: 1.0,
            leader_target: None,
        }
    }
}

/// Renders an auto-sized color-rimmed category pill with optional crisp hairline map leader.
pub fn placard_label(spec: &PlacardSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.label.trim();
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let width = spec
        .min_width
        .max(estimate_text_width(trimmed, spec.font_size, true) + spec.font_size * 1.15);
    let hw = width * 0.5;
    let hh = spec.height * 0.5;
    let fill = spec.fill_hex.to_owned();
    let tf = transform_ts(spec.x, spec.y, spec.scale);
    let leader = spec.leader_target.map(|(tx, ty)| {
        let seg = outlined_line((spec.x, spec.y), (tx, ty), 3.6, 0.50, "#FFFFFF", 1.8, 0.92);
        fframes::svgr!(
            <g>
                {seg}
                <circle cx={tx} cy={ty} r="5.5" fill="#FFFFFF" stroke={OUTLINE_DARK} stroke-width="1.5" />
            </g>
        )
    });

    fframes::svgr!(
        <g opacity={op}>
            {leader}
            <g transform={tf}>
                <rect x={-hw} y={-hh + 4.0} width={width} height={spec.height} rx="8" fill="#000000" opacity="0.34" />
                <rect
                    x={-hw}
                    y={-hh}
                    width={width}
                    height={spec.height}
                    rx="8"
                    fill={fill}
                    stroke="#FFFFFF"
                    stroke-opacity="0.90"
                    stroke-width="1.5"
                />
                <text
                    x="0"
                    y={spec.font_size * 0.34}
                    text-anchor="middle"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="800"
                    fill="#FFFFFF"
                >
                    {trimmed.to_owned()}
                </text>
            </g>
        </g>
    )
}

/// Configuration for [`hairline_pin_callout`]: crisp `1.8 px` straight or bent-elbow white hairline
/// + glowing pin dot + clean floating map typography (`Bosphorus`, `Tristan da Cunha`, `Saint Helena`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HairlinePinSpec<'a> {
    pub label: &'a str,
    pub label_pos: (f32, f32),
    pub elbow_pos: Option<(f32, f32)>,
    pub dot_pos: (f32, f32),
    pub font_size: f32,
    pub dot_fill_hex: &'a str,
    pub anchor: &'a str,
    pub opacity: f32,
}

impl<'a> HairlinePinSpec<'a> {
    pub const fn new(label: &'a str, label_pos: (f32, f32), dot_pos: (f32, f32)) -> Self {
        Self {
            label,
            label_pos,
            elbow_pos: None,
            dot_pos,
            font_size: 38.0,
            dot_fill_hex: "#FFFFFF",
            anchor: "middle",
            opacity: 1.0,
        }
    }
}

/// Renders a sleek hairline pin callout with floating map text (zero box/pill chrome).
pub fn hairline_pin_callout(spec: &HairlinePinSpec<'_>) -> Svgr<'static> {
    let txt = spec.label.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if txt.is_empty() {
        return Svgr::empty();
    }
    let path_d = match spec.elbow_pos {
        Some((ex, ey)) => format!(
            "M{:.1},{:.1} L{:.1},{:.1} L{:.1},{:.1}",
            spec.label_pos.0,
            spec.label_pos.1 + 10.0,
            ex,
            ey,
            spec.dot_pos.0,
            spec.dot_pos.1
        ),
        None => format!(
            "M{:.1},{:.1} L{:.1},{:.1}",
            spec.label_pos.0,
            spec.label_pos.1 + 10.0,
            spec.dot_pos.0,
            spec.dot_pos.1
        ),
    };
    let line = outlined_path(path_d, 3.6, 0.48, "#FFFFFF", 1.8, 0.90);
    let label_node = shadowed_text(&ShadowedText {
        anchor: spec.anchor,
        font_weight: "700",
        stroke_width: clamp_brand_stroke(1.4),
        shadow_dy: 2.5,
        shadow_opacity: 0.68,
        ..ShadowedText::new(txt, spec.label_pos.0, spec.label_pos.1, spec.font_size)
    });
    let dot_fill = spec.dot_fill_hex.to_owned();

    fframes::svgr!(
        <g opacity={op}>
            {line}
            <circle cx={spec.dot_pos.0} cy={spec.dot_pos.1} r="8.5" fill={dot_fill.clone()} opacity="0.28" />
            <circle cx={spec.dot_pos.0} cy={spec.dot_pos.1} r="4.8" fill={dot_fill} stroke="#FFFFFF" stroke-width="1.6" />
            {label_node}
        </g>
    )
}

/// Configuration for [`curved_pointer_arrow`]: smooth quadratic Bezier pointer with open chevron tip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvedArrowSpec<'a> {
    pub start: (f32, f32),
    pub control: (f32, f32),
    pub end: (f32, f32),
    pub color_hex: &'a str,
    pub stroke_width: f32,
    pub head_size: f32,
    pub progress: f32,
    pub opacity: f32,
}

impl CurvedArrowSpec<'_> {
    pub const fn new(start: (f32, f32), control: (f32, f32), end: (f32, f32)) -> Self {
        Self {
            start,
            control,
            end,
            color_hex: "#FFFFFF",
            stroke_width: 3.0,
            head_size: 14.0,
            progress: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders an animated quadratic Bezier pointer arrow with an open-chevron head.
pub fn curved_pointer_arrow(spec: &CurvedArrowSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    let p = spec.progress.clamp(0.0, 1.0);
    if p <= 0.01 {
        return Svgr::empty();
    }
    let q = 1.0 - p;
    let c1x = q * spec.start.0 + p * spec.control.0;
    let c1y = q * spec.start.1 + p * spec.control.1;
    let ex = q * q * spec.start.0 + 2.0 * q * p * spec.control.0 + p * p * spec.end.0;
    let ey = q * q * spec.start.1 + 2.0 * q * p * spec.control.1 + p * p * spec.end.1;
    let path_d = format!("M{:.1},{:.1} Q{:.1},{:.1} {:.1},{:.1}", spec.start.0, spec.start.1, c1x, c1y, ex, ey);
    let shaft = outlined_path(path_d, spec.stroke_width + 2.0, 0.45, spec.color_hex, spec.stroke_width, 0.95);

    let tx = ex - c1x;
    let ty = ey - c1y;
    let tlen = (tx * tx + ty * ty).sqrt().max(1e-4);
    let ux = tx / tlen;
    let uy = ty / tlen;
    let px = -uy;
    let py = ux;
    let hs = spec.head_size;
    let left_x = ex - ux * hs + px * (hs * 0.56);
    let left_y = ey - uy * hs + py * (hs * 0.56);
    let right_x = ex - ux * hs - px * (hs * 0.56);
    let right_y = ey - uy * hs - py * (hs * 0.56);
    let head_d = format!("M{left_x:.1},{left_y:.1} L{ex:.1},{ey:.1} L{right_x:.1},{right_y:.1}");
    let head = (p > 0.25).then(|| {
        outlined_path(head_d, spec.stroke_width + 2.0, 0.45, spec.color_hex, spec.stroke_width, 0.95)
    });

    fframes::svgr!(
        <g opacity={op}>
            {shaft}
            {head}
        </g>
    )
}
