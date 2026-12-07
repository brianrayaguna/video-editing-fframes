//! Cartographic vector LOD simplification (Douglas-Peucker) and scale-honest data visualization axes.

fn perpendicular_distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let denom = dx.hypot(dy);
    if denom < 1e-12 {
        return (p.0 - a.0).hypot(p.1 - a.1);
    }
    ((dy * p.0 - dx * p.1 + b.0 * a.1 - b.1 * a.0).abs()) / denom
}

fn dp_recursive(points: &[(f64, f64)], eps: f64, out: &mut Vec<(f64, f64)>) {
    if points.len() <= 2 {
        out.extend_from_slice(points);
        return;
    }
    let first = points[0];
    let last = points[points.len() - 1];
    let mut max_dist = -1.0_f64;
    let mut max_idx = 0usize;
    for (idx, &pt) in points.iter().enumerate().skip(1).take(points.len() - 2) {
        let d = perpendicular_distance(pt, first, last);
        if d > max_dist {
            max_dist = d;
            max_idx = idx;
        }
    }
    if max_dist > eps {
        let mut left = Vec::new();
        let mut right = Vec::new();
        dp_recursive(&points[..=max_idx], eps, &mut left);
        dp_recursive(&points[max_idx..], eps, &mut right);
        out.extend_from_slice(&left[..left.len().saturating_sub(1)]);
        out.extend_from_slice(&right);
    } else {
        out.push(first);
        out.push(last);
    }
}

/// Ramer-Douglas-Peucker polyline/GeoJSON ring simplification preserving topology endpoints.
pub fn douglas_peucker_simplify(points: &[(f64, f64)], epsilon: f64) -> Vec<(f64, f64)> {
    if points.len() <= 2 || epsilon <= 0.0 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity(points.len());
    dp_recursive(points, epsilon, &mut out);
    out
}

/// Zero-based scale-honest numeric axis for animated charts and progressive disclosure callouts.
#[derive(Debug, Clone, PartialEq)]
pub struct DataAxis {
    pub min: f64,
    pub max: f64,
    pub ticks: Vec<f64>,
}

impl DataAxis {
    /// Builds a clean zero-anchored axis covering `0.0..=nice_max` with human-readable tick intervals.
    pub fn zero_based(max_value: f64, tick_count: usize) -> Self {
        let intervals = tick_count.max(1);
        let raw_max = max_value.max(1e-6);
        let rough_step = raw_max / (intervals as f64);
        let mag = 10.0_f64.powf(rough_step.log10().floor());
        let norm = rough_step / mag;
        let nice_norm = if norm <= 1.0 {
            1.0
        } else if norm <= 2.0 {
            2.0
        } else if norm <= 2.5 {
            2.5
        } else if norm <= 5.0 {
            5.0
        } else {
            10.0
        };
        let step = nice_norm * mag;
        let count = ((raw_max / step).ceil() as usize).max(1);
        let ticks = (0..=count).map(|i| (i as f64) * step).collect::<Vec<_>>();
        let max = *ticks.last().unwrap_or(&raw_max);
        Self {
            min: 0.0,
            max,
            ticks,
        }
    }

    #[inline]
    pub fn normalize(&self, value: f64) -> f64 {
        let span = (self.max - self.min).max(1e-9);
        ((value - self.min) / span).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn douglas_peucker_and_zero_based_axis_preserve_geometry_and_honesty() {
        let pts = vec![(0.0, 0.0), (1.0, 0.05), (2.0, 0.0), (3.0, 2.0), (4.0, 0.0)];
        let simp = douglas_peucker_simplify(&pts, 0.2);
        assert_eq!(simp, vec![(0.0, 0.0), (2.0, 0.0), (3.0, 2.0), (4.0, 0.0)]);

        let axis = DataAxis::zero_based(87.0, 4);
        assert_eq!(axis.min, 0.0);
        assert!(axis.max >= 87.0);
        assert_eq!(axis.ticks.first().copied(), Some(0.0));
        assert!((axis.normalize(axis.max) - 1.0).abs() < 1e-6);
    }
}
