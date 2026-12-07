//! Private SVG construction helpers shared across `geoverum-kit` Show Package modules.

use fframes::Svgr;

use crate::theme::OUTLINE_DARK;

/// Clamps `opacity` to `[0.0, 1.0]` and returns `None` when effectively invisible.
#[inline]
pub(crate) fn visible_opacity(opacity: f32) -> Option<f32> {
    let op = opacity.clamp(0.0, 1.0);
    (op > 0.001).then_some(op)
}

/// Returns clamped opacity only when both opacity and scale are visibly non-zero.
#[inline]
pub(crate) fn visible_scaled_opacity(opacity: f32, scale: f32) -> Option<f32> {
    (scale > 0.01).then(|| visible_opacity(opacity)).flatten()
}

/// Formats `translate(x y) scale(s)`.
#[inline]
pub(crate) fn transform_ts(x: f32, y: f32, scale: f32) -> String {
    format!("translate({x:.1} {y:.1}) scale({scale:.4})")
}

/// Formats `translate(x y) rotate(deg) scale(s)`.
#[inline]
pub(crate) fn transform_trs(x: f32, y: f32, rotate_deg: f32, scale: f32) -> String {
    format!("translate({x:.1} {y:.1}) rotate({rotate_deg:.2}) scale({scale:.4})")
}

/// Renders a two-pass rounded leader/pointer segment (dark contrast underlay + foreground stroke).
pub(crate) fn outlined_line(
    start: (f32, f32),
    end: (f32, f32),
    underlay_width: f32,
    underlay_opacity: f32,
    fg_hex: &str,
    fg_width: f32,
    fg_opacity: f32,
) -> Svgr<'static> {
    let fg = fg_hex.to_owned();
    fframes::svgr!(
        <g>
            <line
                x1={start.0}
                y1={start.1}
                x2={end.0}
                y2={end.1}
                stroke={OUTLINE_DARK}
                stroke-opacity={underlay_opacity}
                stroke-width={underlay_width}
                stroke-linecap="round"
            />
            <line
                x1={start.0}
                y1={start.1}
                x2={end.0}
                y2={end.1}
                stroke={fg}
                stroke-opacity={fg_opacity}
                stroke-width={fg_width}
                stroke-linecap="round"
            />
        </g>
    )
}
