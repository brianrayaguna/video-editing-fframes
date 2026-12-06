//! Kinetic typography helpers, WCAG 2.1 contrast, colorblind safety (Viénot CVD simulation),
//! balanced rag-control line wrapping, i18n text expansion, and legibility scrims.

use crate::camera::ease_out_expo;

#[inline]
fn srgb_to_linear(channel: u8) -> f32 {
    let c = f32::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(v: f32) -> u8 {
    let c = v.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// WCAG 2.1 relative luminance in `[0.0, 1.0]`.
#[inline]
pub fn relative_luminance(rgb: (u8, u8, u8)) -> f32 {
    0.2126 * srgb_to_linear(rgb.0)
        + 0.7152 * srgb_to_linear(rgb.1)
        + 0.0722 * srgb_to_linear(rgb.2)
}

/// WCAG 2.1 contrast ratio in `[1.0, 21.0]`.
#[inline]
pub fn contrast_ratio(rgb_a: (u8, u8, u8), rgb_b: (u8, u8, u8)) -> f32 {
    let la = relative_luminance(rgb_a);
    let lb = relative_luminance(rgb_b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Color vision deficiency simulation modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CvdKind {
    Deuteranopia,
    Protanopia,
    Tritanopia,
}

/// Simulates color vision deficiency in linearized sRGB using Viénot (1999) projection matrices.
pub fn simulate_cvd(rgb: (u8, u8, u8), kind: CvdKind) -> (u8, u8, u8) {
    let r = srgb_to_linear(rgb.0);
    let g = srgb_to_linear(rgb.1);
    let b = srgb_to_linear(rgb.2);
    let (nr, ng, nb) = match kind {
        CvdKind::Deuteranopia => (
            0.29031 * r + 0.70969 * g,
            0.29031 * r + 0.70969 * g,
            -0.02197 * r + 0.02197 * g + b,
        ),
        CvdKind::Protanopia => (
            0.11238 * r + 0.88762 * g,
            0.11238 * r + 0.88762 * g,
            0.00401 * r - 0.00401 * g + b,
        ),
        CvdKind::Tritanopia => (
            0.967 * r + 0.033 * g,
            0.0 * r + 0.733 * g + 0.267 * b,
            0.0 * r + 0.183 * g + 0.817 * b,
        ),
    };
    (linear_to_srgb(nr), linear_to_srgb(ng), linear_to_srgb(nb))
}

/// Converts sRGB into approximate CIE Lab `(L*, a*, b*)` (D65) for perceptual distance checks.
fn rgb_to_lab(rgb: (u8, u8, u8)) -> (f32, f32, f32) {
    let r = srgb_to_linear(rgb.0);
    let g = srgb_to_linear(rgb.1);
    let b = srgb_to_linear(rgb.2);
    let x = (0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.95047;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b;
    let z = (0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b) / 1.08883;
    let f = |t: f32| {
        if t > 0.008_856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

fn delta_e_76(a: (u8, u8, u8), b: (u8, u8, u8)) -> f32 {
    let (la, aa, ba) = rgb_to_lab(a);
    let (lb, ab, bb) = rgb_to_lab(b);
    ((la - lb).powi(2) + (aa - ab).powi(2) + (ba - bb).powi(2)).sqrt()
}

/// Returns `true` if every distinct pair in `palette` remains perceptually separated (`>= min_delta_e`)
/// under Deuteranopia, Protanopia, and Tritanopia.
pub fn is_palette_colorblind_safe(palette: &[(u8, u8, u8)], min_delta_e: f32) -> bool {
    let thresh = min_delta_e.max(0.0);
    for i in 0..palette.len() {
        for j in (i + 1)..palette.len() {
            for kind in [CvdKind::Deuteranopia, CvdKind::Protanopia, CvdKind::Tritanopia] {
                let ca = simulate_cvd(palette[i], kind);
                let cb = simulate_cvd(palette[j], kind);
                if delta_e_76(ca, cb) < thresh {
                    return false;
                }
            }
        }
    }
    true
}

/// Deterministic balanced ragged-right line breaker respecting `max_chars` and `max_lines`.
pub fn rag_wrap_lines(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() || max_lines == 0 {
        return Vec::new();
    }
    let limit = max_chars.max(1);
    if max_lines == 1 {
        return vec![words.join(" ")];
    }

    // Greedy count to see if text fits on one line
    let full = words.join(" ");
    if full.chars().count() <= limit {
        return vec![full];
    }

    // For 2 lines, find split minimizing |len(line1) - len(line2)| while honoring limit when possible
    if max_lines == 2 && words.len() >= 2 {
        let mut best_split = 1usize;
        let mut best_cost = usize::MAX;
        for split in 1..words.len() {
            let l1 = words[..split].join(" ");
            let l2 = words[split..].join(" ");
            let c1 = l1.chars().count();
            let c2 = l2.chars().count();
            let overflow = c1.saturating_sub(limit) + c2.saturating_sub(limit);
            let imbalance = c1.abs_diff(c2);
            let cost = overflow * 1000 + imbalance;
            if cost < best_cost {
                best_cost = cost;
                best_split = split;
            }
        }
        return vec![words[..best_split].join(" "), words[best_split..].join(" ")];
    }

    // General multi-line greedy balanced wrap
    let total_chars = full.chars().count();
    let target_len = (total_chars.div_ceil(max_lines)).min(limit);
    let mut lines = Vec::new();
    let mut cur = String::new();
    for w in words {
        let candidate_len = if cur.is_empty() {
            w.chars().count()
        } else {
            cur.chars().count() + 1 + w.chars().count()
        };
        if !cur.is_empty() && candidate_len > target_len && lines.len() + 1 < max_lines {
            lines.push(cur);
            cur = w.to_string();
        } else {
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(w);
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Applies the +30% internationalization (i18n) text expansion buffer for localization-safe layout.
#[inline]
pub fn i18n_expanded_width(base_width_px: f32) -> f32 {
    base_width_px.max(0.0) * 1.30
}

/// Renders a clean SVG gradient scrim backing for figure-ground text legibility.
pub fn render_gradient_scrim(
    id: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    max_opacity: f32,
    top_to_bottom: bool,
) -> String {
    let op = max_opacity.clamp(0.0, 1.0);
    let (y1, y2) = if top_to_bottom {
        ("0%", "100%")
    } else {
        ("100%", "0%")
    };
    format!(
        r##"<linearGradient id="{id}" x1="0%" y1="{y1}" x2="0%" y2="{y2}"><stop offset="0%" stop-color="#000000" stop-opacity="{op:.3}" /><stop offset="100%" stop-color="#000000" stop-opacity="0" /></linearGradient><rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="url(#{id})" />"##
    )
}

/// Computes `(translate_y_px, opacity)` for a masked baseline slide kinetic text reveal.
#[inline]
pub fn kinetic_baseline_reveal(t: f32, travel_px: f32) -> (f32, f32) {
    let u = ease_out_expo(f64::from(t)) as f32;
    let dy = travel_px.max(0.0) * (1.0 - u);
    let op = (t.clamp(0.0, 1.0) * 3.0).clamp(0.0, 1.0);
    (dy, op)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wcag_contrast_cvd_and_rag_wrap_edge_cases() {
        assert!((contrast_ratio((255, 255, 255), (0, 0, 0)) - 21.0).abs() < 0.01);
        assert!((contrast_ratio((120, 120, 120), (120, 120, 120)) - 1.0).abs() < 1e-4);
        assert!(!is_palette_colorblind_safe(&[(220, 40, 40), (40, 180, 40)], 15.0));
        assert!(is_palette_colorblind_safe(&[(0, 114, 178), (230, 159, 0)], 15.0));

        assert_eq!(rag_wrap_lines("", 20, 2), Vec::<String>::new());
        let wrapped = rag_wrap_lines("This sentence balances cleanly across two lines", 28, 2);
        assert_eq!(wrapped.len(), 2);
        assert!((wrapped[0].len() as isize - wrapped[1].len() as isize).abs() <= 8);
        assert!((i18n_expanded_width(200.0) - 260.0).abs() < 1e-4);
        assert!(render_gradient_scrim("scrim1", 0.0, 0.0, 1080.0, 300.0, 0.7, true).contains("linearGradient"));
        let (dy0, op0) = kinetic_baseline_reveal(0.0, 40.0);
        let (dy1, op1) = kinetic_baseline_reveal(1.0, 40.0);
        assert!((dy0 - 40.0).abs() < 1e-3 && op0 == 0.0 && dy1.abs() < 1e-3 && op1 == 1.0);
    }
}
