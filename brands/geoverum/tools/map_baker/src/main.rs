//! Offline GPU-accelerated MapLibre Native editorial vector basemap baker.
//!
//! Renders commercial-safe OpenFreeMap / VersaTiles / custom MapLibre Style JSONs into
//! conformal Web Mercator PNG mosaics aligned 1:1 with `fetch_hd_map.py` and
//! `fframes_geoverum_kit::hd_terrain::MercSlabBounds`.

use std::env;
use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use image::{GenericImage, RgbaImage};
use maplibre_native::{CameraUpdate, ImageRendererBuilder, LatLng};
use serde::{Deserialize, Serialize};
use url::Url;

const MAX_CHUNK_PX: u32 = 2048;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TileGrid {
    name: Option<String>,
    z: u32,
    #[serde(default = "default_tile_size")]
    tile_size: u32,
    x_min: u32,
    x_max: u32,
    y_min: u32,
    y_max: u32,
    cols: u32,
    rows: u32,
    width: u32,
    height: u32,
    lon_min: f64,
    lon_max: f64,
    lat_min: f64,
    lat_max: f64,
    slab_w: f64,
    slab_d: f64,
}

fn default_tile_size() -> u32 {
    512
}

#[derive(Debug)]
struct Args {
    self_test: bool,
    name: Option<String>,
    preset: String,
    style_file: Option<PathBuf>,
    style_url: Option<String>,
    from_bounds: Option<PathBuf>,
    lon_min: Option<f64>,
    lon_max: Option<f64>,
    lat_min: Option<f64>,
    lat_max: Option<f64>,
    zoom: u32,
    tile_size: u32,
    slab_d: f64,
    pixel_ratio: f32,
    out_dir: Option<PathBuf>,
}

fn lon_to_tile_x(lon_deg: f64, zoom: u32) -> u32 {
    let n = (1u64 << zoom) as f64;
    let x = ((lon_deg + 180.0) / 360.0 * n).floor();
    x.clamp(0.0, n - 1.0) as u32
}

fn lat_to_tile_y(lat_deg: f64, zoom: u32) -> u32 {
    let lat_c = lat_deg.clamp(-85.051_128_78, 85.051_128_78);
    let rad = lat_c.to_radians();
    let n = (1u64 << zoom) as f64;
    let y = ((1.0 - (rad.tan() + 1.0 / rad.cos()).ln() / std::f64::consts::PI) / 2.0 * n).floor();
    y.clamp(0.0, n - 1.0) as u32
}

fn tile_to_lon(x: f64, zoom: u32) -> f64 {
    x / (1u64 << zoom) as f64 * 360.0 - 180.0
}

fn tile_to_lat(y: f64, zoom: u32) -> f64 {
    let n = std::f64::consts::PI - 2.0 * std::f64::consts::PI * y / (1u64 << zoom) as f64;
    (0.5 * (n.exp() - (-n).exp())).atan().to_degrees()
}

#[derive(Debug, Clone, Copy)]
struct GridSpec {
    lon_min: f64,
    lon_max: f64,
    lat_min: f64,
    lat_max: f64,
    zoom: u32,
    tile_size: u32,
    slab_d: f64,
}

fn compute_tile_grid(name: String, spec: GridSpec) -> Result<TileGrid, String> {
    if spec.lon_min >= spec.lon_max {
        return Err(format!(
            "lon_min ({}) must be < lon_max ({})",
            spec.lon_min, spec.lon_max
        ));
    }
    if spec.lat_min >= spec.lat_max {
        return Err(format!(
            "lat_min ({}) must be < lat_max ({})",
            spec.lat_min, spec.lat_max
        ));
    }
    if spec.zoom > 15 {
        return Err(format!("zoom ({}) must be in 0..=15", spec.zoom));
    }
    if spec.tile_size != 256 && spec.tile_size != 512 {
        return Err(format!(
            "tile_size ({}) must be 256 or 512",
            spec.tile_size
        ));
    }

    let x_min = lon_to_tile_x(spec.lon_min, spec.zoom);
    let x_max = lon_to_tile_x(spec.lon_max, spec.zoom);
    let y_min = lat_to_tile_y(spec.lat_max, spec.zoom);
    let y_max = lat_to_tile_y(spec.lat_min, spec.zoom);
    let cols = x_max - x_min + 1;
    let rows = y_max - y_min + 1;
    let slab_w =
        (spec.slab_d * (f64::from(cols) / f64::from(rows)) * 10_000.0).round() / 10_000.0;

    Ok(TileGrid {
        name: Some(name),
        z: spec.zoom,
        tile_size: spec.tile_size,
        x_min,
        x_max,
        y_min,
        y_max,
        cols,
        rows,
        width: cols * spec.tile_size,
        height: rows * spec.tile_size,
        lon_min: tile_to_lon(f64::from(x_min), spec.zoom),
        lon_max: tile_to_lon(f64::from(x_max + 1), spec.zoom),
        lat_min: tile_to_lat(f64::from(y_max + 1), spec.zoom),
        lat_max: tile_to_lat(f64::from(y_min), spec.zoom),
        slab_w,
        slab_d: spec.slab_d,
    })
}

fn maplibre_zoom_for_grid(z: u32, tile_size: u32) -> f64 {
    if tile_size == 512 {
        f64::from(z)
    } else {
        (f64::from(z) - 1.0).max(0.0)
    }
}

fn preset_style_path(preset: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("styles")
        .join(format!("{preset}.json"))
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        self_test: false,
        name: None,
        preset: "editorial_paper".to_string(),
        style_file: None,
        style_url: None,
        from_bounds: None,
        lon_min: None,
        lon_max: None,
        lat_min: None,
        lat_max: None,
        zoom: 7,
        tile_size: 512,
        slab_d: 30.0,
        pixel_ratio: 1.0,
        out_dir: None,
    };

    let mut it = env::args().skip(1);
    while let Some(flag) = it.next() {
        let next_val = |it: &mut std::iter::Skip<env::Args>, flag: &str| -> Result<String, String> {
            it.next().ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag.as_str() {
            "--self-test" => args.self_test = true,
            "--name" => args.name = Some(next_val(&mut it, &flag)?),
            "--preset" => args.preset = next_val(&mut it, &flag)?,
            "--style-file" => args.style_file = Some(PathBuf::from(next_val(&mut it, &flag)?)),
            "--style-url" => args.style_url = Some(next_val(&mut it, &flag)?),
            "--from-bounds" => args.from_bounds = Some(PathBuf::from(next_val(&mut it, &flag)?)),
            "--lon-min" => {
                args.lon_min = Some(
                    next_val(&mut it, &flag)?
                        .parse()
                        .map_err(|e| format!("invalid --lon-min: {e}"))?,
                );
            }
            "--lon-max" => {
                args.lon_max = Some(
                    next_val(&mut it, &flag)?
                        .parse()
                        .map_err(|e| format!("invalid --lon-max: {e}"))?,
                );
            }
            "--lat-min" => {
                args.lat_min = Some(
                    next_val(&mut it, &flag)?
                        .parse()
                        .map_err(|e| format!("invalid --lat-min: {e}"))?,
                );
            }
            "--lat-max" => {
                args.lat_max = Some(
                    next_val(&mut it, &flag)?
                        .parse()
                        .map_err(|e| format!("invalid --lat-max: {e}"))?,
                );
            }
            "--zoom" => {
                args.zoom = next_val(&mut it, &flag)?
                    .parse()
                    .map_err(|e| format!("invalid --zoom: {e}"))?;
            }
            "--tile-size" => {
                args.tile_size = next_val(&mut it, &flag)?
                    .parse()
                    .map_err(|e| format!("invalid --tile-size: {e}"))?;
            }
            "--slab-d" => {
                args.slab_d = next_val(&mut it, &flag)?
                    .parse()
                    .map_err(|e| format!("invalid --slab-d: {e}"))?;
            }
            "--pixel-ratio" => {
                args.pixel_ratio = next_val(&mut it, &flag)?
                    .parse()
                    .map_err(|e| format!("invalid --pixel-ratio: {e}"))?;
            }
            "--out-dir" => args.out_dir = Some(PathBuf::from(next_val(&mut it, &flag)?)),
            "--help" | "-h" => {
                print_usage();
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(args)
}

fn print_usage() {
    println!(
        "geoverum-map-baker — Commercial-safe MapLibre Native editorial vector basemap baker\n\n\
         Usage:\n\
           geoverum-map-baker --self-test\n\
           geoverum-map-baker --from-bounds <map_bounds.json> --name <key> --preset editorial_paper --out-dir <dir>\n\
           geoverum-map-baker --name <key> --lon-min <f> --lon-max <f> --lat-min <f> --lat-max <f> --zoom <z> --out-dir <dir>\n\n\
         Options:\n\
           --preset <editorial_paper|editorial_dark|editorial_night>  Built-in OpenFreeMap style (default: editorial_paper)\n\
           --style-file <path>                                        Custom MapLibre style JSON file\n\
           --style-url <url>                                          Remote MapLibre style URL (e.g. OpenFreeMap)\n\
           --pixel-ratio <1.0|2.0>                                    Scale factor (default: 1.0 = 1:1 with 512px DEM)\n"
    );
}

fn run_self_test() -> Result<(), String> {
    for preset in ["editorial_paper", "editorial_dark", "editorial_night"] {
        let p = preset_style_path(preset);
        let raw = fs::read_to_string(&p)
            .map_err(|e| format!("failed reading preset style {}: {e}", p.display()))?;
        let v: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|e| format!("invalid JSON in {}: {e}", p.display()))?;
        if v.get("version").and_then(serde_json::Value::as_u64) != Some(8) {
            return Err(format!("style {} missing version 8", p.display()));
        }
        let layers = v
            .get("layers")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| format!("style {} missing layers array", p.display()))?;
        if layers.is_empty() {
            return Err(format!("style {} has empty layers", p.display()));
        }
    }

    let g = compute_tile_grid(
        "java_z7".to_string(),
        GridSpec {
            lon_min: 105.0,
            lon_max: 114.6,
            lat_min: -8.8,
            lat_max: -5.8,
            zoom: 7,
            tile_size: 512,
            slab_d: 30.0,
        },
    )?;
    assert_eq!(g.width, g.cols * 512);
    assert_eq!(g.height, g.rows * 512);
    assert!(g.lon_min <= 105.0 && g.lon_max >= 114.6);
    assert!(g.lat_min <= -8.8 && g.lat_max >= -5.8);
    assert!((maplibre_zoom_for_grid(7, 512) - 7.0).abs() < 1e-6);
    assert!((maplibre_zoom_for_grid(8, 256) - 7.0).abs() < 1e-6);

    println!("SELF-TEST PASS: MapLibre editorial styles and conformal Mercator grid verified.");
    Ok(())
}

enum StyleSource {
    Path(PathBuf),
    Url(Url),
}

fn render_grid_mosaic(
    grid: &TileGrid,
    style: &StyleSource,
    pixel_ratio: f32,
) -> Result<RgbaImage, String> {
    let ratio = pixel_ratio.clamp(1.0, 2.0);
    let max_tiles_per_chunk = (MAX_CHUNK_PX / grid.tile_size).max(1);
    let out_w = (grid.width as f32 * ratio).round() as u32;
    let out_h = (grid.height as f32 * ratio).round() as u32;
    let mut canvas = RgbaImage::new(out_w, out_h);
    let ml_zoom = maplibre_zoom_for_grid(grid.z, grid.tile_size);

    let mut cy = 0u32;
    while cy < grid.rows {
        let chunk_rows = max_tiles_per_chunk.min(grid.rows - cy);
        let mut cx = 0u32;
        while cx < grid.cols {
            let chunk_cols = max_tiles_per_chunk.min(grid.cols - cx);
            let logical_w = chunk_cols * grid.tile_size;
            let logical_h = chunk_rows * grid.tile_size;
            let nz_w = NonZeroU32::new(logical_w).ok_or("zero chunk width")?;
            let nz_h = NonZeroU32::new(logical_h).ok_or("zero chunk height")?;

            let mut renderer = ImageRendererBuilder::new()
                .with_size(nz_w, nz_h)
                .with_pixel_ratio(ratio)
                .build_static_renderer();

            match style {
                StyleSource::Path(p) => {
                    renderer
                        .load_style_from_path(p)
                        .map_err(|e| format!("failed loading style {}: {e}", p.display()))?
                        .wait()
                        .map_err(|e| format!("style wait error: {e}"))?;
                }
                StyleSource::Url(u) => {
                    renderer
                        .load_style_from_url(u)
                        .wait()
                        .map_err(|e| format!("style URL load error: {e}"))?;
                }
            }

            let x0 = grid.x_min + cx;
            let y0 = grid.y_min + cy;
            let center_lon = tile_to_lon(f64::from(x0) + f64::from(chunk_cols) * 0.5, grid.z);
            let center_lat = tile_to_lat(f64::from(y0) + f64::from(chunk_rows) * 0.5, grid.z);

            let camera = CameraUpdate::new()
                .center(LatLng {
                    lat: center_lat,
                    lng: center_lon,
                })
                .zoom(ml_zoom);

            let rendered = renderer
                .render_static(&camera)
                .map_err(|e| format!("render_static failed for chunk ({cx},{cy}): {e}"))?;
            let chunk_img = rendered.as_image();

            let dst_x = ((cx * grid.tile_size) as f32 * ratio).round() as u32;
            let dst_y = ((cy * grid.tile_size) as f32 * ratio).round() as u32;
            canvas
                .copy_from(chunk_img, dst_x, dst_y)
                .map_err(|e| format!("copy_from failed at ({dst_x},{dst_y}): {e}"))?;

            cx += chunk_cols;
        }
        cy += chunk_rows;
    }

    Ok(canvas)
}

fn write_credits(out_dir: &Path, name: &str, style_label: &str) -> Result<PathBuf, String> {
    let credits = serde_json::json!({
        "schema_version": 2,
        "asset_name": name,
        "style": style_label,
        "commercial_offline_safe": true,
        "on_screen_credit": "Map data © OpenStreetMap contributors | Tiles: OpenFreeMap",
        "youtube_description_credit": "Map data © OpenStreetMap contributors (ODbL, https://www.openstreetmap.org/copyright). Vector tiles via OpenFreeMap (MIT) / OpenMapTiles schema (CC BY 4.0). Rendered locally via MapLibre Native.",
        "sources": [
            {
                "layer": "vector_basemap",
                "provider": "openfreemap",
                "license": "ODbL (OSM data) + MIT (OpenFreeMap) + CC BY 4.0 (OpenMapTiles)",
                "commercial_offline_safe": true
            }
        ]
    });
    let path = out_dir.join(format!("{name}_{style_label}.credits.json"));
    let body = serde_json::to_string_pretty(&credits).map_err(|e| e.to_string())?;
    fs::write(&path, format!("{body}\n"))
        .map_err(|e| format!("failed writing {}: {e}", path.display()))?;
    Ok(path)
}

fn main() {
    if let Err(err) = run() {
        eprintln!("ERROR: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    if args.self_test {
        return run_self_test();
    }

    let name = args
        .name
        .ok_or("--name is required (or pass --self-test)")?;
    let out_dir = args
        .out_dir
        .ok_or("--out-dir is required (or pass --self-test)")?;
    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("failed creating {}: {e}", out_dir.display()))?;

    let grid = if let Some(bounds_path) = &args.from_bounds {
        let raw = fs::read_to_string(bounds_path)
            .map_err(|e| format!("failed reading {}: {e}", bounds_path.display()))?;
        let map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&raw)
            .map_err(|e| format!("invalid JSON in {}: {e}", bounds_path.display()))?;
        let entry = map
            .get(&name)
            .ok_or_else(|| format!("key '{name}' not found in {}", bounds_path.display()))?;
        serde_json::from_value::<TileGrid>(entry.clone())
            .map_err(|e| format!("invalid grid for '{name}': {e}"))?
    } else {
        let lon_min = args.lon_min.ok_or("--lon-min required when --from-bounds is omitted")?;
        let lon_max = args.lon_max.ok_or("--lon-max required when --from-bounds is omitted")?;
        let lat_min = args.lat_min.ok_or("--lat-min required when --from-bounds is omitted")?;
        let lat_max = args.lat_max.ok_or("--lat-max required when --from-bounds is omitted")?;
        compute_tile_grid(
            name.clone(),
            GridSpec {
                lon_min,
                lon_max,
                lat_min,
                lat_max,
                zoom: args.zoom,
                tile_size: args.tile_size,
                slab_d: args.slab_d,
            },
        )?
    };

    let (style_source, style_label) = if let Some(url_str) = &args.style_url {
        let parsed = Url::parse(url_str).map_err(|e| format!("invalid --style-url: {e}"))?;
        (StyleSource::Url(parsed), "custom_url".to_string())
    } else if let Some(file_path) = &args.style_file {
        let abs = fs::canonicalize(file_path)
            .map_err(|e| format!("cannot locate style file {}: {e}", file_path.display()))?;
        let stem = abs
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("custom")
            .to_string();
        (StyleSource::Path(abs), stem)
    } else {
        let p = preset_style_path(&args.preset);
        let abs = fs::canonicalize(&p)
            .map_err(|e| format!("unknown preset '{}' ({}): {e}", args.preset, p.display()))?;
        (StyleSource::Path(abs), args.preset.clone())
    };

    let mosaic = render_grid_mosaic(&grid, &style_source, args.pixel_ratio)?;
    let out_png = out_dir.join(format!("{name}_{style_label}.png"));
    mosaic
        .save(&out_png)
        .map_err(|e| format!("failed saving {}: {e}", out_png.display()))?;
    let credits_path = write_credits(&out_dir, &name, &style_label)?;

    println!(
        "Baked editorial basemap: {} ({}x{})\nCredits: {}",
        out_png.display(),
        mosaic.width(),
        mosaic.height(),
        credits_path.display()
    );
    Ok(())
}
