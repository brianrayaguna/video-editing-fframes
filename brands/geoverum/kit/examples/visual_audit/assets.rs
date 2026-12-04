//! Startup asset loader for `visual_audit`: decodes high-resolution Natural Earth rasters,
//! applies Geoverum documentary satellite color grading + Sobel relief normal maps, and parses
//! `1:10m` Natural Earth `GeoJSON` country polygons (`Spain` and `Morocco`) once before rendering.

use fframes_geoverum_kit::map_grade::{
    generate_relief_normal_map, grade_natural_earth_satellite,
};
use std::path::{Path, PathBuf};

/// Equirectangular raster dimensions of `natural_earth_natural_color_16200x8100.jpg`.
const NE_FULL_W: f64 = 16200.0;
const NE_FULL_H: f64 = 8100.0;

#[derive(Clone)]
pub struct GradedTexture {
    pub width: u32,
    pub height: u32,
    pub color_rgba: Vec<u8>,
    pub normal_rgba: Vec<u8>,
}

/// Geographic bounding box in degrees (`lon_min..lon_max`, `lat_min..lat_max`).
#[derive(Clone, Copy)]
pub struct GeoBounds {
    pub lon_min: f64,
    pub lon_max: f64,
    pub lat_min: f64,
    pub lat_max: f64,
    pub slab_w: f32,
    pub slab_d: f32,
}

impl GeoBounds {
    /// Map `(lon, lat)` onto the horizontal 3D ground slab `[-slab_w/2..+slab_w/2, y, -slab_d/2..+slab_d/2]`.
    pub fn lonlat_to_slab(&self, lon: f64, lat: f64, y: f32) -> [f32; 3] {
        let u = (lon - self.lon_min) / (self.lon_max - self.lon_min);
        let v = (self.lat_max - lat) / (self.lat_max - self.lat_min);
        let x = (u - 0.5) as f32 * self.slab_w;
        let z = (v - 0.5) as f32 * self.slab_d;
        [x, y, z]
    }
}

pub struct AuditAssets {
    pub atlantic: GradedTexture,
    pub gibraltar: GradedTexture,
    pub globe: GradedTexture,
    pub spain_rings: Vec<Vec<[f64; 2]>>,
    pub morocco_rings: Vec<Vec<[f64; 2]>>,
}

pub const ATLANTIC_BOUNDS: GeoBounds = GeoBounds {
    lon_min: -98.0,
    lon_max: 26.0,
    lat_min: -4.0,
    lat_max: 76.0,
    slab_w: 22.0,
    slab_d: 26.0,
};

pub const GIBRALTAR_BOUNDS: GeoBounds = GeoBounds {
    lon_min: -13.0,
    lon_max: 3.0,
    lat_min: 30.0,
    lat_max: 44.0,
    slab_w: 14.0,
    slab_d: 21.0,
};

pub fn resolve_asset_path(rel_under_assets: &str) -> PathBuf {
    let manifest_rel = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets")
        .join(rel_under_assets);
    if manifest_rel.exists() {
        manifest_rel
    } else {
        Path::new("assets").join(rel_under_assets)
    }
}

fn crop_and_grade_region(
    full: &image::RgbaImage,
    bounds: GeoBounds,
    out_w: u32,
    out_h: u32,
    normal_strength: f32,
) -> GradedTexture {
    let x0 = ((bounds.lon_min + 180.0) / 360.0 * NE_FULL_W)
        .floor()
        .clamp(0.0, NE_FULL_W - 1.0) as u32;
    let x1 = ((bounds.lon_max + 180.0) / 360.0 * NE_FULL_W)
        .ceil()
        .clamp(f64::from(x0 + 1), NE_FULL_W) as u32;
    let y0 = ((90.0 - bounds.lat_max) / 180.0 * NE_FULL_H)
        .floor()
        .clamp(0.0, NE_FULL_H - 1.0) as u32;
    let y1 = ((90.0 - bounds.lat_min) / 180.0 * NE_FULL_H)
        .ceil()
        .clamp(f64::from(y0 + 1), NE_FULL_H) as u32;

    let cropped = image::imageops::crop_imm(full, x0, y0, x1 - x0, y1 - y0).to_image();
    let resized = image::imageops::resize(
        &cropped,
        out_w,
        out_h,
        image::imageops::FilterType::CatmullRom,
    );
    let mut color_rgba = resized.into_raw();
    grade_natural_earth_satellite(&mut color_rgba);
    let normal_rgba = generate_relief_normal_map(&color_rgba, out_w, out_h, normal_strength);
    GradedTexture {
        width: out_w,
        height: out_h,
        color_rgba,
        normal_rgba,
    }
}

type CountryRingPair = (Vec<Vec<[f64; 2]>>, Vec<Vec<[f64; 2]>>);

fn load_country_rings(
    geojson_path: &Path,
    targets: &[&str],
    bounds: GeoBounds,
) -> CountryRingPair {
    let raw = std::fs::read_to_string(geojson_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", geojson_path.display()));
    let root: serde_json::Value = serde_json::from_str(&raw).expect("valid GeoJSON");
    let mut spain = Vec::new();
    let mut morocco = Vec::new();

    let Some(features) = root["features"].as_array() else {
        return (spain, morocco);
    };

    let parse_ring = |pts: &[serde_json::Value]| -> Option<Vec<[f64; 2]>> {
        let mut out = Vec::new();
        let mut inside_any = false;
        let step = if pts.len() > 800 { 3 } else if pts.len() > 250 { 2 } else { 1 };
        for (idx, pt) in pts.iter().enumerate() {
            if idx % step != 0 && idx + 1 != pts.len() {
                continue;
            }
            let lon = pt.get(0)?.as_f64()?;
            let lat = pt.get(1)?.as_f64()?;
            if lon >= bounds.lon_min - 2.0
                && lon <= bounds.lon_max + 2.0
                && lat >= bounds.lat_min - 2.0
                && lat <= bounds.lat_max + 2.0
            {
                inside_any = true;
            }
            out.push([lon, lat]);
        }
        (inside_any && out.len() >= 4).then_some(out)
    };

    for feat in features {
        let name = feat["properties"]["ADMIN"].as_str().unwrap_or("");
        if !targets.contains(&name) {
            continue;
        }
        let geom = &feat["geometry"];
        let gtype = geom["type"].as_str().unwrap_or("");
        let mut rings = Vec::new();
        if gtype == "Polygon" {
            if let Some(poly) = geom["coordinates"].as_array()
                && let Some(outer) = poly.first().and_then(|v| v.as_array())
                && let Some(r) = parse_ring(outer)
            {
                rings.push(r);
            }
        } else if gtype == "MultiPolygon"
            && let Some(polys) = geom["coordinates"].as_array()
        {
            for poly in polys {
                if let Some(outer) = poly
                    .as_array()
                    .and_then(|p| p.first())
                    .and_then(|v| v.as_array())
                    && let Some(r) = parse_ring(outer)
                {
                    rings.push(r);
                }
            }
        }
        if name == "Spain" {
            spain = rings;
        } else if name == "Morocco" {
            morocco = rings;
        }
    }
    (spain, morocco)
}

pub fn load_audit_assets() -> AuditAssets {
    let raster_path = resolve_asset_path("maps/raster/natural_earth_natural_color_16200x8100.jpg");
    let full = image::open(&raster_path)
        .unwrap_or_else(|e| panic!("failed to decode {}: {e}", raster_path.display()))
        .to_rgba8();

    let atlantic = crop_and_grade_region(&full, ATLANTIC_BOUNDS, 1600, 1800, 2.2);
    let gibraltar = crop_and_grade_region(&full, GIBRALTAR_BOUNDS, 1440, 1920, 2.8);

    let globe_resized =
        image::imageops::resize(&full, 2048, 1024, image::imageops::FilterType::Triangle);
    let mut globe_rgba = globe_resized.into_raw();
    grade_natural_earth_satellite(&mut globe_rgba);
    let globe_normal = generate_relief_normal_map(&globe_rgba, 2048, 1024, 2.6);
    let globe = GradedTexture {
        width: 2048,
        height: 1024,
        color_rgba: globe_rgba,
        normal_rgba: globe_normal,
    };

    let vec_path = resolve_asset_path("maps/vector/10m/ne_10m_admin_0_countries.geojson");
    let (spain_rings, morocco_rings) =
        load_country_rings(&vec_path, &["Spain", "Morocco"], GIBRALTAR_BOUNDS);

    AuditAssets {
        atlantic,
        gibraltar,
        globe,
        spain_rings,
        morocco_rings,
    }
}
