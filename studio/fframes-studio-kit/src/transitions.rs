//! Brand-neutral scene transition evaluators and SVG clipping/mask choreography helpers.

use crate::camera::{clamp01, ease_in_out_cubic};

/// Returns `(outgoing_opacity, incoming_opacity)` for a smooth cross dissolve at progress `t`.
#[inline]
pub fn cross_dissolve_opacities(t: f32) -> (f32, f32) {
    let u = ease_in_out_cubic(f64::from(t)) as f32;
    ((1.0 - u).clamp(0.0, 1.0), u.clamp(0.0, 1.0))
}

/// Returns `(outgoing_opacity, incoming_opacity, black_veil_opacity)` for a dip-to-black transition.
#[inline]
pub fn dip_to_black_opacity(t: f32) -> (f32, f32, f32) {
    let u = clamp01(f64::from(t)) as f32;
    if u < 0.5 {
        let k = u * 2.0;
        (1.0 - k, 0.0, k)
    } else if (u - 0.5).abs() < 1e-6 {
        (0.0, 0.0, 1.0)
    } else {
        let k = (u - 0.5) * 2.0;
        (0.0, k, 1.0 - k)
    }
}

/// Computes horizontal `(fg_offset_px, bg_offset_px)` for a multi-plane parallax slide transition.
#[inline]
pub fn parallax_slide_offsets(t: f32, width: f32, fg_mult: f32, bg_mult: f32) -> (f32, f32) {
    let u = ease_in_out_cubic(f64::from(t)) as f32;
    let base = -u * width.max(0.0);
    (base * fg_mult, base * bg_mult)
}

/// Computes `(scale, outgoing_opacity)` for an optical camera push-through / zoom-through transition.
#[inline]
pub fn push_through_scale_opacity(t: f32, max_scale: f32) -> (f32, f32) {
    let u = ease_in_out_cubic(f64::from(t)) as f32;
    let hi = max_scale.max(1.0);
    let scale = (u * hi.ln()).exp();
    let opacity = (1.0 - u).clamp(0.0, 1.0);
    (scale, opacity)
}

/// Emits an SVG `<clipPath>` performing a clean horizontal or vertical mask reveal wipe.
pub fn mask_reveal_clip(id: &str, x: f32, y: f32, w: f32, h: f32, t: f32) -> String {
    let u = ease_in_out_cubic(f64::from(t)) as f32;
    let rw = (w.max(0.0) * u).max(0.0);
    format!(
        r#"<clipPath id="{id}"><rect x="{x:.2}" y="{y:.2}" width="{rw:.2}" height="{h:.2}" /></clipPath>"#
    )
}

/// Emits an SVG soft-feathered alpha/luma gradient `<mask>` for matte wipe transitions.
pub fn luma_wipe_mask(id: &str, width: f32, height: f32, feather_ratio: f32, t: f32) -> String {
    let u = ease_in_out_cubic(f64::from(t)) as f32;
    let f = feather_ratio.clamp(0.01, 0.5);
    let edge = u * (1.0 + f) - f;
    let s0 = (edge * 100.0).clamp(0.0, 100.0);
    let s1 = ((edge + f) * 100.0).clamp(0.0, 100.0);
    format!(
        r##"<linearGradient id="{id}-grad" x1="0%" y1="0%" x2="100%" y2="0%"><stop offset="{s0:.1}%" stop-color="#FFFFFF" /><stop offset="{s1:.1}%" stop-color="#000000" /></linearGradient><mask id="{id}"><rect x="0" y="0" width="{width:.1}" height="{height:.1}" fill="url(#{id}-grad)" /></mask>"##
    )
}

/// Returns SVG polygon `points` for the left or right half of a slanted diagonal split-screen wipe.
pub fn diagonal_split_polygon(
    split_x_top: f32,
    tilt_dx: f32,
    width: f32,
    height: f32,
    right_side: bool,
) -> String {
    let x_bot = split_x_top + tilt_dx;
    if right_side {
        format!(
            "{split_x_top:.2},0 {width:.2},0 {width:.2},{height:.2} {x_bot:.2},{height:.2}"
        )
    } else {
        format!(
            "0,0 {split_x_top:.2},0 {x_bot:.2},{height:.2} 0,{height:.2}"
        )
    }
}

/// Computes `(cx, cy, radius)` for a sweeping black circular iris chapter wipe across the canvas.
#[inline]
pub fn iris_wipe_circle(t: f32, width: f32, height: f32, right_to_left: bool) -> (f32, f32, f32) {
    let u = clamp01(f64::from(t)) as f32;
    let r = width.hypot(height) * 0.62;
    let start_x = if right_to_left { width + r } else { -r };
    let end_x = if right_to_left { -r } else { width + r };
    let cx = start_x + (end_x - start_x) * ease_in_out_cubic(f64::from(u)) as f32;
    (cx, height * 0.5, r)
}

/// Evaluates geometry for a 3D diagonal page-turn curl sweeping right-to-left across the canvas.
/// Returns `(spine_top_x, spine_bot_x, curled_flap_points, shadow_points, remaining_page_points)`.
pub fn page_curl_geometry(
    t: f32,
    width: f32,
    height: f32,
) -> (f32, f32, String, String, String) {
    let u = ease_in_out_cubic(clamp01(f64::from(t))) as f32;
    let tilt = width * 0.34;
    let top_x = width + tilt * 0.6 - (width + tilt * 1.45) * u;
    let bot_x = top_x - tilt;
    let flap_w = (width * 0.28 * (u * std::f32::consts::PI).sin()).max(0.0);
    let shadow_w = flap_w * 0.52;

    let remaining = format!(
        "0,0 {top_x:.1},0 {bot_x:.1},{height:.1} 0,{height:.1}"
    );
    let flap = format!(
        "{top_x:.1},0 {:.1},0 {:.1},{height:.1} {bot_x:.1},{height:.1}",
        top_x - flap_w,
        bot_x - flap_w * 1.15
    );
    let shadow = format!(
        "{top_x:.1},0 {:.1},0 {:.1},{height:.1} {bot_x:.1},{height:.1}",
        top_x + shadow_w,
        bot_x + shadow_w * 1.15
    );
    (top_x, bot_x, flap, shadow, remaining)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transitions_clamp_out_of_range_and_produce_clean_curves() {
        assert_eq!(cross_dissolve_opacities(-0.5), (1.0, 0.0));
        assert_eq!(cross_dissolve_opacities(1.5), (0.0, 1.0));
        let (a_mid, b_mid, black_mid) = dip_to_black_opacity(0.5);
        assert_eq!((a_mid, b_mid, black_mid), (0.0, 0.0, 1.0));
        let (fg, bg) = parallax_slide_offsets(0.5, 1080.0, 1.25, 0.65);
        assert!(fg.abs() > bg.abs());
        let (sc, op) = push_through_scale_opacity(0.5, 2.4);
        assert!(sc > 1.0 && op > 0.0 && op < 1.0);
        assert!(mask_reveal_clip("m1", 0.0, 0.0, 100.0, 50.0, 0.5).contains("clipPath"));
        assert!(luma_wipe_mask("l1", 1080.0, 1920.0, 0.15, 0.4).contains("linearGradient"));
        let poly = diagonal_split_polygon(500.0, 120.0, 1080.0, 1920.0, true);
        assert!(poly.starts_with("500.00,0 1080.00,0"));
        let (icx, icy, ir) = iris_wipe_circle(0.5, 1080.0, 1920.0, true);
        assert!((icx - 540.0).abs() < 1.0 && (icy - 960.0).abs() < 1.0 && ir > 1000.0);
        let (ptop, pbot, flap, shad, rem) = page_curl_geometry(0.5, 1080.0, 1920.0);
        assert!(ptop > pbot && !flap.is_empty() && !shad.is_empty() && rem.starts_with("0,0 "));
    }
}
