//! Documentary satellite raster color grading and tangent-space relief normal generation.
//!
//! Transforms pastel Natural Earth Natural Color rasters into Geoverum's deep bathymetric
//! ocean teal-navy and sunlit olive/desert terrain look calibrated across the 20-video corpus.

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn lerpf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Apply Geoverum documentary satellite color grading in place on an RGBA8 image buffer.
///
/// - Smoothly separates water from landmass by cool-blue dominance (`b - r`), avoiding jagged
///   coastline thresholds.
/// - Deepens oceans into bathymetric teal-navy (`#062434`..`#1C6676`) while boosting seafloor
///   trench & continental-shelf luminance modulation.
/// - Separates sunlit Sahara/desert warmth from olive-moss temperate terrain and preserves bright
///   Greenland/Arctic icecaps (`#DDEAF2`).
pub fn grade_natural_earth_satellite(rgba: &mut [u8]) {
    for px in rgba.as_chunks_mut::<4>().0 {
        let r = f32::from(px[0]) / 255.0;
        let g = f32::from(px[1]) / 255.0;
        let b = f32::from(px[2]) / 255.0;

        let min_c = r.min(g).min(b);
        let max_c = r.max(g).max(b);
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;

        // Smooth water classification: Natural Earth ocean has clear (b - r) dominance and lower saturation than sky-blue artifacts.
        let non_ice = 1.0 - smoothstep(0.84, 0.94, min_c);
        let water_w = smoothstep(0.035, 0.14, b - r) * non_ice;

        // Bathymetric ocean grading: amplify relief variance around 0.62 mean into deep documentary teal.
        let ocean_rel = ((lum - 0.56) * 2.1 + 0.45).clamp(0.0, 1.0);
        let sea_r = lerpf(0.022, 0.095, ocean_rel);
        let sea_g = lerpf(0.125, 0.365, ocean_rel);
        let sea_b = lerpf(0.175, 0.435, ocean_rel);

        // Land biome grading: preserve white ice/glaciers, deepen forest/steppe, enrich desert warmth.
        let ice_w = smoothstep(0.82, 0.93, min_c) * (1.0 - smoothstep(0.04, 0.14, max_c - min_c));
        let warm_w = smoothstep(-0.025, 0.065, r - g);

        // Centered relief shading factor (keeps mountain ridges & river valleys sculpted without crushing midtones)
        let relief_gain = (lum / 0.76).clamp(0.42, 1.28);
        let relief_contrast = (0.62 + (relief_gain - 0.85) * 1.25).clamp(0.28, 1.20);

        // Temperate Mediterranean olive-sage vs warm sunlit ochre/sandstone
        let olive_r = 0.42 * relief_contrast;
        let olive_g = 0.44 * relief_contrast;
        let olive_b = 0.21 * relief_contrast;

        let desert_r = 0.76 * relief_contrast;
        let desert_g = 0.60 * relief_contrast;
        let desert_b = 0.38 * relief_contrast;

        let mut land_r = lerpf(olive_r, desert_r, warm_w);
        let mut land_g = lerpf(olive_g, desert_g, warm_w);
        let mut land_b = lerpf(olive_b, desert_b, warm_w);

        // Subtle green valley boost where g dominates cleanly over r and b (e.g. humid valleys)
        let lush_w = smoothstep(0.005, 0.055, g - b) * (1.0 - warm_w) * (1.0 - ice_w);
        land_g = lerpf(land_g, land_g * 1.10, lush_w);
        land_b = lerpf(land_b, land_b * 0.86, lush_w);

        // Restore crisp high-albedo glacier/snow caps
        land_r = lerpf(land_r, 0.86 * (0.65 + 0.35 * relief_contrast), ice_w);
        land_g = lerpf(land_g, 0.91 * (0.65 + 0.35 * relief_contrast), ice_w);
        land_b = lerpf(land_b, 0.95 * (0.65 + 0.35 * relief_contrast), ice_w);

        let out_r = lerpf(land_r, sea_r, water_w);
        let out_g = lerpf(land_g, sea_g, water_w);
        let out_b = lerpf(land_b, sea_b, water_w);

        // Gentle filmic S-curve black/highlight anchor
        let curve = |v: f32| {
            let x = v.clamp(0.0, 1.0);
            let s = x * x * (3.0 - 2.0 * x);
            lerpf(x, s, 0.28).clamp(0.0, 1.0)
        };

        px[0] = (curve(out_r) * 255.0).round() as u8;
        px[1] = (curve(out_g) * 255.0).round() as u8;
        px[2] = (curve(out_b) * 255.0).round() as u8;
    }
}

/// Generate a linear tangent-space Sobel normal map (`RGBA8`, `srgb = false`) from a satellite
/// texture so 3D terrain slabs and 3D globes receive directional relief shading from scene lights.
pub fn generate_relief_normal_map(rgba: &[u8], width: u32, height: u32, strength: f32) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let mut out = vec![0u8; w * h * 4];
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return out;
    }

    let luma_at = |x: isize, y: isize| -> f32 {
        let cx = x.clamp(0, w as isize - 1) as usize;
        let cy = y.clamp(0, h as isize - 1) as usize;
        let i = (cy * w + cx) * 4;
        (0.2126 * f32::from(rgba[i]) + 0.7152 * f32::from(rgba[i + 1]) + 0.0722 * f32::from(rgba[i + 2]))
            / 255.0
    };

    for y in 0..h {
        let yi = y as isize;
        for x in 0..w {
            let xi = x as isize;
            let tl = luma_at(xi - 1, yi - 1);
            let tc = luma_at(xi, yi - 1);
            let tr = luma_at(xi + 1, yi - 1);
            let ml = luma_at(xi - 1, yi);
            let mr = luma_at(xi + 1, yi);
            let bl = luma_at(xi - 1, yi + 1);
            let bc = luma_at(xi, yi + 1);
            let br = luma_at(xi + 1, yi + 1);

            let dx = (tr + 2.0 * mr + br) - (tl + 2.0 * ml + bl);
            let dy = (bl + 2.0 * bc + br) - (tl + 2.0 * tc + tr);

            let nx = -dx * strength;
            let ny = dy * strength;
            let nz = 1.0f32;
            let inv_len = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();

            let i = (y * w + x) * 4;
            out[i] = ((nx * inv_len * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[i + 1] = ((ny * inv_len * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[i + 2] = ((nz * inv_len * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[i + 3] = 255;
        }
    }
    out
}
