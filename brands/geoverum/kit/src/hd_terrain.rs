//! Multi-threaded Ultra-HD Web Mercator satellite + AWS Terrarium DEM terrain grading,
//! disk cache helpers, and 3D-to-2D geographic projection utilities.
//!
//! Designed for pairing with `brands/geoverum/tools/fetch_hd_map.py` mosaics so every
//! Geoverum episode gets genuine satellite bathymetry, physical elevation normal maps,
//! and sub-second warm startup via disk-cached graded RGBA buffers.

use std::fs;
use std::io;
use std::path::Path;
use std::thread;

#[cfg(feature = "three_d")]
use crate::camera::{clamp01, lerp};
#[cfg(feature = "three_d")]
use crate::tokens::{HEIGHT, WIDTH};
#[cfg(feature = "three_d")]
use fframes::three_d::{Camera, vec3};
#[cfg(feature = "three_d")]
use std::fmt::Write as _;

const CACHE_MAGIC: &[u8; 8] = b"GVTX0001";

/// Conformal Web Mercator bounding box mapped onto a 3D terrain slab.
#[derive(Debug, Clone, Copy)]
pub struct MercSlabBounds {
    pub lon_min: f64,
    pub lon_max: f64,
    pub lat_min: f64,
    pub lat_max: f64,
    pub slab_w: f32,
    pub slab_d: f32,
}

#[inline]
fn merc_y(lat_deg: f64) -> f64 {
    let rad = lat_deg.clamp(-85.0, 85.0).to_radians();
    (rad.tan() + 1.0 / rad.cos()).ln()
}

impl MercSlabBounds {
    /// Project `(lon, lat)` in degrees to 3D slab coordinates `[x, y, z]` in meters.
    #[inline]
    pub fn lonlat_to_slab(&self, lon: f64, lat: f64, y: f32) -> [f32; 3] {
        let u = (lon - self.lon_min) / (self.lon_max - self.lon_min);
        let my_top = merc_y(self.lat_max);
        let my_bot = merc_y(self.lat_min);
        let v = (my_top - merc_y(lat)) / (my_top - my_bot);
        let x = (u - 0.5) as f32 * self.slab_w;
        let z = (v - 0.5) as f32 * self.slab_d;
        [x, y, z]
    }
}

/// Graded RGBA8 color texture paired with its linear tangent-space RGBA8 normal map.
#[derive(Clone)]
pub struct GradedTexture {
    pub width: u32,
    pub height: u32,
    pub color_rgba: Vec<u8>,
    pub normal_rgba: Vec<u8>,
}

/// Decoded AWS Terrarium elevation surface, directional hillshade, and tangent-space normal map.
pub struct DemSurfaces {
    pub width: usize,
    pub height: usize,
    pub elev: Vec<f32>,
    pub hillshade: Vec<f32>,
    pub normal_rgba: Vec<u8>,
}

/// Calibrated Geoverum cinema terrain color grades.
#[derive(Debug, Clone, Copy)]
pub enum TerrainGrade {
    TropicalSatellite { skirt_rgb: [f32; 3] },
    NauticalBlueprint { skirt_rgb: [f32; 3] },
    HistoricalParchment { skirt_rgb: [f32; 3] },
    DarkAnalytical { skirt_rgb: [f32; 3] },
}

fn worker_count(rows: usize) -> usize {
    let hw = thread::available_parallelism().map_or(1, std::num::NonZero::get);
    hw.clamp(1, rows.max(1))
}

#[inline]
fn feather_edge_weight(x: usize, y: usize, w: usize, h: usize) -> f32 {
    let fx = (w as f32 * 0.085).max(1.0);
    let fy_top = (h as f32 * 0.09).max(1.0);
    let fy_bot = (h as f32 * 0.16).max(1.0);
    let dx = (x as f32).min((w.saturating_sub(1).saturating_sub(x)) as f32);
    let wy_top = (y as f32 / fy_top).clamp(0.0, 1.0);
    let wy_bot = ((h.saturating_sub(1).saturating_sub(y)) as f32 / fy_bot).clamp(0.0, 1.0);
    let wx = (dx / fx).clamp(0.0, 1.0);
    let t = wx.min(wy_top).min(wy_bot);
    t * t * (3.0 - 2.0 * t)
}

impl DemSurfaces {
    /// Decode AWS Terrarium RGB elevation (`(R*256 + G + B/256) - 32768`) and compute
    /// directional hillshade + tangent-space normal maps across available CPU cores.
    pub fn from_terrarium_rgba(
        dem_rgba: &[u8],
        width: usize,
        height: usize,
        relief_scale: f32,
    ) -> Self {
        let px_count = width * height;
        assert!(
            dem_rgba.len() >= px_count * 4,
            "DEM RGBA buffer too small ({} < {})",
            dem_rgba.len(),
            px_count * 4
        );

        let mut elev = vec![0.0f32; px_count];
        let threads = worker_count(height);
        let rows_per_chunk = height.div_ceil(threads);

        thread::scope(|s| {
            for (chunk_idx, elev_chunk) in elev.chunks_mut(rows_per_chunk * width).enumerate() {
                let row_start = chunk_idx * rows_per_chunk;
                let dem_start = row_start * width * 4;
                let dem_slice = &dem_rgba[dem_start..dem_start + elev_chunk.len() * 4];
                s.spawn(move || {
                    for (dst, px) in elev_chunk.iter_mut().zip(dem_slice.as_chunks::<4>().0) {
                        let raw_m = (f32::from(px[0]) * 256.0
                            + f32::from(px[1])
                            + f32::from(px[2]) / 256.0)
                            - 32768.0;
                        *dst = if raw_m > 0.0 {
                            (raw_m / 620.0).powf(0.84) * 3.8
                        } else {
                            -(raw_m.abs() / 3600.0).powf(0.75) * 1.4
                        };
                    }
                });
            }
        });

        let mut hillshade = vec![0.5f32; px_count];
        let mut normal_rgba = vec![0u8; px_count * 4];

        let lx = -0.45f32;
        let ly = 0.78f32;
        let lz = -0.43f32;
        let llen = (lx * lx + ly * ly + lz * lz).sqrt();
        let (lx, ly, lz) = (lx / llen, ly / llen, lz / llen);

        let elev_ref = &elev;
        thread::scope(|s| {
            let mut hs_rest = hillshade.as_mut_slice();
            let mut nm_rest = normal_rgba.as_mut_slice();
            let mut row_start = 0usize;

            while row_start < height {
                let rows = rows_per_chunk.min(height - row_start);
                let (hs_chunk, hs_tail) = hs_rest.split_at_mut(rows * width);
                let (nm_chunk, nm_tail) = nm_rest.split_at_mut(rows * width * 4);
                hs_rest = hs_tail;
                nm_rest = nm_tail;

                let y0 = row_start;
                s.spawn(move || {
                    let sample = |x: isize, y: isize| -> f32 {
                        let cx = x.clamp(0, (width - 1) as isize) as usize;
                        let cy = y.clamp(0, (height - 1) as isize) as usize;
                        elev_ref[cy * width + cx]
                    };

                    for dy_local in 0..rows {
                        let y = y0 + dy_local;
                        let yi = y as isize;
                        for x in 0..width {
                            let xi = x as isize;
                            let tl = sample(xi - 1, yi - 1);
                            let t = sample(xi, yi - 1);
                            let tr = sample(xi + 1, yi - 1);
                            let l = sample(xi - 1, yi);
                            let r = sample(xi + 1, yi);
                            let bl = sample(xi - 1, yi + 1);
                            let b = sample(xi, yi + 1);
                            let br = sample(xi + 1, yi + 1);

                            let dx = ((tr + 2.0 * r + br) - (tl + 2.0 * l + bl)) * relief_scale;
                            let dy = ((bl + 2.0 * b + br) - (tl + 2.0 * t + tr)) * relief_scale;

                            let nx = -dx;
                            let ny = -dy;
                            let nz = 1.0f32;
                            let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
                            let (nnx, nny, nnz) = (nx * inv, ny * inv, nz * inv);

                            let local_idx = dy_local * width + x;
                            hs_chunk[local_idx] = (nnx * lx + nny * lz + nnz * ly).clamp(0.0, 1.0);

                            let o = local_idx * 4;
                            nm_chunk[o] = ((nnx * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
                            nm_chunk[o + 1] = ((nny * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
                            nm_chunk[o + 2] = ((nnz * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
                            nm_chunk[o + 3] = 255;
                        }
                    }
                });

                row_start += rows;
            }
        });

        Self {
            width,
            height,
            elev,
            hillshade,
            normal_rgba,
        }
    }
}

/// Apply one of Geoverum's calibrated cinema terrain grades across available CPU cores.
///
/// `sat_rgba` is required for `TropicalSatellite` and `NauticalBlueprint` and ignored for
/// `HistoricalParchment` and `DarkAnalytical`.
pub fn grade_terrain_parallel(
    sat_rgba: Option<&[u8]>,
    dem: &DemSurfaces,
    grade: TerrainGrade,
) -> Vec<u8> {
    let w = dem.width;
    let h = dem.height;
    let px_count = w * h;
    if matches!(
        grade,
        TerrainGrade::TropicalSatellite { .. } | TerrainGrade::NauticalBlueprint { .. }
    ) {
        let sat = sat_rgba.expect("sat_rgba is required for satellite/blueprint terrain grades");
        assert!(sat.len() >= px_count * 4, "sat_rgba buffer too small");
    }

    let mut out = vec![0u8; px_count * 4];
    let threads = worker_count(h);
    let rows_per_chunk = h.div_ceil(threads);
    let elev_ref = &dem.elev;
    let shade_ref = &dem.hillshade;

    thread::scope(|s| {
        let mut out_rest = out.as_mut_slice();
        let mut row_start = 0usize;

        while row_start < h {
            let rows = rows_per_chunk.min(h - row_start);
            let (out_chunk, tail) = out_rest.split_at_mut(rows * w * 4);
            out_rest = tail;

            let y0 = row_start;
            s.spawn(move || {
                for dy_local in 0..rows {
                    let y = y0 + dy_local;
                    for x in 0..w {
                        let idx = y * w + x;
                        let o_local = (dy_local * w + x) * 4;
                        let e = elev_ref[idx];
                        let sh = shade_ref[idx];
                        let land_w = ((e + 0.02) / 0.08).clamp(0.0, 1.0);

                        let (mut cr, mut cg, mut cb, skirt) = match grade {
                            TerrainGrade::TropicalSatellite { skirt_rgb } => {
                                let sat = sat_rgba.unwrap();
                                let so = idx * 4;
                                let r = f32::from(sat[so]) / 255.0;
                                let g = f32::from(sat[so + 1]) / 255.0;
                                let b = f32::from(sat[so + 2]) / 255.0;
                                let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                                let bathy = (1.0 - (-e).clamp(0.0, 1.4) / 1.4).clamp(0.0, 1.0);
                                let sea_r = (r * 0.56 + 0.032 + 0.055 * bathy) * (0.86 + 0.28 * sh);
                                let sea_g = (g * 0.88 + 0.078 + 0.095 * bathy) * (0.86 + 0.28 * sh);
                                let sea_b = (b * 0.96 + 0.112 + 0.075 * bathy) * (0.88 + 0.24 * sh);

                                let sat_boost = 1.08;
                                let lr = (lum + (r - lum) * sat_boost) * 1.12;
                                let lg = (lum + (g - lum) * sat_boost) * 1.15;
                                let lb = (lum + (b - lum) * sat_boost) * 0.96;
                                let relief_lit = 0.76 + 0.56 * sh;
                                let land_r = lr * relief_lit + 0.022;
                                let land_g = lg * relief_lit + 0.026;
                                let land_b = lb * relief_lit + 0.012;
                                (
                                    (sea_r + (land_r - sea_r) * land_w) * 255.0,
                                    (sea_g + (land_g - sea_g) * land_w) * 255.0,
                                    (sea_b + (land_b - sea_b) * land_w) * 255.0,
                                    skirt_rgb,
                                )
                            }
                            TerrainGrade::NauticalBlueprint { skirt_rgb } => {
                                let sat = sat_rgba.unwrap();
                                let so = idx * 4;
                                let r = f32::from(sat[so]) / 255.0;
                                let g = f32::from(sat[so + 1]) / 255.0;
                                let b = f32::from(sat[so + 2]) / 255.0;
                                let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                                let grid_line = if (x % 96 < 2) || (y % 96 < 2) { 0.045 } else { 0.0 };
                                let sea_r = 0.115 + 0.045 * sh + grid_line;
                                let sea_g = 0.235 + 0.065 * sh + grid_line * 1.3;
                                let sea_b = 0.305 + 0.070 * sh + grid_line * 1.4;
                                let land_r = (0.13 + 0.24 * lum) * (0.72 + 0.56 * sh);
                                let land_g = (0.20 + 0.26 * lum) * (0.72 + 0.56 * sh);
                                let land_b = (0.22 + 0.24 * lum) * (0.72 + 0.56 * sh);
                                (
                                    (sea_r + (land_r - sea_r) * land_w) * 255.0,
                                    (sea_g + (land_g - sea_g) * land_w) * 255.0,
                                    (sea_b + (land_b - sea_b) * land_w) * 255.0,
                                    skirt_rgb,
                                )
                            }
                            TerrainGrade::HistoricalParchment { skirt_rgb } => {
                                let hval = ((x.wrapping_mul(374_761_393)
                                    ^ y.wrapping_mul(668_265_263))
                                    & 0xff) as f32
                                    / 255.0;
                                let grain = (hval - 0.5) * 0.038;
                                let grid = if x.is_multiple_of(128) || y.is_multiple_of(128) { -0.045 } else { 0.0 };
                                let sea_r = 0.28 + 0.08 * sh + grain + grid;
                                let sea_g = 0.36 + 0.08 * sh + grain + grid;
                                let sea_b = 0.37 + 0.08 * sh + grain + grid;
                                let land_r = (0.48 + 0.24 * sh) + grain;
                                let land_g = (0.40 + 0.20 * sh) + grain;
                                let land_b = (0.30 + 0.16 * sh) + grain;
                                (
                                    (sea_r + (land_r - sea_r) * land_w) * 255.0,
                                    (sea_g + (land_g - sea_g) * land_w) * 255.0,
                                    (sea_b + (land_b - sea_b) * land_w) * 255.0,
                                    skirt_rgb,
                                )
                            }
                            TerrainGrade::DarkAnalytical { skirt_rgb } => {
                                let sea_r = 0.15 + 0.05 * sh;
                                let sea_g = 0.23 + 0.07 * sh;
                                let sea_b = 0.29 + 0.08 * sh;
                                let land_r = 0.09 + 0.09 * sh;
                                let land_g = 0.11 + 0.10 * sh;
                                let land_b = 0.13 + 0.11 * sh;
                                (
                                    (sea_r + (land_r - sea_r) * land_w) * 255.0,
                                    (sea_g + (land_g - sea_g) * land_w) * 255.0,
                                    (sea_b + (land_b - sea_b) * land_w) * 255.0,
                                    skirt_rgb,
                                )
                            }
                        };

                        let fw = feather_edge_weight(x, y, w, h);
                        cr = skirt[0] + (cr - skirt[0]) * fw;
                        cg = skirt[1] + (cg - skirt[1]) * fw;
                        cb = skirt[2] + (cb - skirt[2]) * fw;

                        out_chunk[o_local] = cr.clamp(0.0, 255.0) as u8;
                        out_chunk[o_local + 1] = cg.clamp(0.0, 255.0) as u8;
                        out_chunk[o_local + 2] = cb.clamp(0.0, 255.0) as u8;
                        out_chunk[o_local + 3] = 255;
                    }
                }
            });

            row_start += rows;
        }
    });

    out
}

/// Read a disk-cached `(color_rgba, normal_rgba)` pair if present and matching `(expected_w, expected_h)`.
pub fn load_cached_rgba_pair(
    cache_path: &Path,
    expected_w: u32,
    expected_h: u32,
) -> Option<GradedTexture> {
    let bytes = fs::read(cache_path).ok()?;
    let expected_rgba = (expected_w as usize)
        .checked_mul(expected_h as usize)?
        .checked_mul(4)?;
    let header_len = 16;
    if bytes.len() != header_len + expected_rgba * 2 {
        return None;
    }
    if &bytes[0..8] != CACHE_MAGIC {
        return None;
    }
    let w = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
    let h = u32::from_le_bytes(bytes[12..16].try_into().ok()?);
    if w != expected_w || h != expected_h {
        return None;
    }
    let color_rgba = bytes[header_len..header_len + expected_rgba].to_vec();
    let normal_rgba = bytes[header_len + expected_rgba..].to_vec();
    Some(GradedTexture {
        width: w,
        height: h,
        color_rgba,
        normal_rgba,
    })
}

/// Atomically persist a `(color_rgba, normal_rgba)` texture pair to disk for instant warm startups.
pub fn save_cached_rgba_pair(cache_path: &Path, tex: &GradedTexture) -> io::Result<()> {
    if let Some(parent) = cache_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut buf = Vec::with_capacity(16 + tex.color_rgba.len() + tex.normal_rgba.len());
    buf.extend_from_slice(CACHE_MAGIC);
    buf.extend_from_slice(&tex.width.to_le_bytes());
    buf.extend_from_slice(&tex.height.to_le_bytes());
    buf.extend_from_slice(&tex.color_rgba);
    buf.extend_from_slice(&tex.normal_rgba);

    let tmp_path = cache_path.with_extension("tmp");
    fs::write(&tmp_path, &buf)?;
    fs::rename(&tmp_path, cache_path)
}

/// Load a graded terrain texture from disk cache or compute via `build_fn` and cache it atomically.
pub fn load_or_build_graded_terrain_cached(
    cache_path: &Path,
    width: u32,
    height: u32,
    build_fn: impl FnOnce() -> GradedTexture,
) -> GradedTexture {
    if let Some(hit) = load_cached_rgba_pair(cache_path, width, height) {
        return hit;
    }
    let built = build_fn();
    let _ = save_cached_rgba_pair(cache_path, &built);
    built
}

/// Project `(lon, lat)` in degrees on `bounds` at height `y_m` through `cam` to `1080×1920` screen px.
#[cfg(feature = "three_d")]
#[inline]
pub fn project_lonlat(
    lon: f64,
    lat: f64,
    bounds: MercSlabBounds,
    cam: &Camera,
    y_m: f32,
) -> Option<(f64, f64)> {
    let p = bounds.lonlat_to_slab(lon, lat, y_m);
    cam.project(vec3(p[0], p[1], p[2]), WIDTH as f32, HEIGHT as f32)
        .map(|v| (f64::from(v.x), f64::from(v.y)))
}

/// Project a single closed lon/lat polygon ring into an SVG `M...L...Z` path string.
#[cfg(feature = "three_d")]
pub fn project_ring_path(
    ring: &[[f64; 2]],
    bounds: MercSlabBounds,
    cam: &Camera,
    y_m: f32,
) -> String {
    let mut out = String::with_capacity(ring.len() * 16);
    let mut started = false;
    for &[lon, lat] in ring {
        if let Some((sx, sy)) = project_lonlat(lon, lat, bounds, cam, y_m) {
            if started {
                let _ = write!(out, "L{sx:.1},{sy:.1}");
            } else {
                let _ = write!(out, "M{sx:.1},{sy:.1}");
                started = true;
            }
        }
    }
    if started {
        out.push('Z');
    }
    out
}

/// Project multiple closed lon/lat polygon rings into one compound SVG path string.
#[cfg(feature = "three_d")]
pub fn project_rings_svg(
    rings: &[Vec<[f64; 2]>],
    bounds: MercSlabBounds,
    cam: &Camera,
    y_m: f32,
) -> String {
    let mut out = String::with_capacity(rings.len() * 128);
    for ring in rings {
        out.push_str(&project_ring_path(ring, bounds, cam, y_m));
    }
    out
}

/// Project an open lon/lat polyline up to normalized `progress` (`0.0..=1.0`) into an SVG path.
#[cfg(feature = "three_d")]
pub fn project_polyline_path(
    pts: &[[f64; 2]],
    bounds: MercSlabBounds,
    cam: &Camera,
    y_m: f32,
    progress: f64,
) -> String {
    let p = clamp01(progress);
    if pts.len() < 2 || p <= 0.005 {
        return String::new();
    }
    let total_segs = (pts.len() - 1) as f64;
    let exact = p * total_segs;
    let full = (exact.floor() as usize).min(pts.len() - 1);
    let frac = exact - full as f64;

    let mut out = String::with_capacity(pts.len() * 18);
    let mut started = false;
    for &[lon, lat] in &pts[..=full] {
        if let Some((sx, sy)) = project_lonlat(lon, lat, bounds, cam, y_m) {
            if started {
                let _ = write!(out, "L{sx:.1},{sy:.1}");
            } else {
                let _ = write!(out, "M{sx:.1},{sy:.1}");
                started = true;
            }
        }
    }
    if full + 1 < pts.len() && frac > 0.001 {
        let a = pts[full];
        let b = pts[full + 1];
        let lon = lerp(a[0], b[0], frac);
        let lat = lerp(a[1], b[1], frac);
        if let Some((sx, sy)) = project_lonlat(lon, lat, bounds, cam, y_m) {
            if started {
                let _ = write!(out, "L{sx:.1},{sy:.1}");
            } else {
                let _ = write!(out, "M{sx:.1},{sy:.1}");
            }
        }
    }
    out
}
