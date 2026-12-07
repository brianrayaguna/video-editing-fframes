//! Geoverum Show Package data, spatial-measurement, and territory-highlight primitives:
//! glowing distance beams, denial X badges, vertical white wipe bars, dimension brackets,
//! and real-polygon territory highlight overlays (flash + tint, 60-deg hatch, crimson isolation).

use fframes::Svgr;

use crate::svg::{
    ShadowedText, blur_filter, clamp_brand_stroke, outlined_line, shadowed_text, transform_trs,
    transform_ts, visible_opacity, visible_scaled_opacity,
};
use crate::theme::{ACCENT_YELLOW, CYAN_GLOW, DISPLAY_FONT, OUTLINE_DARK, STAMP_RED};

/// Configuration for [`distance_beam_callout`]: glowing tapered cyan/white distance beam or
/// double-headed span arrow with rotated parallel dual-unit labels (`2,440 km`, `745 mi / 1,200 km`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistanceBeamSpec<'a> {
    pub id_suffix: &'a str,
    pub start: (f32, f32),
    pub end: (f32, f32),
    pub primary_label: &'a str,
    pub secondary_label: Option<&'a str>,
    pub beam_hex: &'a str,
    pub label_hex: &'a str,
    pub double_headed: bool,
    pub font_size: f32,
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
            label_hex: ACCENT_YELLOW,
            double_headed: false,
            font_size: 46.0,
            progress: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a glowing distance beam or double-headed span arrow with parallel rotated metric copy.
pub fn distance_beam_callout(spec: &DistanceBeamSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    let p = spec.progress.clamp(0.0, 1.0);
    if p <= 0.01 {
        return Svgr::empty();
    }
    let dx = spec.end.0 - spec.start.0;
    let dy = spec.end.1 - spec.start.1;
    let len = (dx * dx + dy * dy).sqrt().max(1e-4);
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let cur_x = spec.start.0 + dx * p;
    let cur_y = spec.start.1 + dy * p;

    let gid = format!("gv-bm-gl-{}", spec.id_suffix);
    let gurl = format!("url(#{gid})");
    let gdef = blur_filter(gid, 9.0, "-40%", "-40%", "180%", "180%");

    let head_at = |tip_x: f32, tip_y: f32, dir_x: f32, dir_y: f32| {
        let hs = 18.0_f32;
        let bx = tip_x - dir_x * hs;
        let by = tip_y - dir_y * hs;
        let d = format!(
            "M{tip_x:.1},{tip_y:.1} L{:.1},{:.1} L{:.1},{:.1} Z",
            bx + px * (hs * 0.55),
            by + py * (hs * 0.55),
            bx - px * (hs * 0.55),
            by - py * (hs * 0.55),
        );
        fframes::svgr!(<path d={d} fill="#FFFFFF" />)
    };
    let end_head = (p > 0.25).then(|| head_at(cur_x, cur_y, ux, uy));
    let start_head = (spec.double_headed && p > 0.25).then(|| head_at(spec.start.0, spec.start.1, -ux, -uy));

    let raw_deg = dy.atan2(dx).to_degrees();
    let label_deg = if raw_deg > 90.0 {
        raw_deg - 180.0
    } else if raw_deg < -90.0 {
        raw_deg + 180.0
    } else {
        raw_deg
    };
    let mid_x = f32::midpoint(spec.start.0, cur_x);
    let mid_y = f32::midpoint(spec.start.1, cur_y);
    let ltf = transform_trs(mid_x, mid_y, label_deg, 1.0);
    let label_op = ((p - 0.30) / 0.35).clamp(0.0, 1.0);
    let prim = spec.primary_label.trim();
    let sec = spec.secondary_label.map(str::trim).filter(|s| !s.is_empty());
    let sw = clamp_brand_stroke((spec.font_size * 0.042).clamp(1.2, 2.2));
    let labels = (label_op > 0.01 && (!prim.is_empty() || sec.is_some())).then(|| {
        let p_node = (!prim.is_empty()).then(|| {
            shadowed_text(&ShadowedText {
                font_weight: "900",
                fill_hex: spec.label_hex,
                stroke_width: sw,
                shadow_dy: 3.0,
                ..ShadowedText::new(prim, 0.0, -18.0, spec.font_size)
            })
        });
        let s_node = sec.map(|s| {
            shadowed_text(&ShadowedText {
                font_weight: "800",
                fill_hex: "#FFFFFF",
                stroke_width: clamp_brand_stroke(1.8),
                shadow_dy: 3.0,
                ..ShadowedText::new(s, 0.0, spec.font_size * 0.85 + 8.0, spec.font_size * 0.78)
            })
        });
        fframes::svgr!(<g transform={ltf} opacity={label_op}>{p_node}{s_node}</g>)
    });
    let bhex = spec.beam_hex.to_owned();

    fframes::svgr!(
        <g opacity={op}>
            <defs>{gdef}</defs>
            <line x1={spec.start.0} y1={spec.start.1} x2={cur_x} y2={cur_y} stroke={bhex.clone()} stroke-width="16" stroke-linecap="round" opacity="0.62" filter={gurl} />
            <line x1={spec.start.0} y1={spec.start.1} x2={cur_x} y2={cur_y} stroke={bhex.clone()} stroke-width="7.5" stroke-linecap="round" opacity="0.92" />
            <line x1={spec.start.0} y1={spec.start.1} x2={cur_x} y2={cur_y} stroke="#FFFFFF" stroke-width="3.2" stroke-linecap="round" opacity="0.96" />
            <circle cx={spec.start.0} cy={spec.start.1} r="7.5" fill={bhex} opacity="0.88" />
            <circle cx={spec.start.0} cy={spec.start.1} r="3.6" fill="#FFFFFF" />
            {start_head}
            {end_head}
            {labels}
        </g>
    )
}

/// Configuration for [`denial_x_badge`]: glowing crimson X badge for border refusals and blocked links.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DenialBadgeSpec<'a> {
    pub id_suffix: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub radius: f32,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> DenialBadgeSpec<'a> {
    pub const fn new(id_suffix: &'a str, cx: f32, cy: f32) -> Self {
        Self {
            id_suffix,
            cx,
            cy,
            radius: 44.0,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a glowing crimson denial X badge.
pub fn denial_x_badge(spec: &DenialBadgeSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    let r = spec.radius.max(12.0);
    let arm = r * 0.44;
    let gid = format!("gv-dx-gl-{}", spec.id_suffix);
    let gurl = format!("url(#{gid})");
    let gdef = blur_filter(gid, r * 0.42, "-80%", "-80%", "260%", "260%");
    let tf = transform_ts(spec.cx, spec.cy, spec.scale);
    let sw = (r * 0.16).clamp(3.0, 10.0);

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>{gdef}</defs>
            <circle cx="0" cy="0" r={r * 1.45} fill={STAMP_RED} opacity="0.58" filter={gurl} />
            <circle cx="0" cy="0" r={r} fill={STAMP_RED} stroke="#FFFFFF" stroke-width="3.0" />
            <line x1={-arm} y1={-arm} x2={arm} y2={arm} stroke="#FFFFFF" stroke-width={sw} stroke-linecap="round" />
            <line x1={arm} y1={-arm} x2={-arm} y2={arm} stroke="#FFFFFF" stroke-width={sw} stroke-linecap="round" />
        </g>
    )
}

/// Renders Geoverum's 8-frame pure-white vertical wipe bar sweeping across the full canvas height.
pub fn vertical_wipe_bar(x: f32, height: f32, bar_width: f32, opacity: f32) -> Svgr<'static> {
    let Some(op) = visible_opacity(opacity) else {
        return Svgr::empty();
    };
    let w = bar_width.max(4.0);
    fframes::svgr!(
        <g opacity={op}>
            <rect x={x - w * 0.5 - 6.0} y="0" width={w + 12.0} height={height} fill="#FFFFFF" opacity="0.28" />
            <rect x={x - w * 0.5} y="0" width={w} height={height} fill="#FFFFFF" />
        </g>
    )
}

/// Configuration for [`dimension_bracket_odometer`]: dual-unit measurement bracket with stroke `<= 2.5 px`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DimensionBracketSpec<'a> {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub bracket_y: f32,
    pub value_text: &'a str,
    pub unit_text: &'a str,
    pub secondary_paren: Option<&'a str>,
    pub value_color: &'a str,
    pub value_font_size: f32,
    pub unit_font_size: f32,
    pub progress: f32,
    pub opacity: f32,
}

impl<'a> DimensionBracketSpec<'a> {
    pub const fn new(
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        bracket_y: f32,
        value_text: &'a str,
        unit_text: &'a str,
    ) -> Self {
        Self {
            x1,
            y1,
            x2,
            y2,
            bracket_y,
            value_text,
            unit_text,
            secondary_paren: None,
            value_color: ACCENT_YELLOW,
            value_font_size: 56.0,
            unit_font_size: 40.0,
            progress: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a crisp horizontal/vertical measurement bracket with yellow dual-unit odometer readout.
pub fn dimension_bracket_odometer(spec: &DimensionBracketSpec<'_>) -> Svgr<'static> {
    let val = spec.value_text.trim();
    let unit = spec.unit_text.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    let p = spec.progress.clamp(0.0, 1.0);
    if p <= 0.01 || (val.is_empty() && unit.is_empty()) {
        return Svgr::empty();
    }
    let mid_x = f32::midpoint(spec.x1, spec.x2);
    let cur_x1 = mid_x + (spec.x1 - mid_x) * p;
    let cur_x2 = mid_x + (spec.x2 - mid_x) * p;
    let bar = outlined_line((cur_x1, spec.bracket_y), (cur_x2, spec.bracket_y), 4.2, 0.55, "#FFFFFF", 2.2, 0.95);
    let drop_l = outlined_line((spec.x1, spec.bracket_y), (spec.x1, spec.y1), 3.6, 0.45, "#FFFFFF", 1.8, 0.85);
    let drop_r = outlined_line((spec.x2, spec.bracket_y), (spec.x2, spec.y2), 3.6, 0.45, "#FFFFFF", 1.8, 0.85);

    let text_op = ((p - 0.25) / 0.35).clamp(0.0, 1.0);
    let unit_str = if unit.is_empty() { String::new() } else { format!(" {unit}") };
    let val_col = spec.value_color.to_owned();
    let sw = clamp_brand_stroke((spec.value_font_size * 0.038).clamp(1.2, 2.2));
    let label_y = spec.bracket_y - 22.0;
    let sec_node = spec
        .secondary_paren
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            shadowed_text(&ShadowedText {
                font_weight: "800",
                fill_hex: "#FFFFFF",
                stroke_width: clamp_brand_stroke(1.6),
                shadow_dy: 2.5,
                ..ShadowedText::new(s, mid_x, label_y + spec.unit_font_size * 1.15, spec.unit_font_size * 0.82)
            })
        });

    fframes::svgr!(
        <g opacity={op}>
            {drop_l}
            {drop_r}
            {bar}
            <circle cx={spec.x1} cy={spec.y1} r="5" fill="#FFFFFF" stroke={OUTLINE_DARK} stroke-width="1.5" />
            <circle cx={spec.x2} cy={spec.y2} r="5" fill="#FFFFFF" stroke={OUTLINE_DARK} stroke-width="1.5" />
            <g opacity={text_op}>
                <text
                    x={mid_x}
                    y={label_y + 3.0}
                    text-anchor="middle"
                    font-family={DISPLAY_FONT}
                    font-size={spec.value_font_size}
                    font-weight="900"
                    fill="#000000"
                    fill-opacity="0.62"
                >
                    {val.to_owned()}
                    <tspan font-size={spec.unit_font_size}>{unit_str.clone()}</tspan>
                </text>
                <text
                    x={mid_x}
                    y={label_y}
                    text-anchor="middle"
                    font-family={DISPLAY_FONT}
                    font-size={spec.value_font_size}
                    font-weight="900"
                    fill={val_col}
                    stroke={OUTLINE_DARK}
                    stroke-opacity="0.78"
                    stroke-width={sw}
                    stroke-linejoin="round"
                    paint-order="stroke"
                >
                    {val.to_owned()}
                    <tspan fill="#FFFFFF" font-size={spec.unit_font_size}>{unit_str}</tspan>
                </text>
                {sec_node}
            </g>
        </g>
    )
}

/// Visual treatment for [`territory_highlight_overlay`] applied to a real `GeoJSON` SVG path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TerritoryHighlightStyle<'a> {
    /// World A signature: 5-frame bright-white flash settling into translucent tint + crisp white border.
    FlashAndTint {
        fill_hex: &'a str,
        fill_opacity: f32,
        /// `1.0` on flash impact decaying to `0.0` over ~5 frames.
        flash_progress: f32,
    },
    /// World A signature: transparent 60-degree diagonal hatch clipped to the real polygon + outer bloom.
    DiagonalHatch {
        hatch_hex: &'a str,
        bloom_hex: &'a str,
        spacing: f32,
    },
    /// Crimson landlocked / blocked isolation rim with glowing red shoreline contour.
    CrimsonIsolation,
}

/// Configuration for [`territory_highlight_overlay`], wrapping real projected `GeoJSON` polygon paths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerritoryHighlightSpec<'a> {
    pub id_suffix: &'a str,
    pub path_d: &'a str,
    pub style: TerritoryHighlightStyle<'a>,
    pub border_width: f32,
    pub opacity: f32,
}

impl<'a> TerritoryHighlightSpec<'a> {
    pub const fn new(id_suffix: &'a str, path_d: &'a str, style: TerritoryHighlightStyle<'a>) -> Self {
        Self {
            id_suffix,
            path_d,
            style,
            border_width: 2.2,
            opacity: 1.0,
        }
    }
}

/// Renders a real projected `GeoJSON` territory polygon with Geoverum's World A or Isolation grammar.
pub fn territory_highlight_overlay(spec: &TerritoryHighlightSpec<'_>) -> Svgr<'static> {
    let d = spec.path_d.trim();
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    if d.is_empty() {
        return Svgr::empty();
    }
    let bw = clamp_brand_stroke(spec.border_width);
    let path_str = d.to_owned();

    match spec.style {
        TerritoryHighlightStyle::FlashAndTint {
            fill_hex,
            fill_opacity,
            flash_progress,
        } => {
            let fp = flash_progress.clamp(0.0, 1.0);
            let fhex = fill_hex.to_owned();
            let flash_layer = (fp > 0.01).then(|| {
                fframes::svgr!(<path d={path_str.clone()} fill="#FFFFFF" fill-opacity={fp * 0.85} />)
            });
            fframes::svgr!(
                <g opacity={op}>
                    <path d={path_str.clone()} fill={fhex} fill-opacity={fill_opacity.clamp(0.0, 1.0)} />
                    {flash_layer}
                    <path
                        d={path_str}
                        fill="none"
                        stroke="#FFFFFF"
                        stroke-opacity="0.92"
                        stroke-width={bw}
                        stroke-linejoin="round"
                    />
                </g>
            )
        }
        TerritoryHighlightStyle::DiagonalHatch {
            hatch_hex,
            bloom_hex,
            spacing,
        } => {
            let pid = format!("gv-th-pat-{}", spec.id_suffix);
            let purl = format!("url(#{pid})");
            let gid = format!("gv-th-gl-{}", spec.id_suffix);
            let gurl = format!("url(#{gid})");
            let sp = spacing.max(8.0);
            let hhex = hatch_hex.to_owned();
            let bhex = bloom_hex.to_owned();
            let gdef = blur_filter(gid, 6.0, "-20%", "-20%", "140%", "140%");
            fframes::svgr!(
                <g opacity={op}>
                    <defs>
                        {gdef}
                        <pattern id={pid} width={sp} height={sp} patternUnits="userSpaceOnUse" patternTransform="rotate(60)">
                            <line x1="0" y1="0" x2="0" y2={sp} stroke={hhex} stroke-width="2.0" stroke-opacity="0.72" />
                        </pattern>
                    </defs>
                    <path d={path_str.clone()} fill="none" stroke={bhex} stroke-width="6.0" stroke-opacity="0.55" filter={gurl} />
                    <path d={path_str.clone()} fill={purl} />
                    <path d={path_str} fill="none" stroke="#FFFFFF" stroke-opacity="0.90" stroke-width={bw} stroke-linejoin="round" />
                </g>
            )
        }
        TerritoryHighlightStyle::CrimsonIsolation => {
            let gid = format!("gv-th-iso-{}", spec.id_suffix);
            let gurl = format!("url(#{gid})");
            let gdef = blur_filter(gid, 9.0, "-30%", "-30%", "160%", "160%");
            fframes::svgr!(
                <g opacity={op}>
                    <defs>{gdef}</defs>
                    <path d={path_str.clone()} fill={STAMP_RED} fill-opacity="0.24" />
                    <path d={path_str.clone()} fill="none" stroke={STAMP_RED} stroke-width="10.0" stroke-opacity="0.72" filter={gurl} />
                    <path d={path_str} fill="none" stroke="#FF6B73" stroke-width={bw} stroke-linejoin="round" />
                </g>
            )
        }
    }
}
