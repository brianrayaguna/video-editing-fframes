//! Multi-aspect parametric safe zones, modular grid systems, reframing, and frame trace telemetry.

use serde::{Deserialize, Serialize};

/// Canonical broadcast & social aspect profiles for parametric reframing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AspectProfile {
    Landscape16x9,
    Portrait9x16,
    Square1x1,
    Portrait4x5,
}

/// Safe rectangle in canvas pixel space with optional lower-right social platform rail inset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SafeZone {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub lower_right_rail_x: Option<f32>,
    pub lower_right_rail_y: Option<f32>,
}

impl SafeZone {
    /// Computes title-safe / platform-UI-safe bounds guaranteed strictly inside `(0..width, 0..height)`.
    pub fn for_aspect(profile: AspectProfile, width: u32, height: u32) -> Self {
        let w = (width.max(2)) as f32;
        let h = (height.max(2)) as f32;
        match profile {
            // Broadcast / YouTube 16:9: 10% title-safe margin
            AspectProfile::Landscape16x9 => Self {
                left: w * 0.10,
                top: h * 0.10,
                right: w * 0.90,
                bottom: h * 0.90,
                lower_right_rail_x: None,
                lower_right_rail_y: None,
            },
            // Reels / Shorts / TikTok 9:16 organic dead-zone ratios (calibrated on 1080x1920)
            AspectProfile::Portrait9x16 => Self {
                left: w * (72.0 / 1080.0),
                top: h * (269.0 / 1920.0),
                right: w * (980.0 / 1080.0),
                bottom: h * (1450.0 / 1920.0),
                lower_right_rail_x: Some(w * (888.0 / 1080.0)),
                lower_right_rail_y: Some(h * (840.0 / 1920.0)),
            },
            AspectProfile::Square1x1 | AspectProfile::Portrait4x5 => Self {
                left: w * 0.08,
                top: h * 0.08,
                right: w * 0.92,
                bottom: h * 0.92,
                lower_right_rail_x: None,
                lower_right_rail_y: None,
            },
        }
    }

    #[inline]
    pub fn max_right_at_y(&self, y: f32) -> f32 {
        match (self.lower_right_rail_x, self.lower_right_rail_y) {
            (Some(rx), Some(ry)) if y >= ry => rx.min(self.right),
            _ => self.right,
        }
    }

    /// Returns `true` when `[x, x+w] x [y, y+h]` stays completely inside safe bounds and clears platform rails.
    pub fn contains_rect(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let r = x + w.max(0.0);
        let b = y + h.max(0.0);
        let right_limit = self.max_right_at_y(y).min(self.max_right_at_y(b));
        x >= self.left && y >= self.top && r <= right_limit && b <= self.bottom
    }
}

/// Parametric modular layout grid nested inside a [`SafeZone`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModularGrid {
    pub safe: SafeZone,
    pub cols: usize,
    pub rows: usize,
    pub gutter: f32,
}

impl ModularGrid {
    pub fn new(safe: SafeZone, cols: usize, rows: usize, gutter: f32) -> Self {
        Self {
            safe,
            cols: cols.max(1),
            rows: rows.max(1),
            gutter: gutter.max(0.0),
        }
    }

    /// Returns `(x, y, width, height)` for zero-indexed `(col, row)`.
    pub fn cell(&self, col: usize, row: usize) -> (f32, f32, f32, f32) {
        let c = col.min(self.cols - 1);
        let r = row.min(self.rows - 1);
        let usable_w = (self.safe.right - self.safe.left
            - self.gutter * ((self.cols - 1) as f32))
            .max(1.0);
        let usable_h = (self.safe.bottom - self.safe.top
            - self.gutter * ((self.rows - 1) as f32))
            .max(1.0);
        let cw = usable_w / (self.cols as f32);
        let ch = usable_h / (self.rows as f32);
        (
            self.safe.left + (c as f32) * (cw + self.gutter),
            self.safe.top + (r as f32) * (ch + self.gutter),
            cw,
            ch,
        )
    }
}

/// Reframes a normalized focal point `(nx, ny)` in `[0, 1]` into a target aspect's safe-zone pixel coordinates.
#[inline]
pub fn reframe_normalized_point(nx: f32, ny: f32, safe: SafeZone) -> (f32, f32) {
    let u = nx.clamp(0.0, 1.0);
    let v = ny.clamp(0.0, 1.0);
    let y = safe.top + (safe.bottom - safe.top) * v;
    let max_x = safe.max_right_at_y(y);
    let x = safe.left + (max_x - safe.left) * u;
    (x, y)
}

/// Computes `(band_y, band_height)` for centering landscape archival media (`media_aspect = w / h`)
/// cleanly inside a vertical canvas over a blurred full-bleed backdrop (avoiding black letterbox bars).
#[inline]
pub fn blurred_letterbox_band(canvas_w: f32, canvas_h: f32, media_aspect: f32) -> (f32, f32) {
    let w = canvas_w.max(1.0);
    let h = canvas_h.max(1.0);
    let aspect = media_aspect.max(0.1);
    let band_h = (w / aspect).min(h);
    let band_y = (h - band_h) * 0.5;
    (band_y, band_h)
}

/// Per-label trace record emitted into `scene_trace.jsonl` for automated craft and contrast QC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabelTrace {
    pub text: String,
    pub plane: String,
    pub bbox: [f64; 4],
    pub skating_px: f64,
    pub kinetic: bool,
    pub is_focal: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Per-frame trace record emitted into `scene_trace.jsonl`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameTrace {
    pub frame: usize,
    pub scene: String,
    pub mechanic: String,
    pub camera_regime: String,
    pub camera_vel_px: f64,
    pub camera_jerk_px: f64,
    pub labels: Vec<LabelTrace>,
}

impl FrameTrace {
    pub fn to_json_line(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_zones_cover_broadcast_16x9_and_social_9x16_dead_zones() {
        let sz16 = SafeZone::for_aspect(AspectProfile::Landscape16x9, 1920, 1080);
        assert!((sz16.left - 192.0).abs() < 1.0 && (sz16.top - 108.0).abs() < 1.0);
        let sz9 = SafeZone::for_aspect(AspectProfile::Portrait9x16, 1080, 1920);
        assert!(!sz9.contains_rect(900.0, 1000.0, 100.0, 60.0));
        let tiny = SafeZone::for_aspect(AspectProfile::Portrait9x16, 360, 640);
        assert!(tiny.left < tiny.right && tiny.top < tiny.bottom);

        let grid = ModularGrid::new(sz16, 4, 2, 24.0);
        let (x, y, w, h) = grid.cell(0, 0);
        assert!(x >= sz16.left && y >= sz16.top && w > 0.0 && h > 0.0);

        let (rx, ry) = reframe_normalized_point(1.0, 0.9, sz9);
        assert!(rx <= sz9.lower_right_rail_x.unwrap() + 1e-3 && ry <= sz9.bottom + 1e-3);
        let (by, bh) = blurred_letterbox_band(1080.0, 1920.0, 16.0 / 9.0);
        assert!((bh - 607.5).abs() < 0.5 && (by - 656.25).abs() < 0.5);
    }
}
