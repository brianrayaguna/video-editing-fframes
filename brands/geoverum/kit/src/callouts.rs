//! Geoverum Show Package map callouts, placards, micro-tags, and specification pill badges.

use fframes::Svgr;

use crate::svg::{outlined_line, transform_ts, visible_opacity, visible_scaled_opacity};
use crate::theme::{ACCENT_YELLOW, BLUEPRINT_ACCENT, BODY_FONT, DISPLAY_FONT, OUTLINE_DARK};

/// Configuration for [`placard_label`], unifying standalone territory placards and leader-linked
/// region placards into one Show Package module.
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
            width: 320.0,
            height: 84.0,
            font_size: 46.0,
            corner_radius: 2.5,
            leader_target: None,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a color-matched territory or region placard with grounded shadow and optional thin
/// leader line to a map anchor point.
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
        .map(|target| outlined_line((spec.cx, spec.cy), target, 3.2, 0.45, spec.bg_hex, 1.6, 0.85));

    fframes::svgr!(
        <g opacity={op}>
            {leader}
            <g transform={tf}>
                <rect
                    x={-hw + 3.0}
                    y={-hh + 5.0}
                    width={spec.width}
                    height={spec.height}
                    rx={spec.corner_radius}
                    fill="#000000"
                    fill-opacity="0.40"
                />
                <rect
                    x={-hw}
                    y={-hh}
                    width={spec.width}
                    height={spec.height}
                    rx={spec.corner_radius}
                    fill={bg}
                />
                <text
                    x="0"
                    y={ty}
                    text-anchor="middle"
                    font-family={DISPLAY_FONT}
                    font-size={spec.font_size}
                    font-weight="800"
                    fill="#FFFFFF"
                    stroke={OUTLINE_DARK}
                    stroke-opacity="0.30"
                    stroke-width="1.8"
                    paint-order="stroke"
                >
                    {txt}
                </text>
            </g>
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
            font_size: 64.0,
            font_family: DISPLAY_FONT,
            opacity: 1.0,
        }
    }
}

/// Renders a floating character dialogue callout with outline, optional accent punchline, and
/// diagonal pointer tick toward the speaking figure.
pub fn speech_callout(spec: &SpeechCalloutSpec<'_>) -> Svgr<'static> {
    let prefix = spec.prefix.trim();
    let accent = spec.accent.map(str::trim).filter(|w| !w.is_empty());
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if prefix.is_empty() && accent.is_none() {
        return Svgr::empty();
    }
    let sw = (spec.font_size * 0.15).clamp(4.0, 11.0);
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
    let tick = outlined_line(spec.tick_start, spec.tick_end, 6.0, 1.0, "#FFFFFF", 3.2, 1.0);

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
            <rect x={-hw + 2.0} y={-hh + 3.0} width={spec.width} height={spec.height} rx="3" fill="#000000" fill-opacity="0.45" />
            <rect x={-hw} y={-hh} width={spec.width} height={spec.height} rx="3" fill={OUTLINE_DARK} fill-opacity="0.92" />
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
        4.5,
        1.0,
        "#FFFFFF",
        2.2,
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
                stroke-width="6"
                paint-order="stroke"
            >
                {txt}
            </text>
        </g>
    )
}
