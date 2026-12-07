//! Brand-neutral SVG graphic **Craft Primitives** (dividers, hatch patterns, tracking display
//! titles, and scrolling film-strip frames). All palette, font, and geometry parameters are
//! supplied by the caller or **Brand** **Show Package**.

use fframes::Svgr;

/// Parameters for a crisp vertical or horizontal split-screen divider bar with grounded shadow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitDividerSpec<'a> {
    pub position_px: f32,
    pub span_px: f32,
    pub vertical: bool,
    pub stroke_width: f32,
    pub stroke_hex: &'a str,
    pub shadow_opacity: f32,
    pub opacity: f32,
}

impl Default for SplitDividerSpec<'static> {
    fn default() -> Self {
        Self {
            position_px: 540.0,
            span_px: 1920.0,
            vertical: true,
            stroke_width: 4.0,
            stroke_hex: "#FFFFFF",
            shadow_opacity: 0.48,
            opacity: 1.0,
        }
    }
}

/// Renders a crisp vertical or horizontal split-screen divider bar with subtle edge drop shadow.
pub fn split_divider(spec: &SplitDividerSpec<'_>) -> Svgr<'static> {
    let op = spec.opacity.clamp(0.0, 1.0);
    if op <= 0.001 {
        return Svgr::empty();
    }
    let sw = spec.stroke_width.max(1.5);
    let shadow_op = spec.shadow_opacity.clamp(0.0, 1.0);
    let stroke = spec.stroke_hex.to_owned();
    let (x1, y1, x2, y2) = if spec.vertical {
        (spec.position_px, 0.0, spec.position_px, spec.span_px)
    } else {
        (0.0, spec.position_px, spec.span_px, spec.position_px)
    };

    fframes::svgr!(
        <g opacity={op}>
            <line
                x1={x1}
                y1={y1}
                x2={x2}
                y2={y2}
                stroke="#000000"
                stroke-opacity={shadow_op}
                stroke-width={sw + 6.0}
            />
            <line
                x1={x1}
                y1={y1}
                x2={x2}
                y2={y2}
                stroke={stroke}
                stroke-width={sw}
            />
        </g>
    )
}

/// Parameters for a reusable diagonal-hatch SVG `<pattern>`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiagonalHatchSpec<'a> {
    pub pattern_id: &'a str,
    pub base_hex: &'a str,
    pub pitch_px: f32,
    pub rotate_deg: f32,
    pub stripe_opacity: f32,
}

/// Emits a parameterized diagonal-hatch SVG `<pattern>` for map overlays or graphic fills.
pub fn diagonal_hatch_pattern(spec: &DiagonalHatchSpec<'_>) -> Svgr<'static> {
    let pid = spec.pattern_id.to_owned();
    let base = spec.base_hex.to_owned();
    let pitch = spec.pitch_px.max(2.0);
    let half = pitch * 0.5;
    let sop = spec.stripe_opacity.clamp(0.0, 1.0);
    let tf = format!("rotate({:.2})", spec.rotate_deg);

    fframes::svgr!(
        <pattern
            id={pid}
            width={pitch}
            height={pitch}
            patternUnits="userSpaceOnUse"
            patternTransform={tf}
        >
            <rect width={pitch} height={pitch} fill={base} />
            <line x1="0" y1="0" x2="0" y2={pitch} stroke="#000000" stroke-opacity={sop * 0.62} stroke-width="2.2" />
            <line x1={half} y1="0" x2={half} y2={pitch} stroke="#FFFFFF" stroke-opacity={sop * 0.38} stroke-width="1.4" />
        </pattern>
    )
}

/// Parameters for a centered kinetic display title with configurable letter-spacing and shadow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackingTitleSpec<'a> {
    pub label: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub font_family: &'a str,
    pub font_size: f32,
    pub font_weight: u16,
    pub letter_spacing_px: f32,
    pub scale: f32,
    pub fill_hex: &'a str,
    pub shadow_opacity: f32,
    pub opacity: f32,
}

/// Renders a centered display title driven by tracking-collapse motion evaluators.
pub fn tracking_collapse_title(spec: &TrackingTitleSpec<'_>) -> Svgr<'static> {
    let op = spec.opacity.clamp(0.0, 1.0);
    if op <= 0.001 || spec.scale <= 0.01 || spec.label.is_empty() {
        return Svgr::empty();
    }
    let tf = format!("translate({:.1} {:.1}) scale({:.4})", spec.cx, spec.cy, spec.scale);
    let ff = spec.font_family.to_owned();
    let fw = spec.font_weight.to_string();
    let fill = spec.fill_hex.to_owned();
    let shadow_op = spec.shadow_opacity.clamp(0.0, 1.0);
    let txt_s = spec.label.to_owned();
    let txt_m = spec.label.to_owned();

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <text
                x="5"
                y="9"
                text-anchor="middle"
                font-family={ff.clone()}
                font-size={spec.font_size}
                font-weight={fw.clone()}
                letter-spacing={spec.letter_spacing_px}
                fill="#000000"
                fill-opacity={shadow_op}
            >
                {txt_s}
            </text>
            <text
                x="0"
                y="0"
                text-anchor="middle"
                font-family={ff}
                font-size={spec.font_size}
                font-weight={fw}
                letter-spacing={spec.letter_spacing_px}
                fill={fill}
            >
                {txt_m}
            </text>
        </g>
    )
}

/// Parameters for scrolling 35mm-style vertical sprocket film-strip rails.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SprocketFrameSpec<'a> {
    pub width: f32,
    pub height: f32,
    pub scroll_y_px: f32,
    pub rail_width: f32,
    pub pitch_px: f32,
    pub rail_hex: &'a str,
    pub hole_hex: &'a str,
    pub opacity: f32,
}

impl Default for SprocketFrameSpec<'static> {
    fn default() -> Self {
        Self {
            width: 1080.0,
            height: 1920.0,
            scroll_y_px: 0.0,
            rail_width: 104.0,
            pitch_px: 128.0,
            rail_hex: "#08070B",
            hole_hex: "#F2F0EA",
            opacity: 1.0,
        }
    }
}

/// Renders scrolling vertical film-strip sprocket rails and moving frame gate bar.
pub fn film_strip_sprocket_frame(spec: &SprocketFrameSpec<'_>) -> Svgr<'static> {
    let op = spec.opacity.clamp(0.0, 1.0);
    if op <= 0.001 {
        return Svgr::empty();
    }
    let rail_w = spec.rail_width.max(24.0);
    let pitch = spec.pitch_px.max(32.0);
    let hole_w = (rail_w * 0.5).clamp(12.0, rail_w - 8.0);
    let hole_h = (pitch * 0.5625).clamp(12.0, pitch - 12.0);
    let hole_pad = (rail_w - hole_w) * 0.5;
    let offset = spec.scroll_y_px.rem_euclid(pitch);
    let count = ((spec.height / pitch).ceil() as i32) + 2;
    let rail_col = spec.rail_hex.to_owned();
    let hole_col = spec.hole_hex.to_owned();
    let holes: Vec<Svgr<'static>> = (-1..count)
        .map(|i| {
            let hy = (i as f32) * pitch - offset;
            let hc = hole_col.clone();
            fframes::svgr!(
                <g>
                    <rect x={hole_pad} y={hy} width={hole_w} height={hole_h} rx="7" fill={hc.clone()} fill-opacity="0.92" />
                    <rect x={spec.width - rail_w + hole_pad} y={hy} width={hole_w} height={hole_h} rx="7" fill={hc} fill-opacity="0.92" />
                </g>
            )
        })
        .collect();
    let frame_bar_y = (spec.scroll_y_px * 1.4).rem_euclid(spec.height.max(1.0));

    fframes::svgr!(
        <g opacity={op}>
            <rect x="0" y="0" width={rail_w} height={spec.height} fill={rail_col.clone()} />
            <rect x={spec.width - rail_w} y="0" width={rail_w} height={spec.height} fill={rail_col.clone()} />
            <rect x={rail_w} y={frame_bar_y - 26.0} width={(spec.width - rail_w * 2.0).max(0.0)} height="52" fill={rail_col} fill-opacity="0.86" />
            {holes}
        </g>
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_non_empty(svgr: Svgr<'_>) {
        assert_ne!(svgr.as_subtree().len(), 0);
    }

    fn assert_empty(svgr: Svgr<'_>) {
        assert_eq!(svgr.as_subtree().len(), 0);
    }

    #[test]
    fn neutral_graphics_primitives_render_valid_svgr_and_respect_zero_opacity() {
        assert_non_empty(split_divider(&SplitDividerSpec::default()));
        assert_empty(split_divider(&SplitDividerSpec {
            opacity: 0.0,
            ..Default::default()
        }));

        assert_non_empty(diagonal_hatch_pattern(&DiagonalHatchSpec {
            pattern_id: "h1",
            base_hex: "#2E5FD8",
            pitch_px: 8.0,
            rotate_deg: 20.0,
            stripe_opacity: 0.25,
        }));

        assert_non_empty(tracking_collapse_title(&TrackingTitleSpec {
            label: "NORTH",
            cx: 540.0,
            cy: 960.0,
            font_family: "DM Sans",
            font_size: 96.0,
            font_weight: 900,
            letter_spacing_px: 12.0,
            scale: 1.0,
            fill_hex: "#FFFFFF",
            shadow_opacity: 0.5,
            opacity: 1.0,
        }));

        assert_non_empty(film_strip_sprocket_frame(&SprocketFrameSpec {
            scroll_y_px: 240.0,
            ..Default::default()
        }));
    }
}
