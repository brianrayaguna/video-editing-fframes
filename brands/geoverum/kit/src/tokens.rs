//! Geoverum design tokens for canvas geometry, typography, color worlds, motion timing, and audio.

pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
pub const FPS: usize = 30;

/// Font families matched to `assets/fonts/MANIFEST.json`.
pub mod fonts {
    /// 1:1 glyph match for crisp neo-grotesque European/geopolitical hero titles & highlighter labels.
    pub const DISPLAY_NEOGROTESK: &str = "Inter 18pt";
    pub const DISPLAY_NEOGROTESK_WEIGHT: u16 = 800;

    pub const DISPLAY_NEOGROTESK_BOLD: &str = "Inter 24pt";
    pub const DISPLAY_NEOGROTESK_BOLD_WEIGHT: u16 = 700;

    /// Wide geometric display for terrain ridges and broad cartographic labels.
    pub const DISPLAY_HEAVY: &str = "Montserrat";
    pub const DISPLAY_HEAVY_WEIGHT: u16 = 800;

    pub const STAT_IMPACT: &str = "Montserrat";
    pub const STAT_IMPACT_WEIGHT: u16 = 900;

    /// Classic editorial serif strictly for historical era chapter cards & vintage year stamps (1809).
    pub const HISTORICAL_SERIF: &str = "PT Serif";
    pub const HISTORICAL_SERIF_WEIGHT: u16 = 400;
    pub const HISTORICAL_SERIF_BOLD_WEIGHT: u16 = 700;

    /// Clean lower-third editorial narration subtitles.
    pub const SUBTITLE_EDITORIAL: &str = "Roboto";
    pub const SUBTITLE_EDITORIAL_WEIGHT: u16 = 500;
    pub const SUBTITLE_EDITORIAL_SIZE: usize = 46;

    /// Expressive italic annotation script for organic island labels, character tags, and constellation nodes.
    pub const ANNOTATION_HANDWRITTEN: &str = "Instrument Serif";
    pub const ANNOTATION_HANDWRITTEN_WEIGHT: u16 = 400;

    pub const TELEMETRY_MONO: &str = "IBM Plex Mono";
    pub const TELEMETRY_MONO_WEIGHT: u16 = 600;
}

/// Color tokens across Geoverum's cartographic worlds, 2D cross-sections, and calibrated accents.
pub mod colors {
    // Satellite Realistic World (Moody + Daylight Coastal + Flood Hazard)
    pub const OCEAN_DEEP: &str = "#082838";
    pub const OCEAN_MID: &str = "#0d3d4f";
    pub const OCEAN_COASTAL_DAYLIGHT: &str = "#275e64";
    pub const OCEAN_SHELF: &str = "#286878";
    pub const OCEAN_FLOOD_DRAMATIC: &str = "#172f39";
    pub const OCEAN_ARCTIC_DEEP: &str = "#0f212d";
    pub const OCEAN_SKERRY_DARK: &str = "#15271b";
    pub const LAND_TEMPERATE_DARK: &str = "#3a4224";
    pub const LAND_TEMPERATE_MOSS: &str = "#505d33";
    pub const LAND_FOREST_DARK: &str = "#304825";
    pub const LAND_DESERT_WARM: &str = "#c8ae8b";
    pub const LAND_DESERT_ARABIAN: &str = "#f6d29b";
    pub const SEA_ICE_WINTER: &str = "#ddeef3";

    // Tonal-In-Fill Country Label Pairs (Gibraltar / Opposing Territory Grammar)
    pub const TONAL_ORANGE_FILL: &str = "#e8962e";
    pub const TONAL_ORANGE_INK: &str = "#b83b0a";
    pub const TONAL_CYAN_FILL: &str = "#8cc4f0";
    pub const TONAL_CYAN_INK: &str = "#1842b8";

    // Orbital 3D Globe & 2D Cross-Section Strata Worlds
    pub const SPACE_BACKDROP: &str = "#051118";
    pub const ATMOSPHERE_RIM: &str = "#38a8c8";
    pub const CUTAWAY_SKY: &str = "#f4f8fa";
    pub const CUTAWAY_SKY_PERIWINKLE: &str = "#adc8f2";
    pub const CUTAWAY_SEA_SHALLOW: &str = "#2a7ca8";
    pub const CUTAWAY_SEA_ABYSSAL: &str = "#14344d";
    pub const CUTAWAY_CANYON_ROCK: &str = "#96825e";
    pub const CUTAWAY_BEDROCK: &str = "#1a2026";

    // Abyss Spotlight, Blueprint Fact-Sheet & 35mm Archival Film Worlds
    pub const ABYSS_OCEAN_VOID: &str = "#040d14";
    pub const NEON_MONEY_GREEN: &str = "#6eff5e";
    pub const RUBBER_STAMP_CRIMSON: &str = "#e60808";
    pub const LEADERBOARD_BG_NAVY: &str = "#082848";
    pub const LEADERBOARD_HIGHLIGHT_YELLOW: &str = "#f2ee22";
    pub const BLUEPRINT_FACT_BG: &str = "#0858a8";
    pub const BLUEPRINT_RANK_BG: &str = "#2b6b94";
    pub const FILM_SPROCKET_BLACK: &str = "#08080a";
    pub const FILM_PROJECTOR_INDIGO: &str = "#241b35";
    pub const FILM_HALATION_MAGENTA: &str = "#c96ba8";
    pub const FILM_EDGE_CODE_AMBER: &str = "#e08844";

    // Thermal Climate, Molten Conflict & Landlocked Isolation Worlds
    pub const THERMAL_COLD_CYAN: &str = "#1ca8e8";
    pub const THERMAL_WARM_CORAL: &str = "#e87464";
    pub const INFERNO_LAND_BRONZE: &str = "#d87220";
    pub const INFERNO_OCEAN_ASH: &str = "#252e28";
    pub const LANDLOCKED_CRIMSON_LAND: &str = "#5b0c0d";
    pub const MOLTEN_SEAM_CORE: &str = "#ffffff";
    pub const MOLTEN_SEAM_INNER: &str = "#fff180";
    pub const MOLTEN_SEAM_MID: &str = "#ff7b14";
    pub const MOLTEN_SEAM_OUTER: &str = "#d9200a";
    pub const BEACON_CYAN: &str = "#4da6ff";
    pub const EDITORIAL_GOLD: &str = "#f9e420";
    pub const FOG_OF_WAR_DARK: &str = "#2f3c4c";
    pub const FOG_OF_WAR_MID: &str = "#485868";
    pub const STORYBOOK_PARCHMENT_BG: &str = "#efe1c6";
    pub const STORYBOOK_ESPRESSO_INK: &str = "#4a321f";
    pub const LANDFORM_CHARCOAL_TAG: &str = "#080808";
    pub const MAP_CHIP_DARK_TRANSLUCENT: &str = "#1a1d1f";

    // Dark Analytical, Blueprint Grid & High-Key Mint Worlds
    pub const ANALYTICAL_OCEAN: &str = "#232527";
    pub const ANALYTICAL_LAND: &str = "#0a0b0c";
    pub const ANALYTICAL_BORDER_ADMIN0: &str = "#181a1c";
    pub const ANALYTICAL_BORDER_ADMIN1: &str = "#1e2022";
    pub const ANALYTICAL_BLUEPRINT_GRID: &str = "#234756";
    pub const ANALYTICAL_MINT_ARCTIC: &str = "#56e2db";
    pub const BORDER_TINT_NAVY: &str = "#828eb8";
    pub const BORDER_TINT_SEPIA: &str = "#3a2a35";

    // Historical Parchment / Atlas World & Archival Cutaway
    pub const HISTORICAL_ATLAS_OCEAN: &str = "#818d85";
    pub const HISTORICAL_ATLAS_LAND: &str = "#ae967f";
    pub const HISTORICAL_CHAPTER_SLATE: &str = "#384440";
    pub const HISTORICAL_EMPIRE_TEAL: &str = "#0a647b";
    pub const HISTORICAL_RUSSIAN_CRIMSON: &str = "#a31f26";
    pub const HISTORICAL_CULTURAL_BLUE: &str = "#1461ae";
    pub const ARCHIVAL_PAPER_BG: &str = "#e0d7b6";
    pub const SERIF_CREAM_INK: &str = "#f0e2c2";

    // Territory & Semantic Accents
    pub const COBALT_TERRITORY_FILL: &str = "#2b6fbe";
    pub const UAE_CYAN_FILL: &str = "#55c4cd";
    pub const ABU_DHABI_TEAL_GREEN: &str = "#54c2ab";
    pub const DUBAI_AMBER_ORANGE: &str = "#d1822a";
    pub const SWEDEN_NEON_GREEN: &str = "#54bd14";
    pub const PROVINCE_CASCADE_ICE: &str = "#6999cd";
    pub const PROVINCE_ACTIVE_CYAN: &str = "#baebfd";
    pub const PROVINCE_BORDER_LIME: &str = "#d8e84a";
    pub const HOLLAND_AMBER_FILL: &str = "#c5821a";
    pub const HOLLAND_GOLD_ORANGE: &str = "#f6ac07";
    pub const FLOOD_DRY_LAND_ORANGE: &str = "#c18623";
    pub const BELOW_SEA_LIME: &str = "#c1e63a";
    pub const BELOW_SEA_CYAN: &str = "#1a94ae";

    pub const TERRACOTTA_FILL: &str = "#e0782d";
    pub const TERRACOTTA_HATCH: &str = "#ffefd9";
    pub const CRIMSON_GLOW: &str = "#ff0822";
    pub const AMBER_GLOW: &str = "#ff781c";
    pub const ROYAL_BLUE_GLOW: &str = "#2980d5";
    pub const CYAN_NEON: &str = "#2ae8ff";
    pub const CYAN_GLOW: &str = "#00b8ff";
    pub const EMERALD_FILL: &str = "#1ec91e";
    pub const EMERALD_GLOW: &str = "#00ff22";
    pub const EMPHASIS_YELLOW: &str = "#f9ff0f";
    pub const HIGHLIGHTER_YELLOW: &str = "#ebf832";
    pub const HIGHLIGHTER_INK: &str = "#262820";
    pub const ROUTE_GOLD: &str = "#ffe600";

    pub const TEXT_HERO: &str = "#ffffff";
    pub const TEXT_SUBTITLE: &str = "#f5f5f5";
}

/// Timing, kinematics, and layout constants at 30 FPS.
pub mod timing {
    pub const SUBTITLE_FADE_IN_FRAMES: f64 = 4.0;
    pub const SUBTITLE_DEFAULT_Y: f64 = 1386.0;
    pub const SUBTITLE_CALIBRATED_Y: f64 = 1372.0; // 71.44% lower-third default center
    pub const SUBTITLE_ALT_LOW_Y: f64 = 1550.0; // ~80.75% of 1920h

    pub const VISUAL_ANTICIPATION_LEAD_FRAMES: f64 = -3.0;
    pub const AV_SYNC_PRELAP_FRAMES: f64 = -3.5;
    pub const PATTERN_INTERRUPT_MEDIAN_S: f64 = 1.935;
    pub const SWOOSH_MEDIAN_FRAMES: f64 = 9.0;
    pub const HOLD_JERK_MAX_PX_F2: f64 = 0.05;
    pub const LIVING_CAMERA_MIN_VEL_PX_F: f64 = 0.05;
    pub const LIVING_CAMERA_MAX_STATIC_RUN_FRAMES: usize = 45;

    pub const CHAR_STAGGER_STEP_FRAMES: f64 = 1.1;
    pub const CHAR_SCALE_DUR_FRAMES: f64 = 4.0;
    pub const CHAR_LINE2_OVERLAP_FRAMES: f64 = 5.0;

    pub const Z_SLAM_START_SCALE: f64 = 4.5;
    pub const Z_SLAM_DUR_FRAMES: f64 = 23.0;
    pub const Z_SLAM_HOOK_DUR_FRAMES: f64 = 12.0;
    pub const Z_SLAM_REVERSE_EXIT_FRAMES: f64 = 8.0;
    pub const CAMERA_FLYTHROUGH_EXIT_FRAMES: f64 = 15.0;
    pub const STATE_COLOR_MORPH_FRAMES: f64 = 10.0;
    pub const IRIS_INK_WIPE_FRAMES: f64 = 8.0;
    pub const ACRONYM_EXPAND_FRAMES: f64 = 28.0;

    pub const HIGHLIGHTER_WIPE_FRAMES: f64 = 13.0;
    pub const WORD_MORPH_SLASH_FRAMES: f64 = 8.0;
    pub const WORD_MORPH_CLOSE_FRAMES: f64 = 8.0;
    pub const SPLIT_SCREEN_IN_FRAMES: f64 = 10.0;
    pub const SPLIT_SCREEN_OUT_FRAMES: f64 = 12.0;

    pub const ORGANIC_SPREAD_FRAMES: f64 = 20.0;
    pub const FLAG_MASK_REVEAL_FRAMES: f64 = 15.0;
    pub const MATERIAL_MORPH_FRAMES: f64 = 6.0;
    pub const ORGANIC_MERGE_FRAMES: f64 = 13.0;
    pub const WINTER_FREEZE_FRAMES: f64 = 20.0;
    pub const POLICE_SIREN_HALF_CYCLE_FRAMES: f64 = 10.0;
    pub const LENS_FLARE_FLASH_FRAMES: f64 = 6.0;
    pub const SCALE_COLLAPSE_EXIT_FRAMES: f64 = 5.0;
    pub const PROVINCE_CASCADE_STEP_FRAMES: f64 = 1.7;
    pub const OVAL_LASSO_FRAMES: f64 = 12.0;
    pub const BENT_LEADER_FRAMES: f64 = 5.0;
    pub const PAGE_PEEL_IN_FRAMES: f64 = 10.0;
    pub const PAGE_SWIPE_OUT_FRAMES: f64 = 6.0;
    pub const PIN_DROP_FRAMES: f64 = 5.0;

    pub const ICON_WAVE_STEP_FRAMES: f64 = 2.2;
    pub const ICON_WAVE_OVERSHOOT: f64 = 1.55;
    pub const ICON_WAVE_SETTLE_FRAMES: f64 = 18.0;

    pub const TICKER_DUR_FRAMES: f64 = 30.0;
    pub const ARROW_SHAFT_FRAMES: f64 = 13.0;
    pub const ARROW_HEAD_FRAMES: f64 = 4.0;
    pub const SLASH_NEQ_FRAMES: f64 = 7.0;

    pub const CONTINUITY_WIPE_FRAMES: f64 = 9.0;
    pub const CONTINUITY_WIPE_BAR_WIDTH_PX: f64 = 18.0;

    pub const SCHEMA_FLIP_180_FRAMES: f64 = 6.0;
    pub const MAGNIFYING_PORTAL_DIVE_FRAMES: f64 = 12.0;
    pub const INK_BLEED_WORLD_TAKEOVER_FRAMES: f64 = 13.0;
    pub const BOOK_PAGE_CURL_3D_FRAMES: f64 = 16.0;
    pub const SHADOW_CURTAIN_WIPE_FRAMES: f64 = 12.0;
    pub const FILM_STRIP_35MM_ROLL_FRAMES: f64 = 24.0;
    pub const FILM_STRIP_35MM_GATE_DIVE_FRAMES: f64 = 14.0;
    pub const DOF_PROP_RACK_FOCUS_IN_FRAMES: f64 = 12.0;
    pub const HORIZON_TO_CUTAWAY_MORPH_FRAMES: f64 = 17.0;
    pub const RUBBER_STAMP_SLAM_FRAMES: f64 = 7.0;
    pub const DOCUMENT_3D_HINGE_FLIP_FRAMES: f64 = 13.0;
    pub const LEADERBOARD_OVERTAKE_FRAMES: f64 = 18.0;
    pub const RADAR_RADIUS_360_SWEEP_FRAMES: f64 = 38.0;
    pub const CLOCK_ROLLBACK_SWEEP_FRAMES: f64 = 36.0;
    pub const INFERNO_WORLD_BURN_IN_FRAMES: f64 = 33.0;
}

/// Cross-platform 9:16 (1080x1920) social media UI safe-zone constants & asymmetric clamping
/// calibrated for `TikTok`, Instagram Reels, and `YouTube` Shorts.
pub mod safe_zone {
    use super::{HEIGHT, WIDTH};
    use fframes::{Svgr, svgr};

    /// Vertical pixel where the right-hand Like/Comment/Share/Remix button stack begins.
    pub const RIGHT_RAIL_START_Y: f64 = 840.0;

    pub const ORGANIC_TOP: f64 = 269.0;
    pub const ORGANIC_BOTTOM_MARGIN: f64 = 470.0;
    pub const ORGANIC_MAX_Y: f64 = HEIGHT as f64 - ORGANIC_BOTTOM_MARGIN; // 1450.0
    pub const ORGANIC_LEFT: f64 = 72.0;
    pub const ORGANIC_RIGHT_UPPER_MARGIN: f64 = 100.0;
    pub const ORGANIC_RIGHT_LOWER_MARGIN: f64 = 192.0;

    pub const STRICT_TOP: f64 = 288.0;
    pub const STRICT_BOTTOM_MARGIN: f64 = 672.0;
    pub const STRICT_MAX_Y: f64 = HEIGHT as f64 - STRICT_BOTTOM_MARGIN; // 1248.0
    pub const STRICT_LEFT: f64 = 72.0;
    pub const STRICT_RIGHT_MARGIN: f64 = 192.0;

    pub const IG_FEED_4X5_MIN_Y: f64 = 285.0;
    pub const IG_FEED_4X5_MAX_Y: f64 = 1635.0;
    pub const IG_GRID_3X4_MIN_Y: f64 = 240.0;
    pub const IG_GRID_3X4_MAX_Y: f64 = 1680.0;

    #[inline]
    pub fn max_right_x(y: f64, strict: bool) -> f64 {
        let margin = if strict || y >= RIGHT_RAIL_START_Y {
            ORGANIC_RIGHT_LOWER_MARGIN
        } else {
            ORGANIC_RIGHT_UPPER_MARGIN
        };
        WIDTH as f64 - margin
    }

    #[inline]
    pub fn clamp_centered_x(raw_x: f64, y: f64, half_width: f64, strict: bool) -> f64 {
        let min_x = (if strict { STRICT_LEFT } else { ORGANIC_LEFT }) + half_width;
        let max_x = (max_right_x(y, strict) - half_width).max(min_x);
        raw_x.clamp(min_x, max_x)
    }

    #[inline]
    pub fn clamp_y(raw_y: f64, strict: bool) -> f64 {
        let min_y = if strict { STRICT_TOP } else { ORGANIC_TOP };
        let max_y = if strict { STRICT_MAX_Y } else { ORGANIC_MAX_Y };
        raw_y.clamp(min_y, max_y)
    }

    /// Optional QC-only visual safe-zone guide overlay (disable before final export).
    pub fn render_qc_guide<'a>(strict: bool) -> Svgr<'a> {
        let top = if strict { STRICT_TOP } else { ORGANIC_TOP };
        let max_y = if strict { STRICT_MAX_Y } else { ORGANIC_MAX_Y };
        let left = if strict { STRICT_LEFT } else { ORGANIC_LEFT };
        let right_low = WIDTH as f64 - STRICT_RIGHT_MARGIN;
        let w_safe = right_low - left;
        let h_safe = max_y - top;
        svgr!(
            <g opacity="0.55">
                <rect x="0" y="0" width={WIDTH} height={top} fill="#ff2244" opacity="0.22" />
                <rect x="0" y={max_y} width={WIDTH} height={HEIGHT as f64 - max_y} fill="#ff2244" opacity="0.22" />
                <rect x={right_low} y={RIGHT_RAIL_START_Y} width={STRICT_RIGHT_MARGIN} height={max_y - RIGHT_RAIL_START_Y} fill="#ffaa00" opacity="0.26" />
                <rect x={left} y={top} width={w_safe} height={h_safe} fill="none" stroke="#00ff88" stroke-width="2" stroke-dasharray="10 6" />
            </g>
        )
    }
}

/// Broadcast-calibrated EBU R128 loudness targets & master limiter preset for Geoverum.
pub mod audio {
    use fframes::{AudioMixOptions, LimiterOptions};

    pub const MASTER_INTEGRATED_LUFS: f32 = -18.6;
    pub const NARRATION_LUFS: f32 = -17.0;
    pub const TRUE_PEAK_CEILING_DBFS: f32 = -1.5;

    pub fn master_mix_options() -> AudioMixOptions {
        AudioMixOptions {
            limiter: Some(LimiterOptions {
                ceiling_db: TRUE_PEAK_CEILING_DBFS,
                ..Default::default()
            }),
            ..Default::default()
        }
    }
}
