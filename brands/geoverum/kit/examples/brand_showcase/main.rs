//! Geoverum Brand Profile Visual Proof Showcase (1080×1920 @ 30 FPS, 180 frames / 6.0s).
//!
//! Renders real Natural Earth 1:10m cartography with `fframes-geoverum-kit` across six scenes
//! demonstrating calibrated color grading, normal-composited 3-octave Deep Glow, neo-grotesque &
//! historical serif typography, organic fractal reveals, 12-province cascades, yellow highlighter
//! tape, bi-directional 9-frame 18px white-bar wipes, flood/pinstripe hatching, word-morph,
//! diagonal split-screen, acronym expansion, compact population counters, and dual subtitle bands.

mod geo;

use fframes::{
    AudioMap, Color, Duration, DynamicMediaProvider, FFramesContext, Frame, RawFontData, Svgr,
    Video, svgr,
};
use std::sync::Arc;
use fframes_geoverum_kit::{
    camera::{CameraState, clamp01, ease_out_cubic, lerp},
    glow::{GlowPreset, standard_defs},
    map_layers::{
        WipeDirection, continuity_wipe_x_dir, eval_organic_spread_radius, eval_police_siren_phase,
        eval_province_cascade_progress, render_bent_leader_callout, render_oval_lasso,
        render_population_counter_badge, render_wipe_divider_dir,
    },
    tokens::{FPS, HEIGHT, WIDTH, colors, fonts, timing},
    typography::{
        EditorialCue, eval_acronym_expansion, eval_word_morph_collapse, render_editorial_subtitle,
        render_highlighter_tape_label, render_historical_serif_stamp,
    },
};

fn load_geoverum_fonts() -> DynamicMediaProvider<'static> {
    let fonts: &[(&str, &'static [u8])] = &[
        ("Inter_18pt-ExtraBold.ttf", include_bytes!("../../../../../assets/fonts/Inter_18pt-ExtraBold.ttf")),
        ("Montserrat-ExtraBold.ttf", include_bytes!("../../../../../assets/fonts/Montserrat-ExtraBold.ttf")),
        ("Montserrat-Black.ttf", include_bytes!("../../../../../assets/fonts/Montserrat-Black.ttf")),
        ("PTSerif-Regular.ttf", include_bytes!("../../../../../assets/fonts/PTSerif-Regular.ttf")),
        ("Roboto-Medium.ttf", include_bytes!("../../../../../assets/fonts/Roboto-Medium.ttf")),
    ];
    fonts.iter().fold(DynamicMediaProvider::default(), |p, &(name, bytes)| {
        p.with_font(RawFontData {
            file_name: name.to_string(),
            data: Arc::new(bytes),
        })
    })
}

const TOTAL_FRAMES: usize = 180; // 6.00s @ 30 FPS

const SUBTITLES_DEFAULT: &[EditorialCue<'static>] = &[
    EditorialCue { start_f: 1.0, end_f: 30.0, text: "Most people think they're the same" },
    EditorialCue { start_f: 31.0, end_f: 60.0, text: "Holland is just two of 12 provinces" },
    EditorialCue { start_f: 61.0, end_f: 90.0, text: "60% would be underwater without dikes" },
    EditorialCue { start_f: 91.0, end_f: 120.0, text: "this old word changed to Dutch" },
    EditorialCue { start_f: 121.0, end_f: 150.0, text: "made up of 7 federal emirates" },
];

const SUBTITLES_ALT_LOW: &[EditorialCue<'static>] = &[
    EditorialCue { start_f: 151.0, end_f: 180.0, text: "surrounded completely by Canada" },
];

pub struct GeoverumBrandShowcase;

impl Video for GeoverumBrandShowcase {
    const FPS: usize = FPS;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::hex(colors::OCEAN_COASTAL_DAYLIGHT);

    fn duration(&self) -> Duration<'_> {
        Duration::Frames(TOTAL_FRAMES)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let f = (frame.index + 1) as f64;
        let scene = if f <= 30.0 {
            render_scene1_daylight_europe_glow(f)
        } else if f <= 60.0 {
            render_scene2_provinces_highlighter(f)
        } else if f <= 90.0 {
            render_scene3_wipe_and_flood(f)
        } else if f <= 120.0 {
            render_scene4_historical_atlas_morph(f)
        } else if f <= 150.0 {
            render_scene5_arabian_split_acronym(f)
        } else {
            render_scene6_enclave_counter_siren(f)
        };

        let subtitle = if f <= 150.0 {
            render_editorial_subtitle(f, SUBTITLES_DEFAULT, timing::SUBTITLE_CALIBRATED_Y)
        } else {
            render_editorial_subtitle(f, SUBTITLES_ALT_LOW, timing::SUBTITLE_ALT_LOW_Y)
        };

        svgr!(
            <svg viewBox="0 0 1080 1920" width="1080" height="1920" xmlns="http://www.w3.org/2000/svg">
                {standard_defs()}
                {scene}
                {subtitle}
            </svg>
        )
    }
}

/// Beat 1 (f1..=30): Daylight North Sea teal, olive-moss Europe, organic fractal Holland spread,
/// cobalt Netherlands with 2.5px white rim, and normal-composited 3-octave Deep Glow in Inter 18pt.
fn render_scene1_daylight_europe_glow<'a>(f: f64) -> Svgr<'a> {
    let t = clamp01((f - 1.0) / 29.0);
    let cam = CameraState {
        scale: lerp(1.06, 1.18, ease_out_cubic(t)),
        rot_deg: lerp(1.2, 3.6, t),
        pitch_deg: 16.0,
        screen_cx: 540.0,
        screen_cy: 980.0,
    };
    let tf = cam.svg_transform(540.0, 960.0);
    let spread_r = eval_organic_spread_radius(f, 4.0, timing::ORGANIC_SPREAD_FRAMES, 260.0);

    let (rb_w, rb_m, rb_t) = GlowPreset::RoyalBlue.colors();
    let (cr_w, cr_m, cr_t) = GlowPreset::Crimson.colors();
    let (or_w, or_m, or_t) = GlowPreset::Orange.colors();

    svgr!(
        <g>
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::OCEAN_COASTAL_DAYLIGHT} />
            <g transform={tf}>
                <defs>
                    <mask id="holland-organic-mask">
                        <circle cx="485" cy="955" r={spread_r} fill="#ffffff" filter="url(#geo-organic-edge)" />
                    </mask>
                </defs>
                // Temperate olive-moss European landmass
                <path d={geo::EU_LAND} fill={colors::LAND_TEMPERATE_MOSS} stroke="#3f4a28" stroke-width="1.4" />
                // Extruded bottom-right territory shadow
                <path d={geo::NL_PATH} transform="translate(10 13)" fill="#000000" opacity="0.48" filter="url(#geo-extrude-shadow)" />
                // Cobalt Netherlands with 2.5px crisp white rim
                <path d={geo::NL_PATH} fill={colors::COBALT_TERRITORY_FILL} fill-opacity="0.90" stroke="#ffffff" stroke-width="2.5" />
                // Organic fractal-revealed Holland ochre-amber block
                <g mask="url(#holland-organic-mask)">
                    <path d={geo::HOLLAND_PATH} fill={colors::HOLLAND_AMBER_FILL} stroke="#ffffff" stroke-width="2.4" />
                </g>
            </g>

            // Subtle daylight vignette (<10%)
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette-daylight)" />

            // Normal-composited 3-octave Deep Glow hero comparison in Inter 18pt ExtraBold
            <g transform="rotate(2.2 540 590)">
                // Netherlands (RoyalBlue glow)
                <text x="300" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="84" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={rb_w} opacity="0.72" text-anchor="middle" filter="url(#geo-glow-wide)">{"Netherlands"}</text>
                <text x="300" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="84" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={rb_m} opacity="0.90" text-anchor="middle" filter="url(#geo-glow-mid)">{"Netherlands"}</text>
                <text x="300" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="84" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={rb_t} opacity="0.96" text-anchor="middle" filter="url(#geo-glow-tight)">{"Netherlands"}</text>
                <text x="300" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="84" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{"Netherlands"}</text>

                // != (Crimson glow)
                <text x="615" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="90" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={cr_w} opacity="0.78" text-anchor="middle" filter="url(#geo-glow-wide)">{"≠"}</text>
                <text x="615" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="90" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={cr_m} opacity="0.94" text-anchor="middle" filter="url(#geo-glow-mid)">{"≠"}</text>
                <text x="615" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="90" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={cr_t} opacity="0.98" text-anchor="middle" filter="url(#geo-glow-tight)">{"≠"}</text>
                <text x="615" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="90" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{"≠"}</text>

                // Holland (Orange glow)
                <text x="845" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="84" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={or_w} opacity="0.72" text-anchor="middle" filter="url(#geo-glow-wide)">{"Holland"}</text>
                <text x="845" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="84" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={or_m} opacity="0.90" text-anchor="middle" filter="url(#geo-glow-mid)">{"Holland"}</text>
                <text x="845" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="84" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={or_t} opacity="0.96" text-anchor="middle" filter="url(#geo-glow-tight)">{"Holland"}</text>
                <text x="845" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="84" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{"Holland"}</text>
            </g>
        </g>
    )
}

/// Beat 2 (f31..=60): 12-province cascade illumination, isolated pale ice-cyan North/South Holland,
/// 12-frame white oval lasso, and sharp rx=0 editorial yellow highlighter tape labels.
fn render_scene2_provinces_highlighter<'a>(f: f64) -> Svgr<'a> {
    let t = clamp01((f - 31.0) / 29.0);
    let cam = CameraState {
        scale: lerp(1.52, 1.72, ease_out_cubic(t)),
        rot_deg: lerp(-2.0, 1.5, t),
        pitch_deg: 14.0,
        screen_cx: 540.0,
        screen_cy: 950.0,
    };
    let tf = cam.svg_transform(530.0, 955.0);

    let prov_nodes: Vec<Svgr<'a>> = geo::NL_PROVS
        .iter()
        .enumerate()
        .map(|(i, &(name, path))| {
            let p = eval_province_cascade_progress(f, 31.0, i);
            let is_holland = name.contains("Holland");
            let fill = if is_holland && f >= 42.0 {
                colors::PROVINCE_ACTIVE_CYAN
            } else if p > 0.35 {
                colors::PROVINCE_CASCADE_ICE
            } else {
                colors::COBALT_TERRITORY_FILL
            };
            let stroke = if is_holland && f >= 42.0 {
                "#e6f020"
            } else {
                colors::PROVINCE_BORDER_LIME
            };
            svgr!(
                <path d={path} fill={fill} stroke={stroke} stroke-width="1.5" />
            )
        })
        .collect();

    let lasso = render_oval_lasso(f, 36.0, None, 480.0, 945.0, 95.0, 165.0, 12.0, 3.6);
    let hl_north = render_highlighter_tape_label(f, 40.0, "hl-nh", "North Holland", 170.0, 795.0, 345.0, 40);
    let hl_amst = render_highlighter_tape_label(f, 44.0, "hl-ams", "Amsterdam", 525.0, 905.0, 275.0, 36);

    svgr!(
        <g>
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::OCEAN_COASTAL_DAYLIGHT} />
            <g transform={tf}>
                <path d={geo::EU_LAND} fill={colors::LAND_TEMPERATE_MOSS} stroke="#3f4a28" stroke-width="1.2" />
                <path d={geo::NL_PATH} transform="translate(8 11)" fill="#000000" opacity="0.52" filter="url(#geo-extrude-shadow)" />
                {Svgr::from(prov_nodes)}
                <path d={geo::NL_PATH} fill="none" stroke="#ffffff" stroke-width="2.2" />
                {lasso}
            </g>
            {hl_north}
            {hl_amst}
        </g>
    )
}

/// Beat 3 (f61..=90): Live 9-frame Right-to-Left continuity wipe (18px white bar, late-peaking LUT)
/// revealing Flood Dramatic World (-48deg hatch, dry amber land, rotated 60% stat & bent leader).
fn render_scene3_wipe_and_flood<'a>(f: f64) -> Svgr<'a> {
    let wipe_start = 62.0;
    let wipe_x = continuity_wipe_x_dir(f, wipe_start, WipeDirection::RightToLeft);
    let t = clamp01((f - 61.0) / 29.0);
    let cam = CameraState {
        scale: lerp(1.58, 1.72, t),
        rot_deg: lerp(1.5, 4.2, t),
        pitch_deg: 15.0,
        screen_cx: 540.0,
        screen_cy: 980.0,
    };
    let tf = cam.svg_transform(530.0, 960.0);
    let leader = render_bent_leader_callout(
        f,
        71.0,
        460.0,
        820.0,
        540.0,
        680.0,
        920.0,
        "Below Sea Level",
        42,
        GlowPreset::Cyan,
    );
    let stat_op = ease_out_cubic((f - 70.0) / 10.0);

    svgr!(
        <g>
            <defs>
                <clipPath id="wipe-left-old">
                    <rect x="0" y="0" width={wipe_x} height={HEIGHT} />
                </clipPath>
                <clipPath id="wipe-right-new">
                    <rect x={wipe_x} y="0" width={(WIDTH as f64 - wipe_x).max(0.0)} height={HEIGHT} />
                </clipPath>
                <clipPath id="nl-flood-zone">
                    <rect x="0" y="0" width="540" height={HEIGHT} />
                </clipPath>
                <clipPath id="nl-dry-zone">
                    <rect x="540" y="0" width="600" height={HEIGHT} />
                </clipPath>
            </defs>

            // Left side (before wipe): Daylight hypsometric Below Sea Level map
            <g clip-path="url(#wipe-left-old)">
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::OCEAN_COASTAL_DAYLIGHT} />
                <g transform={tf.clone()}>
                    <path d={geo::EU_LAND} fill={colors::LAND_TEMPERATE_MOSS} />
                    <path d={geo::NL_PATH} fill={colors::BELOW_SEA_LIME} stroke="#ffffff" stroke-width="2.0" />
                    <g clip-path="url(#nl-flood-zone)">
                        <path d={geo::NL_PATH} fill={colors::BELOW_SEA_CYAN} />
                    </g>
                </g>
            </g>

            // Right side (after wipe): Flood Dramatic World with -48deg blue hatch + amber dry land
            <g clip-path="url(#wipe-right-new)">
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::OCEAN_FLOOD_DRAMATIC} />
                <g transform={tf}>
                    <path d={geo::EU_LAND} fill={colors::LAND_TEMPERATE_DARK} />
                    <g clip-path="url(#nl-flood-zone)">
                        <path d={geo::NL_PATH} fill={colors::OCEAN_FLOOD_DRAMATIC} />
                        <path d={geo::NL_PATH} fill="url(#geo-flood-hatch)" stroke="#4ea0d9" stroke-width="1.8" />
                    </g>
                    <g clip-path="url(#nl-dry-zone)">
                        <path d={geo::NL_PATH} fill={colors::FLOOD_DRY_LAND_ORANGE} stroke="#ffe6b5" stroke-width="1.6" />
                    </g>
                </g>
                // Coastline-aligned rotated 60% hero stat inside flooded zone
                <g opacity={stat_op} transform="rotate(-58 490 980)">
                    <text x="494" y="1028" font-family={fonts::STAT_IMPACT} font-size="168" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#000000" opacity="0.55" text-anchor="middle" filter="url(#geo-text-shadow)">{"60%"}</text>
                    <text x="490" y="1024" font-family={fonts::STAT_IMPACT} font-size="168" font-weight={fonts::STAT_IMPACT_WEIGHT} fill="#ffffff" text-anchor="middle">{"60%"}</text>
                </g>
                {leader}
            </g>

            // Calibrated 18px pure white vertical wipe divider bar
            {render_wipe_divider_dir(f, wipe_start, WipeDirection::RightToLeft)}
        </g>
    )
}

/// Beat 4 (f91..=120): Historical Parchment / Atlas World, lat/lon graticule, petrol-teal HRE +
/// vertical pinstripe cultural zone, PT Serif era stamps, and Deutsch -> Dutch word-morph.
fn render_scene4_historical_atlas_morph<'a>(f: f64) -> Svgr<'a> {
    let t = clamp01((f - 91.0) / 29.0);
    let cam = CameraState {
        scale: lerp(1.02, 1.12, t),
        rot_deg: lerp(-3.5, 2.5, t),
        pitch_deg: 10.0,
        screen_cx: 540.0,
        screen_cy: 1020.0,
    };
    let tf = cam.svg_transform(540.0, 980.0);

    // Subtle vintage graticule grid
    let mut grid_nodes: Vec<Svgr<'a>> = Vec::new();
    for x in (0..=1080).step_by(120) {
        grid_nodes.push(svgr!(<line x1={x} y1="0" x2={x} y2={HEIGHT} stroke="#2a302d" stroke-width="1" opacity="0.22" />));
    }
    for y in (0..=1920).step_by(120) {
        grid_nodes.push(svgr!(<line x1="0" y1={y} x2={WIDTH} y2={y} stroke="#2a302d" stroke-width="1" opacity="0.22" />));
    }

    // Word morph Deutsch -> Dutch (f96..f112)
    let (drop_scale, slash_op, close_p) = eval_word_morph_collapse(f, 96.0);
    let dx_d = lerp(245.0, 325.0, close_p);
    let dx_ut = lerp(430.0, 465.0, close_p);
    let dx_ch = lerp(690.0, 625.0, close_p);

    let stamp_era = render_historical_serif_stamp("19TH CENTURY", 540.0, 385.0, 56, 6.0, 0.96);
    let stamp_yr = render_historical_serif_stamp("1809", 540.0, 465.0, 74, 4.0, 0.96);

    svgr!(
        <g>
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::HISTORICAL_ATLAS_OCEAN} />
            <g transform={tf}>
                <path d={geo::HIST_LAND} fill={colors::HISTORICAL_ATLAS_LAND} stroke="#8f7860" stroke-width="1.2" />
                <path d={geo::HRE_CORE} transform="translate(8 10)" fill="#000000" opacity="0.38" filter="url(#geo-extrude-shadow)" />
                <path d={geo::HRE_CORE} fill={colors::HISTORICAL_EMPIRE_TEAL} />
                <path d={geo::HRE_CORE} fill={colors::HISTORICAL_CULTURAL_BLUE} fill-opacity="0.58" />
                <path d={geo::HRE_CORE} fill="url(#geo-vertical-pinstripe)" stroke="#0d4a66" stroke-width="1.4" />
            </g>
            {Svgr::from(grid_nodes)}
            {stamp_era}
            {stamp_yr}

            // Deutsch -> Dutch etymology word-morph in Emphasis Yellow (#f9ff0f)
            <g>
                <text x={dx_d} y="660" font-family={fonts::DISPLAY_NEOGROTESK} font-size="112" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.65" filter="url(#geo-text-shadow)">{"D"}</text>
                <text x={dx_d} y="656" font-family={fonts::DISPLAY_NEOGROTESK} font-size="112" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={colors::EMPHASIS_YELLOW}>{"D"}</text>

                <g transform={format!("translate(360 622) scale({drop_scale:.4}) translate(-360 -622)")}>
                    <text x="330" y="656" font-family={fonts::DISPLAY_NEOGROTESK} font-size="112" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={colors::EMPHASIS_YELLOW}>{"e"}</text>
                    <line x1="332" y1="668" x2="388" y2="574" stroke={colors::CRIMSON_GLOW} stroke-width="9" stroke-linecap="round" opacity={slash_op} />
                </g>

                <text x={dx_ut} y="660" font-family={fonts::DISPLAY_NEOGROTESK} font-size="112" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.65" filter="url(#geo-text-shadow)">{"ut"}</text>
                <text x={dx_ut} y="656" font-family={fonts::DISPLAY_NEOGROTESK} font-size="112" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={colors::EMPHASIS_YELLOW}>{"ut"}</text>

                <g transform={format!("translate(612 622) scale({drop_scale:.4}) translate(-612 -622)")}>
                    <text x="582" y="656" font-family={fonts::DISPLAY_NEOGROTESK} font-size="112" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={colors::EMPHASIS_YELLOW}>{"s"}</text>
                    <line x1="585" y1="668" x2="638" y2="574" stroke={colors::CRIMSON_GLOW} stroke-width="9" stroke-linecap="round" opacity={slash_op} />
                </g>

                <text x={dx_ch} y="660" font-family={fonts::DISPLAY_NEOGROTESK} font-size="112" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.65" filter="url(#geo-text-shadow)">{"ch"}</text>
                <text x={dx_ch} y="656" font-family={fonts::DISPLAY_NEOGROTESK} font-size="112" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={colors::EMPHASIS_YELLOW}>{"ch"}</text>
            </g>
        </g>
    )
}

/// Beat 5 (f121..=150): Arabian Golden Desert biome, 3-way tilted diagonal split-screen
/// (UAE cyan | Abu Dhabi emerald-teal | Dubai amber-orange), and UAE acronym expansion.
fn render_scene5_arabian_split_acronym<'a>(f: f64) -> Svgr<'a> {
    let (lp, rp, comp_a) = eval_acronym_expansion(f, 124.0);
    let ux = lerp(395.0, 115.0, lp);
    let ax = lerp(520.0, 395.0, lp * 0.7);
    let ex = lerp(645.0, 625.0, rp);

    svgr!(
        <g>
            <defs>
                <clipPath id="split-top-left">
                    <polygon points="0,0 590,0 500,980 0,1040" />
                </clipPath>
                <clipPath id="split-top-right">
                    <polygon points="590,0 1080,0 1080,910 500,980" />
                </clipPath>
                <clipPath id="split-bottom">
                    <polygon points="0,1040 1080,910 1080,1920 0,1920" />
                </clipPath>
            </defs>

            // Panel 1: UAE Cyan over Arabian Desert
            <g clip-path="url(#split-top-left)">
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="#103744" />
                <g transform="translate(-260 -360) scale(1.05)">
                    <path d={geo::ARAB_LAND} fill={colors::LAND_DESERT_ARABIAN} stroke="#cfa770" stroke-width="1.4" />
                    <path d={geo::UAE_PATH} transform="translate(6 8)" fill="#000000" opacity="0.4" filter="url(#geo-extrude-shadow)" />
                    <path d={geo::UAE_PATH} fill={colors::UAE_CYAN_FILL} stroke="#ffffff" stroke-width="2.5" />
                </g>
                <text x="270" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle" filter="url(#geo-text-shadow)">{"UAE"}</text>
                <text x="270" y="608" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{"UAE"}</text>
            </g>

            // Panel 2: Abu Dhabi Emerald-Teal
            <g clip-path="url(#split-top-right)">
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="#103744" />
                <g transform="translate(260 -360) scale(1.05)">
                    <path d={geo::ARAB_LAND} fill={colors::LAND_DESERT_ARABIAN} stroke="#cfa770" stroke-width="1.4" />
                    <path d={geo::ABU_DHABI_PATH} transform="translate(6 8)" fill="#000000" opacity="0.4" filter="url(#geo-extrude-shadow)" />
                    <path d={geo::ABU_DHABI_PATH} fill={colors::ABU_DHABI_TEAL_GREEN} stroke="#ffffff" stroke-width="2.5" />
                </g>
                <text x="820" y="610" font-family={fonts::DISPLAY_NEOGROTESK} font-size="56" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle" filter="url(#geo-text-shadow)">{"Abu Dhabi"}</text>
                <text x="820" y="608" font-family={fonts::DISPLAY_NEOGROTESK} font-size="56" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{"Abu Dhabi"}</text>
            </g>

            // Panel 3: Dubai Amber-Orange
            <g clip-path="url(#split-bottom)">
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="#103744" />
                <g transform="translate(-510 -340) scale(1.75)">
                    <path d={geo::ARAB_LAND} fill={colors::LAND_DESERT_ARABIAN} stroke="#cfa770" stroke-width="1.2" />
                    <path d={geo::UAE_PATH} fill={colors::COBALT_TERRITORY_FILL} fill-opacity="0.45" stroke="#ffffff" stroke-width="1.4" />
                    <path d={geo::DUBAI_PATH} fill={colors::DUBAI_AMBER_ORANGE} stroke="#ffffff" stroke-width="2.2" />
                </g>
                <text x="540" y="1220" font-family={fonts::DISPLAY_NEOGROTESK} font-size="74" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.55" text-anchor="middle" filter="url(#geo-text-shadow)">{"Dubai"}</text>
                <text x="540" y="1216" font-family={fonts::DISPLAY_NEOGROTESK} font-size="74" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{"Dubai"}</text>
            </g>

            // Crisp angled -7.5deg diagonal white split dividers
            <line x1="590" y1="0" x2="500" y2="980" stroke="#ffffff" stroke-width="12" />
            <line x1="0" y1="1040" x2="1080" y2="910" stroke="#ffffff" stroke-width="12" />

            // Acronym expansion ribbon: U-nited A-rab E-mirates (with clean drop shadow over desert sand)
            <g>
                <text x={ux + 2.0} y="253" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.65" filter="url(#geo-text-shadow)">{"U"}</text>
                <text x={ux + 52.0} y="253" font-family={fonts::DISPLAY_NEOGROTESK} font-size="54" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity={comp_a * 0.65} filter="url(#geo-text-shadow)">{"nited"}</text>
                <text x={ax + 2.0} y="253" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.65" filter="url(#geo-text-shadow)">{"A"}</text>
                <text x={ax + 52.0} y="253" font-family={fonts::DISPLAY_NEOGROTESK} font-size="54" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity={comp_a * 0.65} filter="url(#geo-text-shadow)">{"rab"}</text>
                <text x={ex + 2.0} y="253" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.65" filter="url(#geo-text-shadow)">{"E"}</text>
                <text x={ex + 46.0} y="253" font-family={fonts::DISPLAY_NEOGROTESK} font-size="54" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity={comp_a * 0.65} filter="url(#geo-text-shadow)">{"mirates"}</text>

                <text x={ux} y="250" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={colors::EMPHASIS_YELLOW}>{"U"}</text>
                <text x={ux + 50.0} y="250" font-family={fonts::DISPLAY_NEOGROTESK} font-size="54" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" opacity={comp_a}>{"nited"}</text>
                <text x={ax} y="250" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={colors::EMPHASIS_YELLOW}>{"A"}</text>
                <text x={ax + 50.0} y="250" font-family={fonts::DISPLAY_NEOGROTESK} font-size="54" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" opacity={comp_a}>{"rab"}</text>
                <text x={ex} y="250" font-family={fonts::DISPLAY_NEOGROTESK} font-size="68" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill={colors::EMPHASIS_YELLOW}>{"E"}</text>
                <text x={ex + 44.0} y="250" font-family={fonts::DISPLAY_NEOGROTESK} font-size="54" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" opacity={comp_a}>{"mirates"}</text>
            </g>
        </g>
    )
}

/// Beat 6 (f151..=180): Sub-Arctic / North American forest enclave, glowing #f9ff0f perimeter,
/// compact yellow-outlined population counter badge (👤 54), police siren strobe, and 80.75% alt-low subtitle.
fn render_scene6_enclave_counter_siren<'a>(f: f64) -> Svgr<'a> {
    let t = clamp01((f - 151.0) / 29.0);
    let cam = CameraState {
        scale: lerp(1.6, 1.85, ease_out_cubic(t)),
        rot_deg: lerp(2.0, -3.0, t),
        pitch_deg: 12.0,
        screen_cx: 540.0,
        screen_cy: 1080.0,
    };
    let tf = cam.svg_transform(420.0, 820.0);
    let (is_red, siren_alpha) = eval_police_siren_phase(f, 155.0);
    let siren_color = if is_red { colors::CRIMSON_GLOW } else { colors::ROYAL_BLUE_GLOW };
    let pop_badge = render_population_counter_badge(540.0, 620.0, "54", 124.0, ease_out_cubic((f - 153.0) / 8.0));
    let (yw, ym, yt) = GlowPreset::EmphasisYellow.colors();

    svgr!(
        <g>
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill={colors::OCEAN_ARCTIC_DEEP} />
            <g transform={tf}>
                <path d={geo::CA_MN_PATH} fill={colors::LAND_FOREST_DARK} stroke="#445f36" stroke-width="1.2" />
                // Canada side translucent cool tint
                <rect x="0" y="0" width="1080" height="760" fill={colors::BORDER_TINT_NAVY} fill-opacity="0.32" />
                // Glowing 49th parallel cyan laser border
                <line x1="-200" y1="760" x2="1280" y2="760" stroke={colors::CYAN_NEON} stroke-width="5" filter="url(#geo-line-glow-mid)" />
                <line x1="-200" y1="760" x2="1280" y2="760" stroke="#ffffff" stroke-width="2.4" />
                // Minnesota & glowing yellow Angle Inlet enclave perimeter
                <path d={geo::MN_PATH} fill="#3c5a2d" stroke={yw} stroke-width="9" opacity="0.55" filter="url(#geo-border-glow-wide)" />
                <path d={geo::MN_PATH} fill="none" stroke={ym} stroke-width="5" opacity="0.88" filter="url(#geo-border-glow-mid)" />
                <path d={geo::MN_PATH} fill="none" stroke={yt} stroke-width="2.6" />
            </g>

            // Vertical pin stem + naked white Angle Inlet label + compact yellow population badge
            <line x1="540" y1="735" x2="540" y2="935" stroke="#ffffff" stroke-width="2.6" />
            <circle cx="540" cy="935" r="6" fill="#ffffff" />
            <text x="540" y="704" font-family={fonts::DISPLAY_NEOGROTESK} font-size="48" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#000000" opacity="0.7" text-anchor="middle" filter="url(#geo-text-shadow)">{"Angle Inlet"}</text>
            <text x="540" y="700" font-family={fonts::DISPLAY_NEOGROTESK} font-size="48" font-weight={fonts::DISPLAY_NEOGROTESK_WEIGHT} fill="#ffffff" text-anchor="middle">{"Angle Inlet"}</text>
            {pop_badge}

            // Smooth gradient police siren strobe wash (10f red / 10f blue, zero hard seam)
            <defs>
                <linearGradient id="siren-grad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color={siren_color} stop-opacity="0.0" />
                    <stop offset="100%" stop-color={siren_color} stop-opacity={siren_alpha * 0.72} />
                </linearGradient>
            </defs>
            <rect x="0" y="1120" width={WIDTH} height="800" fill="url(#siren-grad)" />
            <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette)" />
        </g>
    )
}

fn main() -> std::process::ExitCode {
    let media = load_geoverum_fonts();
    let video = GeoverumBrandShowcase;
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
