//! Typed 3-Plane Geoverum Editorial Choreography & Scene Trace Emitter for Ep002.
//!
//! Uses `fframes_geoverum_kit::craft` exclusively:
//! - Plane 1 (`MapSurface3D`): perspective-scaled, camera-roll-coupled, zero-clamp map labels
//! - Plane 2 (`AnchoredCallout`): 13f `#ebf832` Highlighter Tape & 5f Bent 45° Leader Lines
//! - Plane 3 (`ScreenHero`): Z-Slam / CharPop entrances + Reverse Z-Slam / 5f Collapse exits
//! - Editorial Story Mechanics: UAE Diagonal Split Hook, Holland Archival Page-Peel, Mechanical Clock Ticker

use crate::geo_data::{
    BALIKPAPAN_XZ, DENPASAR_XZ, JAKARTA_XZ, NGURAH_RAI_XZ, PONTIANAK_XZ, SEMARANG_XZ, SINGAPURA_XZ,
};
use fframes::three_d::{Camera, vec3};
use fframes::{Svgr, svgr};
use fframes_geoverum_kit::{
    camera::ease_out_cubic,
    craft::{
        AnchoredCalloutStyle, LabelTrace, TextEntrance, TextExit, render_anchored_callout,
        render_map_surface_label, render_mechanical_clock_ticker, render_screen_hero,
    },
    glow::GlowPreset,
    tokens::{colors, fonts, timing},
};

fn project_3d(cam: &Camera, xz: [f32; 2], y: f32) -> Option<(f64, f64, f64)> {
    let p = cam.project(vec3(xz[0], y, xz[1]), 1080.0, 1920.0)?;
    if p.z > 0.1 {
        Some((f64::from(p.x), f64::from(p.y), f64::from(p.z)))
    } else {
        None
    }
}

/// Render all choreographed editorial overlays AND collect exact per-frame telemetry traces
/// (`labels`, `mechanics`) for MoVer / Reels-RSI spatio-temporal verification (`verify_craft.py`).
pub fn render_diegetic_overlays_with_trace<'a>(
    f: f64,
    cam: &Camera,
    camera_roll_deg: f64,
) -> (Svgr<'a>, Vec<LabelTrace>, Vec<String>) {
    let mut nodes: Vec<Svgr<'a>> = Vec::new();
    let mut traces: Vec<LabelTrace> = Vec::new();
    let mut mechanics: Vec<String> = Vec::new();

    // -------------------------------------------------------------------------
    // Beat 1A (f1..=150): 3-Stage Cinematic 3D Zoom-Out Hook (Bali Close-Up -> Mid Zoom-Out -> Full Java-Jakarta Reveal)
    // -------------------------------------------------------------------------
    if (6.0..=150.0).contains(&f) {
        mechanics.push("zoom_out_3d_hook".to_string());
        let (hero, tr) = render_screen_hero(
            f,
            "sebelum_1988",
            "SEBELUM 1988",
            488.0,
            360.0,
            fonts::HISTORICAL_SERIF,
            64,
            colors::SERIF_CREAM_INK,
            None,
            TextEntrance::CharPop { start_f: 6.0, stagger_f: 1.4 },
            TextExit::ScaleCollapse5f { start_f: 140.0 },
        );
        nodes.push(hero);
        if let Some(t) = tr {
            traces.push(t);
        }
    }

    // Stage 2 (f46..=148): BALI 08:00 WIB anchored cleanly below Bali in open dark ocean as camera zooms out!
    if (46.0..=148.0).contains(&f) {
        mechanics.push("highlighter_tape_wipe".to_string());
        if let Some((ax, ay, _)) = project_3d(cam, DENPASAR_XZ, 0.35) {
            let (svg, tr) = render_anchored_callout(
                f,
                "bali_wib_hook",
                ax,
                ay,
                "BALI",
                Some(("08:00 WIB", colors::CYAN_NEON)),
                38,
                AnchoredCalloutStyle::HighlighterTape {
                    ribbon_fill: colors::HIGHLIGHTER_YELLOW,
                    ink_fill: colors::HIGHLIGHTER_INK,
                    leader_dx: -72.0,
                    leader_dy: 122.0,
                },
                46.0,
                TextExit::ScaleCollapse5f { start_f: 140.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }
    }

    // Stage 3 (f124..=148): JAKARTA 08:00 WIB + "08:00 = 08:00" sync reveal as smooth zoom-out uncovers Jakarta!
    if (124.0..=148.0).contains(&f) {
        mechanics.push("bent_leader_callout".to_string());
        if let Some((ax, ay, _)) = project_3d(cam, JAKARTA_XZ, 0.35) {
            let (svg, tr) = render_anchored_callout(
                f,
                "jkt_wib_hook",
                ax,
                ay,
                "JAKARTA",
                Some(("08:00 WIB", colors::CYAN_NEON)),
                36,
                AnchoredCalloutStyle::BentLeader45 {
                    line_color: colors::CYAN_NEON,
                    dx: 88.0,
                    dy: -115.0,
                },
                124.0,
                TextExit::ScaleCollapse5f { start_f: 140.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }
    }

    if (110.0..=148.0).contains(&f) {
        let (sync_hero, tr) = render_screen_hero(
            f,
            "sync_0800",
            "08:00 = 08:00",
            488.0,
            462.0,
            fonts::STAT_IMPACT,
            62,
            "#ffffff",
            Some(GlowPreset::Cyan),
            TextEntrance::ZSlam {
                start_f: 110.0,
                dur_f: 10.0,
            },
            TextExit::ScaleCollapse5f { start_f: 140.0 },
        );
        nodes.push(sync_hero);
        if let Some(t) = tr {
            traces.push(t);
        }
    }

    // -------------------------------------------------------------------------
    // Beat 1B (f168..=344): Pontianak vs Jawa Tengah on ~110°E — Highlighter Tape + Z-Slam "+1 JAM"
    // -------------------------------------------------------------------------
    if (172.0..=344.0).contains(&f) {
        mechanics.push("highlighter_tape_wipe".to_string());
        if let Some((ax, ay, _)) = project_3d(cam, PONTIANAK_XZ, 0.40) {
            let (svg, tr) = render_anchored_callout(
                f,
                "pontianak_hl",
                ax,
                ay,
                "PONTIANAK",
                Some(("09:00 WITA", colors::EMPHASIS_YELLOW)),
                38,
                AnchoredCalloutStyle::HighlighterTape {
                    ribbon_fill: colors::HIGHLIGHTER_YELLOW,
                    ink_fill: colors::HIGHLIGHTER_INK,
                    leader_dx: -95.0,
                    leader_dy: -55.0,
                },
                174.0,
                TextExit::ScaleCollapse5f { start_f: 336.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }
        if let Some((ax, ay, _)) = project_3d(cam, SEMARANG_XZ, 0.35) {
            let (svg, tr) = render_anchored_callout(
                f,
                "jateng_hl",
                ax,
                ay,
                "JAWA TENGAH",
                Some(("08:00 WIB", colors::CYAN_NEON)),
                36,
                AnchoredCalloutStyle::HighlighterTape {
                    ribbon_fill: "#baebfd",
                    ink_fill: "#122434",
                    leader_dx: 105.0,
                    leader_dy: -165.0,
                },
                182.0,
                TextExit::ScaleCollapse5f { start_f: 336.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }

        // Fast 12f Hook Z-Slam "+1 JAM" + 8f Reverse Z-Slam Exit!
        if (238.0..=342.0).contains(&f) {
            mechanics.push("z_slam_and_reverse_exit".to_string());
            let (hero, tr) = render_screen_hero(
                f,
                "plus_1_jam",
                "+1 JAM",
                490.0,
                390.0,
                fonts::STAT_IMPACT,
                122,
                "#ffffff",
                Some(GlowPreset::Crimson),
                TextEntrance::ZSlam {
                    start_f: 238.0,
                    dur_f: timing::Z_SLAM_HOOK_DUR_FRAMES,
                },
                TextExit::ReverseZSlam8f { start_f: 334.0 },
            );
            nodes.push(hero);
            if let Some(t) = tr {
                traces.push(t);
            }

            let (sub_hero, _tr2) = render_screen_hero(
                f,
                "meridian_110_sub",
                "GARIS BUJUR ~110° BT",
                490.0,
                448.0,
                fonts::DISPLAY_NEOGROTESK,
                34,
                "#e8f9ff",
                None,
                TextEntrance::CharPop { start_f: 248.0, stagger_f: 1.0 },
                TextExit::ScaleCollapse5f { start_f: 334.0 },
            );
            nodes.push(sub_hero);
        }
    }

    // -------------------------------------------------------------------------
    // Beat 2A (f356..=484): Naked PT Serif Era Stamp directly over Full-Bleed 1963 Parchment Atlas
    // -------------------------------------------------------------------------
    if (356.0..=484.0).contains(&f) {
        let (h1, tr1) = render_screen_hero(
            f,
            "keppres_1963_title",
            "KEPUTUSAN PRESIDEN",
            490.0,
            395.0,
            fonts::HISTORICAL_SERIF,
            46,
            colors::SERIF_CREAM_INK,
            None,
            TextEntrance::CharPop { start_f: 356.0, stagger_f: 1.0 },
            TextExit::ScaleCollapse5f { start_f: 474.0 },
        );
        nodes.push(h1);
        if let Some(t) = tr1 {
            traces.push(t);
        }
        let (h2, tr2) = render_screen_hero(
            f,
            "keppres_1963_year",
            "1963",
            490.0,
            515.0,
            fonts::HISTORICAL_SERIF,
            136,
            colors::SERIF_CREAM_INK,
            None,
            TextEntrance::ZSlam {
                start_f: 364.0,
                dur_f: timing::Z_SLAM_HOOK_DUR_FRAMES,
            },
            TextExit::ScaleCollapse5f { start_f: 474.0 },
        );
        nodes.push(h2);
        if let Some(t) = tr2 {
            traces.push(t);
        }
    }

    // -------------------------------------------------------------------------
    // Beat 2B (f505..=760): Transit Jakarta -> Bali 3D Airliner Corridor
    // -------------------------------------------------------------------------
    if (505.0..=760.0).contains(&f) {
        mechanics.push("airliner_3d_flight".to_string());
        if let Some((ax, ay, _)) = project_3d(cam, JAKARTA_XZ, 0.35) {
            let (svg, tr) = render_anchored_callout(
                f,
                "transit_jakarta",
                ax,
                ay,
                "TRANSIT JAKARTA",
                Some(("WIB", colors::CYAN_NEON)),
                34,
                AnchoredCalloutStyle::HighlighterTape {
                    ribbon_fill: colors::HIGHLIGHTER_YELLOW,
                    ink_fill: colors::HIGHLIGHTER_INK,
                    leader_dx: 165.0,
                    leader_dy: 125.0,
                },
                508.0,
                TextExit::ScaleCollapse5f { start_f: 748.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }
        if (608.0..=760.0).contains(&f) {
            if let Some((ax, ay, _)) = project_3d(cam, DENPASAR_XZ, 0.35) {
                let (svg, tr) = render_anchored_callout(
                    f,
                    "bali_1963",
                    ax,
                    ay,
                    "BALI",
                    Some(("WIB (1963)", colors::CYAN_NEON)),
                    38,
                    AnchoredCalloutStyle::BentLeader45 {
                        line_color: colors::CYAN_NEON,
                        dx: -54.0,
                        dy: 112.0,
                    },
                    608.0,
                    TextExit::ScaleCollapse5f { start_f: 748.0 },
                );
                nodes.push(svg);
                if let Some(t) = tr {
                    traces.push(t);
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Beat 2C (f776..=872): Unified Kalimantan 100% WITA (MapSurface3D Perspective Label!)
    // -------------------------------------------------------------------------
    if (776.0..=872.0).contains(&f) {
        mechanics.push("map_surface_3d".to_string());
        if let Some((sx, sy, depth)) = project_3d(cam, [PONTIANAK_XZ[0] + 3.0, PONTIANAK_XZ[1] - 0.5], 0.95) {
            let (svg, tr) = render_map_surface_label(
                f,
                "kalimantan_wita",
                sx,
                sy - 20.0,
                depth,
                21.0,
                camera_roll_deg,
                0.0,
                "KALIMANTAN",
                Some(("100% WITA", colors::EMPHASIS_YELLOW)),
                50.0,
                "#ffffff",
                Some(GlowPreset::Orange),
                TextEntrance::CharPop { start_f: 778.0, stagger_f: 1.2 },
                TextExit::ScaleCollapse5f { start_f: 864.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Beat 3A (f892..=1064): Bandara Ngurah Rai Direct Flights (Bent 45° Leader + 3D Jets!)
    // -------------------------------------------------------------------------
    if (892.0..=1064.0).contains(&f) {
        mechanics.push("airliner_3d_flight".to_string());
        mechanics.push("bent_leader_callout".to_string());
        if let Some((ax, ay, _)) = project_3d(cam, NGURAH_RAI_XZ, 0.35) {
            let (svg, tr) = render_anchored_callout(
                f,
                "ngurah_rai",
                ax,
                ay,
                "BANDARA NGURAH RAI",
                Some(("PENERBANGAN LANGSUNG", colors::CYAN_NEON)),
                34,
                AnchoredCalloutStyle::HighlighterTape {
                    ribbon_fill: colors::HIGHLIGHTER_YELLOW,
                    ink_fill: colors::HIGHLIGHTER_INK,
                    leader_dx: -20.0,
                    leader_dy: 140.0,
                },
                894.0,
                TextExit::ScaleCollapse5f { start_f: 1054.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Beat 3B (f1104..=1404): Naked PT Serif Keppres No. 41 / 1987 -> 1988 Hero Z-Slam!
    // -------------------------------------------------------------------------
    if (1104.0..=1238.0).contains(&f) {
        let (h1, tr1) = render_screen_hero(
            f,
            "keppres_1987_title",
            "KEPPRES NO. 41",
            490.0,
            405.0,
            fonts::HISTORICAL_SERIF,
            54,
            colors::SERIF_CREAM_INK,
            None,
            TextEntrance::CharPop { start_f: 1104.0, stagger_f: 1.1 },
            TextExit::ScaleCollapse5f { start_f: 1228.0 },
        );
        nodes.push(h1);
        if let Some(t) = tr1 {
            traces.push(t);
        }
        let (h2, tr2) = render_screen_hero(
            f,
            "keppres_1987_year",
            "1987",
            490.0,
            520.0,
            fonts::HISTORICAL_SERIF,
            128,
            colors::SERIF_CREAM_INK,
            None,
            TextEntrance::ZSlam {
                start_f: 1114.0,
                dur_f: timing::Z_SLAM_HOOK_DUR_FRAMES,
            },
            TextExit::ScaleCollapse5f { start_f: 1228.0 },
        );
        nodes.push(h2);
        if let Some(t) = tr2 {
            traces.push(t);
        }
    }

    if (1244.0..=1404.0).contains(&f) {
        mechanics.push("z_slam_and_reverse_exit".to_string());
        let (hero, tr) = render_screen_hero(
            f,
            "hero_1988",
            "1988",
            490.0,
            490.0,
            fonts::STAT_IMPACT,
            172,
            "#ffffff",
            Some(GlowPreset::Orange),
            TextEntrance::ZSlam {
                start_f: 1244.0,
                dur_f: timing::Z_SLAM_HOOK_DUR_FRAMES,
            },
            TextExit::ReverseZSlam8f { start_f: 1396.0 },
        );
        nodes.push(hero);
        if let Some(t) = tr {
            traces.push(t);
        }

        let (sub_hero, _tr2) = render_screen_hero(
            f,
            "sub_1988",
            "1 JANUARI · STANDAR BMKG",
            490.0,
            558.0,
            fonts::DISPLAY_NEOGROTESK,
            36,
            "#ffffff",
            None,
            TextEntrance::CharPop { start_f: 1254.0, stagger_f: 1.0 },
            TextExit::ScaleCollapse5f { start_f: 1394.0 },
        );
        nodes.push(sub_hero);
    }

    // -------------------------------------------------------------------------
    // Beat 4A (f1420..=1536): Bali NYE Shift +1 JAM (MapSurface3D + Mechanical Clock Ticker!)
    // -------------------------------------------------------------------------
    if (1420.0..=1536.0).contains(&f) {
        mechanics.push("mechanical_clock_ticker".to_string());
        if let Some((sx, sy, depth)) = project_3d(cam, DENPASAR_XZ, 1.35) {
            let (svg, tr) = render_map_surface_label(
                f,
                "bali_nye_title",
                sx,
                sy - 84.0,
                depth,
                11.8,
                camera_roll_deg,
                0.0,
                "BALI",
                None,
                56.0,
                "#ffffff",
                Some(if f >= 1478.0 { GlowPreset::Orange } else { GlowPreset::Cyan }),
                TextEntrance::CharPop { start_f: 1420.0, stagger_f: 2.0 },
                TextExit::ScaleCollapse5f { start_f: 1528.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
            let tick_op = ease_out_cubic((f - 1426.0) / 8.0) * fframes_geoverum_kit::typography::eval_scale_collapse_exit(f, 1528.0);
            nodes.push(render_mechanical_clock_ticker(
                f,
                "bali_nye_clock",
                sx,
                sy - 26.0,
                "23:00 WIB",
                "00:00 WITA (+1 JAM)",
                colors::CYAN_NEON,
                colors::EMPHASIS_YELLOW,
                38,
                1462.0,
                22.0,
                true,
                tick_op,
            ));
        }
    }

    // -------------------------------------------------------------------------
    // Beat 4B (f1558..=1712): Kalbar & Kalteng Shift -1 JAM (Highlighter + Mechanical Clock Ticker!)
    // -------------------------------------------------------------------------
    if (1558.0..=1712.0).contains(&f) {
        mechanics.push("mechanical_clock_ticker".to_string());
        mechanics.push("highlighter_tape_wipe".to_string());
        if let Some((ax, ay, _)) = project_3d(cam, [PONTIANAK_XZ[0] + 2.1, PONTIANAK_XZ[1] + 0.25], 0.45) {
            let (svg, tr) = render_anchored_callout(
                f,
                "kalbar_kalteng",
                ax,
                ay,
                "KALBAR & KALTENG",
                None,
                34,
                AnchoredCalloutStyle::HighlighterTape {
                    ribbon_fill: if f >= 1618.0 { "#baebfd" } else { colors::HIGHLIGHTER_YELLOW },
                    ink_fill: "#122434",
                    leader_dx: 85.0,
                    leader_dy: -165.0,
                },
                1560.0,
                TextExit::ScaleCollapse5f { start_f: 1702.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
            let tick_op = ease_out_cubic((f - 1568.0) / 8.0) * fframes_geoverum_kit::typography::eval_scale_collapse_exit(f, 1702.0);
            nodes.push(render_mechanical_clock_ticker(
                f,
                "kalbar_clock",
                ax + 85.0,
                ay - 116.0,
                "00:00 WITA",
                "23:00 WIB (-1 JAM)",
                colors::EMPHASIS_YELLOW,
                colors::CYAN_NEON,
                32,
                1602.0,
                24.0,
                false,
                tick_op,
            ));
        }
        if let Some((ax, ay, _)) = project_3d(cam, BALIKPAPAN_XZ, 0.45) {
            let (svg, tr) = render_anchored_callout(
                f,
                "kaltim_kalsel",
                ax,
                ay,
                "KALTIM & KALSEL",
                Some(("TETAP WITA", colors::EMPHASIS_YELLOW)),
                32,
                AnchoredCalloutStyle::HighlighterTape {
                    ribbon_fill: colors::ARCHIVAL_PAPER_BG,
                    ink_fill: colors::HIGHLIGHTER_INK,
                    leader_dx: -95.0,
                    leader_dy: 178.0,
                },
                1570.0,
                TextExit::ScaleCollapse5f { start_f: 1702.0 },
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Beat 4C Climax (f1734..=1905): Split Borneo Map-Surface Labels + Singapura <-> Bali UTC+8!
    // -------------------------------------------------------------------------
    if f >= 1734.0 {
        mechanics.push("map_surface_3d".to_string());
        mechanics.push("airliner_3d_flight".to_string());
        if let Some((sx, sy, depth)) = project_3d(cam, [PONTIANAK_XZ[0] + 2.2, PONTIANAK_XZ[1] + 0.6], 0.90) {
            let (svg, tr) = render_map_surface_label(
                f,
                "borneo_wib",
                sx,
                sy,
                depth,
                41.0,
                camera_roll_deg,
                0.0,
                "WIB",
                None,
                46.0,
                "#ffffff",
                Some(GlowPreset::RoyalBlue),
                TextEntrance::CharPop { start_f: 1736.0, stagger_f: 3.0 },
                TextExit::PanOff,
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }
        if let Some((sx, sy, depth)) = project_3d(cam, [BALIKPAPAN_XZ[0] - 0.5, BALIKPAPAN_XZ[1] - 0.8], 0.90) {
            let (svg, tr) = render_map_surface_label(
                f,
                "borneo_wita",
                sx,
                sy,
                depth,
                41.0,
                camera_roll_deg,
                0.0,
                "WITA",
                None,
                46.0,
                "#ffffff",
                Some(GlowPreset::Orange),
                TextEntrance::CharPop { start_f: 1744.0, stagger_f: 3.0 },
                TextExit::PanOff,
            );
            nodes.push(svg);
            if let Some(t) = tr {
                traces.push(t);
            }
        }
        if f >= 1796.0 {
            if let Some((ax, ay, _)) = project_3d(cam, SINGAPURA_XZ, 0.45) {
                let (svg, tr) = render_anchored_callout(
                    f,
                    "singapura_climax",
                    ax,
                    ay,
                    "SINGAPURA",
                    Some(("UTC+8", colors::EMPHASIS_YELLOW)),
                    36,
                    AnchoredCalloutStyle::BentLeader45 {
                        line_color: colors::EMPHASIS_YELLOW,
                        dx: 28.0,
                        dy: -102.0,
                    },
                    1796.0,
                    TextExit::PanOff,
                );
                nodes.push(svg);
                if let Some(t) = tr {
                    traces.push(t);
                }
            }
            if let Some((ax, ay, _)) = project_3d(cam, DENPASAR_XZ, 0.45) {
                let (svg, tr) = render_anchored_callout(
                    f,
                    "bali_climax",
                    ax,
                    ay,
                    "BALI",
                    Some(("UTC+8", colors::EMPHASIS_YELLOW)),
                    38,
                    AnchoredCalloutStyle::BentLeader45 {
                        line_color: colors::EMPHASIS_YELLOW,
                        dx: -85.0,
                        dy: 88.0,
                    },
                    1802.0,
                    TextExit::PanOff,
                );
                nodes.push(svg);
                if let Some(t) = tr {
                    traces.push(t);
                }
            }
        }
    }

    (svgr!(<g>{nodes}</g>), traces, mechanics)
}
