//! Geoverum Studio Visual Showcase (`1080×1920 @ 30 FPS`, 360 frames / 12.0s).
//!
//! Renders real graded Natural Earth geography across 8 continuous acts exercising every
//! primitive in `fframes_geoverum_kit::mechanics` and updated Geoverum visual worlds:
//! 1. Strikethrough Word-Swap Hook (`Caspian Sea -> Lake`) over sunlit Eurasia satellite
//! 2. Abyss Spotlight + Animated Leaderboard Overtake + 7f Distressed Rubber-Stamp Z-Slam
//! 3. 360-Degree Hatched Radar Radius Sweep + Continent Transplant over South Atlantic
//! 4. Radial Constellation Labels + Glowing Starlight Chord Network
//! 5. Volumetric Fog-of-War Discovery Reveal over Sculpted Parchment + Shadow-Curtain Wipe
//! 6. Vertical 35mm Celluloid Film-Strip Gate (`1876-1878`) + Dual-Glow `Super El Niño`
//! 7. Cobalt Technical Blueprint Fact-Sheet + Die-Cut White-Bordered Continent Ranking
//! 8. 6-Region Choropleth Color-Matched Tags + 4-Octave Incandescent Molten-Fire Frontline Seam

use fframes::{
    AudioMap, Color, Duration, DynamicMediaProvider, FFramesContext, Frame, RawFontData, Svgr,
    Video,
    media::{ImageData, ImageMetadata},
    svgr, usvgr,
};
use fframes_geoverum_kit::{
    camera::{clamp01, ease_out_cubic, lerp},
    glow::{GlowPreset, render_ambient_halo_ellipse, standard_defs},
    map_grade::grade_natural_earth_satellite,
    map_layers::WipeDirection,
    mechanics::{
        LeaderboardRow, render_35mm_film_strip_transition, render_abyss_spotlight_mask,
        render_animated_leaderboard, render_blueprint_fact_sheet_backdrop,
        render_color_matched_region_tag, render_dual_glow_hero_title, render_fog_of_war_mask,
        render_molten_frontline_seam, render_radar_radius_sweep, render_radial_chord_network,
        render_rubber_stamp_slam, render_shadow_curtain_wipe, render_strikethrough_swap_title,
    },
    tokens::{FPS, HEIGHT, WIDTH, colors, fonts, timing},
    typography::{EditorialCue, render_editorial_subtitle},
};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const TOTAL_FRAMES: usize = 360; // 12.00s @ 30 FPS
const NE_FULL_W: f64 = 16200.0;
const NE_FULL_H: f64 = 8100.0;

const SUBTITLES: &[EditorialCue<'static>] = &[
    EditorialCue { start_f: 2.0, end_f: 44.0, text: "Not a sea, but a giant lake" },
    EditorialCue { start_f: 47.0, end_f: 89.0, text: "Twice as rich, and all free" },
    EditorialCue { start_f: 92.0, end_f: 134.0, text: "Alone in twice the size of Europe" },
    EditorialCue { start_f: 137.0, end_f: 179.0, text: "97% share just seven surnames" },
    EditorialCue { start_f: 182.0, end_f: 224.0, text: "Sailing straight into the unknown" },
    EditorialCue { start_f: 227.0, end_f: 269.0, text: "A Super El Nino reshapes the globe" },
    EditorialCue { start_f: 272.0, end_f: 314.0, text: "Asia covers a third of all land" },
    EditorialCue { start_f: 317.0, end_f: 359.0, text: "Divided by regions and fire" },
];

fn resolve_asset_path(rel_under_assets: &str) -> PathBuf {
    let manifest_rel = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets")
        .join(rel_under_assets);
    if manifest_rel.exists() {
        manifest_rel
    } else {
        Path::new("assets").join(rel_under_assets)
    }
}

fn grade_parchment_atlas(rgba: &mut [u8]) {
    for px in rgba.chunks_exact_mut(4) {
        let r = f32::from(px[0]);
        let g = f32::from(px[1]);
        let b = f32::from(px[2]);
        let is_water = b > r + 12.0 && b > g - 4.0;
        if is_water {
            // Sculpted slate-teal historical ocean (#587878)
            let lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
            let k = 0.78 + 0.34 * lum;
            px[0] = (88.0 * k).clamp(52.0, 118.0) as u8;
            px[1] = (120.0 * k).clamp(78.0, 148.0) as u8;
            px[2] = (120.0 * k).clamp(80.0, 150.0) as u8;
        } else {
            // Embossed warm ochre parchment landmass (#a89878)
            let lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
            let k = 0.72 + 0.45 * lum;
            px[0] = (168.0 * k).clamp(112.0, 206.0) as u8;
            px[1] = (152.0 * k).clamp(100.0, 188.0) as u8;
            px[2] = (120.0 * k).clamp(78.0, 154.0) as u8;
        }
    }
}

fn crop_region_image(
    full: &image::RgbaImage,
    name: &str,
    lon_min: f64,
    lon_max: f64,
    lat_min: f64,
    lat_max: f64,
    out_w: u32,
    out_h: u32,
    parchment: bool,
) -> ImageData<'static> {
    let x0 = ((lon_min + 180.0) / 360.0 * NE_FULL_W).floor().clamp(0.0, NE_FULL_W - 1.0) as u32;
    let x1 = ((lon_max + 180.0) / 360.0 * NE_FULL_W).ceil().clamp(f64::from(x0 + 1), NE_FULL_W) as u32;
    let y0 = ((90.0 - lat_max) / 180.0 * NE_FULL_H).floor().clamp(0.0, NE_FULL_H - 1.0) as u32;
    let y1 = ((90.0 - lat_min) / 180.0 * NE_FULL_H).ceil().clamp(f64::from(y0 + 1), NE_FULL_H) as u32;

    let cropped = image::imageops::crop_imm(full, x0, y0, x1 - x0, y1 - y0).to_image();
    let resized = image::imageops::resize(&cropped, out_w, out_h, image::imageops::FilterType::CatmullRom);
    let mut raw = resized.into_raw();
    if parchment {
        grade_parchment_atlas(&mut raw);
    } else {
        grade_natural_earth_satellite(&mut raw);
    }
    let preloaded = Arc::new(usvgr::PreloadedImageData::new(name.to_string(), out_w, out_h, &raw));
    ImageData::new_from_raw_data(preloaded, name.to_string(), ImageMetadata { width: out_w, height: out_h })
}

fn build_media_provider() -> DynamicMediaProvider<'static> {
    let font_list: &[(&str, &'static [u8])] = &[
        ("Inter_18pt-ExtraBold.ttf", include_bytes!("../../../../../assets/fonts/Inter_18pt-ExtraBold.ttf")),
        ("Montserrat-ExtraBold.ttf", include_bytes!("../../../../../assets/fonts/Montserrat-ExtraBold.ttf")),
        ("Montserrat-Black.ttf", include_bytes!("../../../../../assets/fonts/Montserrat-Black.ttf")),
        ("PTSerif-Bold.ttf", include_bytes!("../../../../../assets/fonts/PTSerif-Bold.ttf")),
        ("PTSerif-Regular.ttf", include_bytes!("../../../../../assets/fonts/PTSerif-Regular.ttf")),
        ("InstrumentSerif-Italic.ttf", include_bytes!("../../../../../assets/fonts/InstrumentSerif-Italic.ttf")),
        ("Roboto-Medium.ttf", include_bytes!("../../../../../assets/fonts/Roboto-Medium.ttf")),
    ];

    let mut provider = font_list.iter().fold(DynamicMediaProvider::default(), |p, &(name, bytes)| {
        p.with_font(RawFontData {
            file_name: name.to_string(),
            data: Arc::new(bytes),
        })
    });

    let raster_path = resolve_asset_path("maps/raster/natural_earth_natural_color_16200x8100.jpg");
    let full = image::open(&raster_path)
        .unwrap_or_else(|e| panic!("failed loading {}: {e}", raster_path.display()))
        .to_rgba8();

    provider = provider
        .with_image("map_caspian", crop_region_image(&full, "map_caspian", 26.0, 74.0, 14.0, 66.0, 1080, 1920, false))
        .with_image("map_atlantic", crop_region_image(&full, "map_atlantic", -52.0, 32.0, -56.0, 26.0, 1080, 1920, false))
        .with_image("map_parchment", crop_region_image(&full, "map_parchment", -98.0, 18.0, -48.0, 62.0, 1080, 1920, true))
        .with_image("map_pacific", crop_region_image(&full, "map_pacific", -148.0, -62.0, -46.0, 48.0, 1080, 1920, false))
        .with_image("map_asia", crop_region_image(&full, "map_asia", 38.0, 142.0, -14.0, 74.0, 1080, 1920, false));

    provider
}

pub struct GeoverumMechanicsShowcase;

impl Video for GeoverumMechanicsShowcase {
    const FPS: usize = FPS;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::hex(colors::OCEAN_DEEP);

    fn duration(&self) -> Duration<'_> {
        Duration::Frames(TOTAL_FRAMES)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let f = (frame.index + 1) as f64;
        let scene = if f <= 45.0 {
            render_act1_strikethrough_swap(f, ctx)
        } else if f <= 90.0 {
            render_act2_abyss_leaderboard_stamp(f)
        } else if f <= 135.0 {
            render_act3_radar_continent_transplant(f, ctx)
        } else if f <= 180.0 {
            render_act4_radial_chord_constellation(f)
        } else if f <= 225.0 {
            render_act5_fog_of_war_and_shadow_wipe(f, ctx)
        } else if f <= 270.0 {
            render_act6_film_gate_and_dual_glow(f, ctx)
        } else if f <= 315.0 {
            render_act7_blueprint_factsheet_ranking(f)
        } else {
            render_act8_choropleth_tags_and_molten_seam(f, ctx)
        };

        let subtitle = render_editorial_subtitle(f, SUBTITLES, timing::SUBTITLE_CALIBRATED_Y);

        svgr!(
            <svg viewBox="0 0 1080 1920" width="1080" height="1920" xmlns="http://www.w3.org/2000/svg">
                {standard_defs()}
                {scene}
                {subtitle}
            </svg>
        )
    }
}

fn map_plate<'a>(ctx: &FFramesContext<'a, '_>, key: &str, scale: f64, tx: f64, ty: f64) -> Svgr<'a> {
    let Some(img) = ctx.get_image(key) else {
        return Svgr::empty();
    };
    svgr!(
        <g transform={format!("translate({:.2}, {:.2}) scale({scale:.4}) translate(-540, -960)", 540.0 + tx, 960.0 + ty)}>
            <image href={img.href()} x="0" y="0" width={WIDTH} height={HEIGHT} preserveAspectRatio="xMidYMid slice" />
        </g>
    )
}

/// Act 1 (`f1..=45`): Strikethrough Word-Swap Hook (`Caspian Sea -> Lake`) over sunlit Eurasia.
fn render_act1_strikethrough_swap<'a>(f: f64, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = clamp01((f - 1.0) / 44.0);
    let scale = lerp(1.06, 1.18, ease_out_cubic(t));
    svgr!(
        <g>
            {map_plate(ctx, "map_caspian", scale, lerp(-12.0, 12.0, t), lerp(20.0, -18.0, t))}
            {render_ambient_halo_ellipse(540.0, 880.0, 260.0, 220.0, GlowPreset::Cyan, 0.42)}
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette)" opacity="0.65" />
            {render_strikethrough_swap_title(f, 5.0, "Caspian", "Sea", "Lake", 540.0, 820.0, 86)}
        </g>
    )
}

/// Act 2 (`f46..=90`): Abyss Spotlight micro-island + Animated Leaderboard + 7f Rubber Stamp Z-Slam.
fn render_act2_abyss_leaderboard_stamp<'a>(f: f64) -> Svgr<'a> {
    let local_f = f - 45.0;
    let t = clamp01(local_f / 45.0);
    let island_sc = lerp(0.95, 1.06, ease_out_cubic(t));

    let rows = [
        LeaderboardRow { label: "Saudi Arabia", value_label: "100", start_rank: 0, end_rank: 0, start_bar_frac: 0.96, end_bar_frac: 0.96, highlighted: false },
        LeaderboardRow { label: "United States", value_label: "48", start_rank: 1, end_rank: 2, start_bar_frac: 0.48, end_bar_frac: 0.48, highlighted: false },
        LeaderboardRow { label: "Nauru", value_label: "98", start_rank: 3, end_rank: 1, start_bar_frac: 0.14, end_bar_frac: 0.94, highlighted: true },
        LeaderboardRow { label: "Switzerland", value_label: "45", start_rank: 2, end_rank: 3, start_bar_frac: 0.44, end_bar_frac: 0.44, highlighted: false },
    ];

    svgr!(
        <g>
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="#0c4654" />
            <g transform={format!("translate(540, 560) scale({island_sc:.4})")}>
                <ellipse cx="0" cy="0" rx="164" ry="136" fill="#228290" opacity="0.55" filter="url(#geo-glow-mid-fast)" />
                <path d="M -92,-58 C -45,-106 58,-102 96,-48 C 122,4 98,82 32,102 C -42,114 -108,76 -112,12 C -114,-22 -106,-44 -92,-58 Z" fill="#5e7446" stroke="#d8e8c8" stroke-width="4" />
                <path d="M -52,-22 C -18,-56 38,-48 56,-14 C 66,18 40,56 2,58 C -36,58 -68,28 -52,-22 Z" fill="#7c8e5e" opacity="0.65" />
            </g>
            {render_abyss_spotlight_mask("act2-abyss", 540.0, 560.0, 210.0, 0.96)}
            {render_animated_leaderboard(f, 47.0, 56.0, "WEALTH INDEX · 1970s", 900.0, &rows)}
            {render_rubber_stamp_slam(f, 70.0, "FREE", 540.0, 560.0, -9.0, 108, colors::RUBBER_STAMP_CRIMSON)}
        </g>
    )
}

/// Act 3 (`f91..=135`): 360-degree hatched radar radius sweep + blue Europe silhouette transplant.
fn render_act3_radar_continent_transplant<'a>(f: f64, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = clamp01((f - 91.0) / 44.0);
    let scale = lerp(1.04, 1.12, ease_out_cubic(t));
    let europe_p = ease_out_cubic(clamp01((f - 108.0) / 18.0));
    let eu_x = lerp(1280.0, 540.0, europe_p);

    svgr!(
        <g>
            {map_plate(ctx, "map_atlantic", scale, lerp(16.0, -10.0, t), 0.0)}
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette)" opacity="0.72" />
            {render_radar_radius_sweep(f, 92.0, 540.0, 860.0, 310.0, -48.0, Some("2,440 km"), 1.0)}
            <g opacity={format!("{:.4}", europe_p * 0.86)} transform={format!("translate({eu_x:.2}, 860) scale(1.12)")}>
                <path
                    d="M -110,45 L -95,12 L -115,-8 L -75,-42 L -42,-36 L -20,-85 L 18,-102 L 46,-76 L 34,-34 L 78,-42 L 112,-14 L 106,36 L 68,54 L 38,44 L 18,76 L -6,66 L -30,38 L -64,56 Z"
                    fill="#2b7be4"
                    fill-opacity="0.72"
                    stroke="#cce6ff"
                    stroke-width="3.0"
                />
                <text x="0" y="14" font-family={fonts::DISPLAY_NEOGROTESK} font-size="34" font-weight="800" fill="#ffffff" text-anchor="middle">{"Europe"}</text>
            </g>
        </g>
    )
}

/// Act 4 (`f136..=180`): Radial constellation of italic underlined surnames + starlight chord network.
fn render_act4_radial_chord_constellation<'a>(f: f64) -> Svgr<'a> {
    let t = clamp01((f - 136.0) / 44.0);
    let sc = lerp(0.94, 1.04, ease_out_cubic(t));
    let names = ["Glass", "Green", "Hagan", "Lavarello", "Repetto", "Rogers", "Swain"];

    svgr!(
        <g>
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::ABYSS_OCEAN_VOID} />
            {render_ambient_halo_ellipse(540.0, 860.0, 340.0, 340.0, GlowPreset::Cyan, 0.28)}
            <g transform={format!("translate(540, 860) scale({sc:.4})")}>
                <path d="M -88,-42 C -46,-96 42,-92 84,-44 C 106,12 80,76 16,90 C -50,94 -102,42 -88,-42 Z" fill="#526b3e" stroke="#a6c48a" stroke-width="3" />
            </g>
            {render_radial_chord_network(f, 138.0, 148.0, 540.0, 860.0, 315.0, &names, Some("97%"), 1.0)}
        </g>
    )
}

/// Act 5 (`f181..=225`): Volumetric Fog-of-War carving over sculpted parchment + 12f Shadow-Curtain Wipe.
fn render_act5_fog_of_war_and_shadow_wipe<'a>(f: f64, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = clamp01((f - 181.0) / 44.0);
    let burst_p = ease_out_cubic(clamp01((f - 196.0) / 18.0));
    let ship_x = lerp(840.0, 420.0, ease_out_cubic(clamp01((f - 181.0) / 22.0)));
    let ship_y = lerp(690.0, 860.0, ease_out_cubic(clamp01((f - 181.0) / 22.0)));

    let reveals = [
        (840.0, 690.0, 145.0),
        (680.0, 760.0, 130.0 * clamp01((f - 184.0) / 10.0)),
        (ship_x, ship_y, 130.0 + 360.0 * burst_p),
    ];

    svgr!(
        <g>
            {map_plate(ctx, "map_parchment", lerp(1.04, 1.12, t), lerp(-20.0, 14.0, t), 0.0)}
            <path d={format!("M 840 690 Q 640 740 {ship_x:.1} {ship_y:.1}")} fill="none" stroke="#e8962e" stroke-width="5.5" stroke-dasharray="14 10" />
            <circle cx={format!("{ship_x:.1}")} cy={format!("{ship_y:.1}")} r="11" fill="#ffffff" stroke="#e8962e" stroke-width="4" />
            {render_fog_of_war_mask("act5-fog", &reveals, 0.94)}
            <text x="820" y="540" font-family={fonts::HISTORICAL_SERIF} font-size="88" font-weight="700" fill="#2e2c26" text-anchor="middle" transform="rotate(-7 820 540)">{"1490s"}</text>
            {render_shadow_curtain_wipe(f, 213.0, WipeDirection::RightToLeft)}
        </g>
    )
}

/// Act 6 (`f226..=270`): Vertical 35mm Celluloid Film-Strip Gate (`1876-1878`) + Dual-Glow `Super El Niño`.
fn render_act6_film_gate_and_dual_glow<'a>(f: f64, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = clamp01((f - 226.0) / 44.0);
    svgr!(
        <g>
            {map_plate(ctx, "map_pacific", lerp(1.05, 1.14, t), lerp(15.0, -15.0, t), 0.0)}
            {render_ambient_halo_ellipse(460.0, 960.0, 380.0, 170.0, GlowPreset::Crimson, 0.56)}
            {render_ambient_halo_ellipse(640.0, 960.0, 320.0, 140.0, GlowPreset::Orange, 0.44)}
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette)" opacity="0.72" />
            {render_dual_glow_hero_title(f, 248.0, 256.0, "Super", "El Niño", 540.0, 780.0, 96, GlowPreset::Crimson, GlowPreset::RoyalBlue)}
            {render_35mm_film_strip_transition(f, 226.0, "1876–1878", true)}
        </g>
    )
}

/// Act 7 (`f271..=315`): Cobalt Technical Blueprint Fact-Sheet + Die-Cut White-Bordered Ranking.
fn render_act7_blueprint_factsheet_ranking<'a>(f: f64) -> Svgr<'a> {
    let t = clamp01((f - 271.0) / 44.0);
    let p = ease_out_cubic(clamp01((f - 273.0) / 14.0));
    let sc = lerp(0.98, 1.04, t);

    let items: [(&str, &str, f64, &str); 4] = [
        ("1. Asia", "44.6M km²", 480.0, "M 0,-54 L 78,-42 L 104,6 L 62,48 L -18,44 L -72,18 L -64,-34 Z"),
        ("2. Africa", "30.2M km²", 720.0, "M -44,-48 L 36,-44 L 64,2 L 24,58 L -18,52 L -56,-6 Z"),
        ("3. N. America", "24.2M km²", 960.0, "M -62,-44 L 44,-38 L 30,8 L 12,48 L -28,28 L -58,-10 Z"),
        ("4. S. America", "17.8M km²", 1190.0, "M -28,-48 L 34,-26 L 44,10 L 6,54 L -24,24 L -38,-18 Z"),
    ];

    let cards: Vec<Svgr<'a>> = items
        .iter()
        .enumerate()
        .map(|(idx, &(title, area, cy, shape))| {
            let item_p = ease_out_cubic(clamp01((f - (274.0 + idx as f64 * 4.0)) / 10.0));
            let slide_x = (1.0 - item_p) * -60.0;
            svgr!(
                <g opacity={format!("{item_p:.4}")} transform={format!("translate({slide_x:.2}, 0)")}>
                    <text x="128" y={format!("{:.1}", cy - 8.0)} font-family={fonts::STAT_IMPACT} font-size="48" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#f7eb24">{title}</text>
                    <text x="132" y={format!("{:.1}", cy + 36.0)} font-family={fonts::DISPLAY_NEOGROTESK} font-size="30" font-weight="800" fill="#ffffff" opacity="0.92">{area}</text>
                    <g transform={format!("translate(760, {cy:.1}) scale(1.12)")}>
                        <path d={shape} fill="#20b8f0" opacity="0.45" filter="url(#geo-glow-mid-fast)" />
                        <path d={shape} fill="#527a44" stroke="#ffffff" stroke-width="7" stroke-linejoin="round" />
                    </g>
                </g>
            )
        })
        .collect();

    svgr!(
        <g>
            {render_blueprint_fact_sheet_backdrop(1.0)}
            <g transform={format!("translate(540, 860) scale({sc:.4}) translate(-540, -860)")}>
                <text x="760" y="340" font-family={fonts::STAT_IMPACT} font-size="92" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#ffffff" opacity={format!("{p:.4}")} text-anchor="middle">{"33%"}</text>
                {cards}
            </g>
        </g>
    )
}

/// Act 8 (`f316..=360`): Color-Matched Region Tags + Landform Tag + 4-Octave Molten-Fire Frontline Seam.
fn render_act8_choropleth_tags_and_molten_seam<'a>(f: f64, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = clamp01((f - 316.0) / 44.0);
    let scale = lerp(1.04, 1.14, ease_out_cubic(t));
    let seam_d = "M 180 780 Q 380 860 560 835 T 920 710";

    svgr!(
        <g>
            {map_plate(ctx, "map_asia", scale, lerp(-14.0, 14.0, t), lerp(-10.0, 12.0, t))}
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette)" opacity="0.78" />
            {render_molten_frontline_seam(f, 320.0, 26.0, seam_d, 860.0, 6.5, 1.0)}
            {render_color_matched_region_tag(f, 318.0, 440.0, 960.0, 290.0, 1110.0, "South Asia", "#22a830", "#ffffff", 34)}
            {render_color_matched_region_tag(f, 323.0, 410.0, 650.0, 270.0, 520.0, "Central Asia", "#c62e14", "#ffffff", 34)}
            {render_color_matched_region_tag(f, 328.0, 760.0, 680.0, 770.0, 530.0, "East Asia", "#c8c81e", "#1c1e16", 34)}
            {render_color_matched_region_tag(f, 333.0, 560.0, 835.0, 690.0, 965.0, "Himalayas", colors::LANDFORM_CHARCOAL_TAG, "#ffffff", 30)}
        </g>
    )
}

fn main() -> std::process::ExitCode {
    let media = build_media_provider();
    let video = GeoverumMechanicsShowcase;
    fframes::cli::new(
        &video,
        fframes::RenderOptions {
            media: Some(&media),
            ..Default::default()
        },
    )
    .preview(fframes_native_player::cli_preview)
    .renderers(fframes_skia_renderer::cli::SkiaRenderers::gpu(
        fframes_skia_renderer::SkiaPipelineConfig::default(),
    ))
    .run()
}
