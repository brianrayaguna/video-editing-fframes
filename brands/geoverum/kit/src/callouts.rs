//! Geoverum Show Package map callouts: color-rimmed category pills, dark-glass city/time pills,
//! hairline pin annotations, curved pointer arrows, dialogue callouts, and spec pill badges.

use fframes::Svgr;

use crate::svg::{outlined_line, transform_trs, transform_ts, visible_opacity, visible_scaled_opacity};
use crate::theme::{
    ACCENT_YELLOW, BLUEPRINT_ACCENT, BODY_FONT, DISPLAY_FONT, GLASS_DARK, OUTLINE_DARK,
};

/// Configuration for [`placard_label`], rendering color-matched white-rimmed category pills
/// (e.g., `UTC-8`, `UTC-5`) and optional leader-linked region placards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacardSpec<'a> {
    pub label: &'a str,
    pub bg_hex: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub corner_radius: f32,
    pub leader_target: Option<(f32, f32)>,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> PlacardSpec<'a> {
    pub const fn new(label: &'a str, bg_hex: &'a str, cx: f32, cy: f32) -> Self {
        Self {
            label,
            bg_hex,
            cx,
            cy,
            width: 196.0,
            height: 60.0,
            font_size: 36.0,
            corner_radius: 8.5,
            leader_target: None,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a color-matched territory or category placard with crisp white rim, grounded shadow,
/// and optional thin leader line to a map anchor point.
pub fn placard_label(spec: &PlacardSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.label.trim();
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let hw = spec.width * 0.5;
    let hh = spec.height * 0.5;
    let ty = spec.font_size * 0.35;
    let bg = spec.bg_hex.to_owned();
    let txt = trimmed.to_owned();
    let tf = transform_ts(spec.cx, spec.cy, spec.scale);
    let leader = spec
        .leader_target
        .map(|target| outlined_line((spec.cx, spec.cy), target, 3.0, 0.45, "#FFFFFF", 1.6, 0.88));

    fframes::svgr!(
        <g opacity={op}>
            {leader}
            <g transform={tf}>
                <rect
                    x={-hw + 2.0}
                    y={-hh + 5.0}
                    width={spec.width}
                    height={spec.height}
                    rx={spec.corner_radius}
                    fill="#000000"
                    fill-opacity="0.38"
                />
                <rect
                    x={-hw}
                    y={-hh}
                    width={spec.width}
                    height={spec.height}
                    rx={spec.corner_radius}
                    fill={bg}
                    stroke="#FFFFFF"
                    stroke-opacity="0.88"
                    stroke-width="1.8"
                />
                <text
                    x="0"
                    y={ty}
                    text-anchor="middle"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="800"
                    fill="#FFFFFF"
                >
                    {txt}
                </text>
            </g>
        </g>
    )
}

/// Configuration for [`dark_glass_pill`], Geoverum's signature translucent charcoal map pill for
/// city pins (`Calgary`, `Vancouver`), provinces (`Alberta`), and tilted time tags (`10 AM`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DarkGlassPillSpec<'a> {
    pub label: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub fill_opacity: f32,
    pub with_rim: bool,
    pub with_notch: bool,
    pub pin_dot_below: bool,
    pub rotate_deg: f32,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> DarkGlassPillSpec<'a> {
    pub const fn new(label: &'a str, cx: f32, cy: f32) -> Self {
        Self {
            label,
            cx,
            cy,
            width: 190.0,
            height: 54.0,
            font_size: 32.0,
            fill_opacity: 0.76,
            with_rim: false,
            with_notch: false,
            pin_dot_below: false,
            rotate_deg: 0.0,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a sleek translucent charcoal map label pill with optional downward pointer notch,
/// subtle white glass rim, or concentric white city anchor ring below.
pub fn dark_glass_pill(spec: &DarkGlassPillSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.label.trim();
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let hw = spec.width * 0.5;
    let hh = spec.height * 0.5;
    let ty = spec.font_size * 0.35;
    let tf = transform_trs(spec.cx, spec.cy, spec.rotate_deg, spec.scale);
    let txt = trimmed.to_owned();
    let fill_op = spec.fill_opacity.clamp(0.15, 0.96);
    let rim_op = if spec.with_rim { 0.38_f32 } else { 0.0_f32 };
    let notch = spec.with_notch.then(|| {
        let pts = format!("-9,{hh:.1} 9,{hh:.1} 0,{:.1}", hh + 10.0);
        fframes::svgr!(<polygon points={pts} fill={GLASS_DARK} fill-opacity={fill_op} />)
    });
    let dot = spec.pin_dot_below.then(|| {
        let dy = hh + 13.0;
        fframes::svgr!(
            <g>
                <circle cx="0" cy={dy} r="8.5" fill="none" stroke="#FFFFFF" stroke-width="2.2" />
                <circle cx="0" cy={dy} r="4.0" fill="#FFFFFF" />
            </g>
        )
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <rect
                x={-hw + 2.0}
                y={-hh + 4.0}
                width={spec.width}
                height={spec.height}
                rx="9"
                fill="#000000"
                fill-opacity="0.34"
            />
            <rect
                x={-hw}
                y={-hh}
                width={spec.width}
                height={spec.height}
                rx="9"
                fill={GLASS_DARK}
                fill-opacity={fill_op}
                stroke="#FFFFFF"
                stroke-opacity={rim_op}
                stroke-width="1.6"
            />
            {notch}
            {dot}
            <text
                x="0"
                y={ty}
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size={spec.font_size}
                font-weight="700"
                fill="#FFFFFF"
            >
                {txt}
            </text>
        </g>
    )
}

/// Configuration for [`hairline_pin_callout`], rendering Geoverum's clean soft-shadow map label
/// connected via a thin straight or bent-elbow white hairline to an anchor dot (e.g., `Bosphorus`,
/// `West Virginia`, `Tristan da Cunha`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HairlinePinSpec<'a> {
    pub label: &'a str,
    pub label_pos: (f32, f32),
    pub elbow_pos: Option<(f32, f32)>,
    pub anchor: (f32, f32),
    pub font_size: f32,
    pub text_anchor: &'a str,
    pub dot_fill_hex: &'a str,
    pub opacity: f32,
}

impl<'a> HairlinePinSpec<'a> {
    pub const fn new(label: &'a str, label_pos: (f32, f32), anchor: (f32, f32)) -> Self {
        Self {
            label,
            label_pos,
            elbow_pos: None,
            anchor,
            font_size: 38.0,
            text_anchor: "middle",
            dot_fill_hex: "#FFFFFF",
            opacity: 1.0,
        }
    }
}

/// Renders a bare soft-shadowed bold map label with a crisp 1.8 px straight or bent-elbow white
/// hairline leader terminating in a white-rimmed anchor dot.
pub fn hairline_pin_callout(spec: &HairlinePinSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.label.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let path_d = match spec.elbow_pos {
        Some((ex, ey)) => format!(
            "M {:.1},{:.1} L {:.1},{:.1} L {:.1},{:.1}",
            spec.label_pos.0,
            spec.label_pos.1 + 10.0,
            ex,
            ey,
            spec.anchor.0,
            spec.anchor.1
        ),
        None => format!(
            "M {:.1},{:.1} L {:.1},{:.1}",
            spec.label_pos.0,
            spec.label_pos.1 + 10.0,
            spec.anchor.0,
            spec.anchor.1
        ),
    };
    let dot_fill = spec.dot_fill_hex.to_owned();
    let ta = spec.text_anchor.to_owned();
    let txt_s = trimmed.to_owned();
    let txt_m = trimmed.to_owned();

    fframes::svgr!(
        <g opacity={op}>
            <path
                d={path_d.clone()}
                fill="none"
                stroke={OUTLINE_DARK}
                stroke-opacity="0.50"
                stroke-width="3.6"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
            <path
                d={path_d}
                fill="none"
                stroke="#FFFFFF"
                stroke-opacity="0.92"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
            <circle cx={spec.anchor.0} cy={spec.anchor.1} r="7.5" fill={dot_fill} stroke="#FFFFFF" stroke-width="2.4" />
            <text
                x={spec.label_pos.0}
                y={spec.label_pos.1 + 3.0}
                text-anchor={ta.clone()}
                font-family={DISPLAY_FONT}
                font-size={spec.font_size}
                font-weight="800"
                fill="#000000"
                fill-opacity="0.62"
            >
                {txt_s}
            </text>
            <text
                x={spec.label_pos.0}
                y={spec.label_pos.1}
                text-anchor={ta}
                font-family={DISPLAY_FONT}
                font-size={spec.font_size}
                font-weight="800"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-opacity="0.65"
                stroke-width="1.8"
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {txt_m}
            </text>
        </g>
    )
}

/// Configuration for [`curved_pointer_arrow`], rendering Geoverum's organic curved white pointer
/// arrow with an open-chevron tip connecting titles or notes to map features.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvedArrowSpec<'a> {
    pub start: (f32, f32),
    pub control: (f32, f32),
    pub end: (f32, f32),
    pub stroke_width: f32,
    pub head_size: f32,
    pub stroke_hex: &'a str,
    /// Animated draw-on progress `0.0..=1.0`.
    pub progress: f32,
    pub opacity: f32,
}

impl CurvedArrowSpec<'_> {
    pub const fn new(start: (f32, f32), control: (f32, f32), end: (f32, f32)) -> Self {
        Self {
            start,
            control,
            end,
            stroke_width: 3.6,
            head_size: 16.0,
            stroke_hex: "#FFFFFF",
            progress: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a smooth quadratic Bezier pointer arrow with subtle dark underlay and open-chevron tip.
pub fn curved_pointer_arrow(spec: &CurvedArrowSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    let t = spec.progress.clamp(0.0, 1.0);
    if t <= 0.01 {
        return Svgr::empty();
    }
    // De Casteljau split of quadratic Bezier [0..t] so tip & arrowhead track exact tangent.
    let (x0, y0) = spec.start;
    let (xc, yc) = spec.control;
    let (x1, y1) = spec.end;
    let q0x = x0 + (xc - x0) * t;
    let q0y = y0 + (yc - y0) * t;
    let q1x = xc + (x1 - xc) * t;
    let q1y = yc + (y1 - yc) * t;
    let tip_x = q0x + (q1x - q0x) * t;
    let tip_y = q0y + (q1y - q0y) * t;

    let tx = tip_x - q0x;
    let ty = tip_y - q0y;
    let tlen = (tx * tx + ty * ty).sqrt().max(1e-3);
    let ux = tx / tlen;
    let uy = ty / tlen;
    let px = -uy;
    let py = ux;
    let hs = spec.head_size * ((t - 0.15) / 0.85).clamp(0.0, 1.0);
    let ax = tip_x - ux * hs + px * (hs * 0.56);
    let ay = tip_y - uy * hs + py * (hs * 0.56);
    let bx = tip_x - ux * hs - px * (hs * 0.56);
    let by = tip_y - uy * hs - py * (hs * 0.56);

    let shaft_d = format!("M {x0:.1},{y0:.1} Q {q0x:.1},{q0y:.1} {tip_x:.1},{tip_y:.1}");
    let head_d = format!("M {ax:.1},{ay:.1} L {tip_x:.1},{tip_y:.1} L {bx:.1},{by:.1}");
    let col = spec.stroke_hex.to_owned();
    let head_node = (hs > 2.0).then(|| {
        fframes::svgr!(
            <g>
                <path
                    d={head_d.clone()}
                    fill="none"
                    stroke={OUTLINE_DARK}
                    stroke-opacity="0.58"
                    stroke-width={spec.stroke_width + 3.0}
                    stroke-linecap="round"
                    stroke-linejoin="round"
                />
                <path
                    d={head_d}
                    fill="none"
                    stroke={col.clone()}
                    stroke-width={spec.stroke_width}
                    stroke-linecap="round"
                    stroke-linejoin="round"
                />
            </g>
        )
    });

    fframes::svgr!(
        <g opacity={op}>
            <path
                d={shaft_d.clone()}
                fill="none"
                stroke={OUTLINE_DARK}
                stroke-opacity="0.58"
                stroke-width={spec.stroke_width + 3.0}
                stroke-linecap="round"
            />
            <path
                d={shaft_d}
                fill="none"
                stroke={col}
                stroke-width={spec.stroke_width}
                stroke-linecap="round"
            />
            {head_node}
        </g>
    )
}

/// Configuration for [`speech_callout`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeechCalloutSpec<'a> {
    pub prefix: &'a str,
    pub accent: Option<&'a str>,
    pub accent_hex: &'a str,
    pub x: f32,
    pub y: f32,
    pub tick_start: (f32, f32),
    pub tick_end: (f32, f32),
    pub font_size: f32,
    pub font_family: &'a str,
    pub opacity: f32,
}

impl<'a> SpeechCalloutSpec<'a> {
    pub const fn new(
        prefix: &'a str,
        x: f32,
        y: f32,
        tick_start: (f32, f32),
        tick_end: (f32, f32),
    ) -> Self {
        Self {
            prefix,
            accent: None,
            accent_hex: ACCENT_YELLOW,
            x,
            y,
            tick_start,
            tick_end,
            font_size: 58.0,
            font_family: DISPLAY_FONT,
            opacity: 1.0,
        }
    }
}

/// Renders a floating character dialogue callout with crisp dark edge, optional accent punchline,
/// and thin diagonal pointer tick toward the speaking figure.
pub fn speech_callout(spec: &SpeechCalloutSpec<'_>) -> Svgr<'static> {
    let prefix = spec.prefix.trim();
    let accent = spec.accent.map(str::trim).filter(|w| !w.is_empty());
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if prefix.is_empty() && accent.is_none() {
        return Svgr::empty();
    }
    let sw = (spec.font_size * 0.095).clamp(3.2, 6.5);
    let ff = spec.font_family.to_owned();
    let p_txt = prefix.to_owned();
    let accent_span = accent.map(|word| {
        let col = spec.accent_hex.to_owned();
        let w = if prefix.is_empty() {
            word.to_owned()
        } else {
            format!(" {word}")
        };
        fframes::svgr!(<tspan fill={col} font-weight="900">{w}</tspan>)
    });
    let tick = outlined_line(spec.tick_start, spec.tick_end, 5.2, 0.85, "#FFFFFF", 2.8, 1.0);

    fframes::svgr!(
        <g opacity={op}>
            {tick}
            <text
                x={spec.x}
                y={spec.y}
                text-anchor="middle"
                font-family={ff}
                font-size={spec.font_size}
                font-weight="800"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-width={sw}
                stroke-linejoin="round"
                paint-order="stroke"
            >
                {p_txt}
                {accent_span}
            </text>
        </g>
    )
}

/// Composable icon slot for [`spec_pill_badge`], avoiding single-topic hardcoded silhouettes.
#[derive(Debug, Clone)]
pub enum BadgeIcon {
    None,
    Weight,
    Ruler,
    Clock,
    Custom(Svgr<'static>),
}

/// Configuration for [`spec_pill_badge`].
#[derive(Debug, Clone)]
pub struct SpecPillSpec<'a> {
    pub primary_text: &'a str,
    pub secondary_text: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub width: f32,
    pub height: f32,
    pub accent_hex: &'a str,
    pub icon: BadgeIcon,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> SpecPillSpec<'a> {
    pub const fn new(primary_text: &'a str, secondary_text: &'a str, cx: f32, cy: f32) -> Self {
        Self {
            primary_text,
            secondary_text,
            cx,
            cy,
            width: 320.0,
            height: 108.0,
            accent_hex: BLUEPRINT_ACCENT,
            icon: BadgeIcon::None,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

fn render_badge_icon(icon: &BadgeIcon, accent_hex: &str) -> Option<Svgr<'static>> {
    let col = accent_hex.to_owned();
    match icon {
        BadgeIcon::None => None,
        BadgeIcon::Weight => Some(fframes::svgr!(
            <g>
                <path
                    d="M -14,-14 C -14,-26 14,-26 14,-14"
                    fill="none"
                    stroke={col.clone()}
                    stroke-width="6.0"
                    stroke-linecap="round"
                />
                <path
                    d="M -22,-8 L 22,-8 L 27,22 C 27,27 22,30 17,30 L -17,30 C -22,30 -27,27 -27,22 Z"
                    fill={col}
                />
            </g>
        )),
        BadgeIcon::Ruler => Some(fframes::svgr!(
            <g>
                <rect x="-24" y="-12" width="48" height="24" rx="4" fill="none" stroke={col.clone()} stroke-width="4.0" />
                <line x1="-12" y1="-12" x2="-12" y2="0" stroke={col.clone()} stroke-width="3.2" />
                <line x1="0" y1="-12" x2="0" y2="4" stroke={col.clone()} stroke-width="3.2" />
                <line x1="12" y1="-12" x2="12" y2="0" stroke={col} stroke-width="3.2" />
            </g>
        )),
        BadgeIcon::Clock => Some(fframes::svgr!(
            <g>
                <circle cx="0" cy="0" r="21" fill="none" stroke={col.clone()} stroke-width="4.2" />
                <line x1="0" y1="0" x2="0" y2="-11" stroke={col.clone()} stroke-width="4.0" stroke-linecap="round" />
                <line x1="0" y1="0" x2="9" y2="4" stroke={col} stroke-width="4.0" stroke-linecap="round" />
            </g>
        )),
        BadgeIcon::Custom(svg) => Some(svg.clone()),
    }
}

/// Renders a clean white rounded specification pill badge with dual-unit copy and composable icon.
pub fn spec_pill_badge(spec: &SpecPillSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    let hw = spec.width * 0.5;
    let hh = spec.height * 0.5;
    let tf = transform_ts(spec.cx, spec.cy, spec.scale);
    let p_txt = spec.primary_text.trim().to_owned();
    let s_txt = spec.secondary_text.trim().to_owned();
    if p_txt.is_empty() && s_txt.is_empty() {
        return Svgr::empty();
    }
    let accent = spec.accent_hex.to_owned();
    let has_icon = !matches!(spec.icon, BadgeIcon::None);
    let icon_x = -hw + spec.height * 0.44;
    let text_x = if has_icon { hw * 0.14 } else { 0.0 };
    let rule_x0 = if has_icon { -hw + spec.height * 0.84 } else { -hw + 22.0 };
    let rule_x1 = hw - 18.0;
    let icon_node = render_badge_icon(&spec.icon, spec.accent_hex).map(|inner| {
        let itf = format!("translate({icon_x:.1} 4)");
        fframes::svgr!(<g transform={itf}>{inner}</g>)
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <rect x={-hw + 4.0} y={-hh + 6.0} width={spec.width} height={spec.height} rx="14" fill={OUTLINE_DARK} fill-opacity="0.38" />
            <rect x={-hw} y={-hh} width={spec.width} height={spec.height} rx="14" fill="#FFFFFF" />
            {icon_node}
            <text
                x={text_x}
                y="-4"
                text-anchor="middle"
                font-family={DISPLAY_FONT}
                font-size="36"
                font-weight="800"
                fill={accent.clone()}
            >
                {p_txt}
            </text>
            <line x1={rule_x0} y1="6" x2={rule_x1} y2="6" stroke={accent.clone()} stroke-width="2.5" />
            <text
                x={text_x}
                y="34"
                text-anchor="middle"
                font-family={BODY_FONT}
                font-size="25"
                font-weight="700"
                fill={accent}
                fill-opacity="0.88"
            >
                {s_txt}
            </text>
        </g>
    )
}

/// Configuration for [`terrain_micro_tag`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicroTagSpec<'a> {
    pub label: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub opacity: f32,
}

impl<'a> MicroTagSpec<'a> {
    pub const fn new(label: &'a str, cx: f32, cy: f32) -> Self {
        Self {
            label,
            cx,
            cy,
            width: 160.0,
            height: 44.0,
            font_size: 24.0,
            opacity: 1.0,
        }
    }
}

/// Renders a crisp dark micro-tag pill for terrain or landform anchors.
pub fn terrain_micro_tag(spec: &MicroTagSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.label.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let hw = spec.width * 0.5;
    let hh = spec.height * 0.5;
    let ty = spec.font_size * 0.35;
    let tf = format!("translate({:.1} {:.1})", spec.cx, spec.cy);
    let txt = trimmed.to_owned();

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <rect x={-hw + 2.0} y={-hh + 3.0} width={spec.width} height={spec.height} rx="6" fill="#000000" fill-opacity="0.40" />
            <rect x={-hw} y={-hh} width={spec.width} height={spec.height} rx="6" fill={GLASS_DARK} fill-opacity="0.86" />
            <text
                x="0"
                y={ty}
                text-anchor="middle"
                font-family={BODY_FONT}
                font-size={spec.font_size}
                font-weight="700"
                fill="#FFFFFF"
            >
                {txt}
            </text>
        </g>
    )
}

/// Configuration for [`language_callout_badge`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LanguageCalloutSpec<'a> {
    pub label: &'a str,
    pub anchor: (f32, f32),
    pub head_pos: (f32, f32),
    pub label_on_right: bool,
    pub accent_hex: &'a str,
    pub opacity: f32,
}

impl<'a> LanguageCalloutSpec<'a> {
    pub const fn new(label: &'a str, anchor: (f32, f32), head_pos: (f32, f32)) -> Self {
        Self {
            label,
            anchor,
            head_pos,
            label_on_right: true,
            accent_hex: ACCENT_YELLOW,
            opacity: 1.0,
        }
    }
}

/// Renders a thin leader-line speaking-head language callout anchored to a map region.
pub fn language_callout_badge(spec: &LanguageCalloutSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.label.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let flip = if spec.label_on_right { 1.0_f32 } else { -1.0_f32 };
    let head_tf = format!(
        "translate({:.1} {:.1}) scale({flip:.1} 1.0)",
        spec.head_pos.0, spec.head_pos.1
    );
    let text_x = if spec.label_on_right {
        spec.head_pos.0 + 58.0
    } else {
        spec.head_pos.0 - 58.0
    };
    let align = if spec.label_on_right { "start" } else { "end" };
    let txt = trimmed.to_owned();
    let accent = spec.accent_hex.to_owned();
    let leader = outlined_line(
        spec.anchor,
        (spec.head_pos.0, spec.head_pos.1 + 30.0),
        4.2,
        0.85,
        "#FFFFFF",
        2.0,
        1.0,
    );

    fframes::svgr!(
        <g opacity={op}>
            {leader}
            <g transform={head_tf}>
                <path
                    d="M -22,30 L -22,12 C -32,4 -32,-26 -10,-32 C 12,-38 26,-22 24,-4 L 30,4 L 24,10 L 22,20 C 20,26 12,30 4,30 Z"
                    fill="#141E24"
                    stroke="#FFFFFF"
                    stroke-width="3.2"
                    stroke-linejoin="round"
                />
                <path
                    d="M 34,-4 Q 40,4 34,12 M 41,-10 Q 50,4 41,18 M 48,-15 Q 60,4 48,23"
                    fill="none"
                    stroke="#FFFFFF"
                    stroke-width="2.6"
                    stroke-linecap="round"
                />
            </g>
            <text
                x={text_x}
                y={spec.head_pos.1 + 12.0}
                text-anchor={align}
                font-family={DISPLAY_FONT}
                font-size="42"
                font-weight="900"
                fill={accent}
                stroke={OUTLINE_DARK}
                stroke-opacity="0.80"
                stroke-width="2.6"
                paint-order="stroke"
            >
                {txt}
            </text>
        </g>
    )
}
