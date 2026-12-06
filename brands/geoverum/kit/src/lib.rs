//! `fframes-geoverum-kit` — Calibrated Rust brand kit for Geoverum programmatic videos.
//!
//! Strictly isolated under `brands/geoverum/` and dependent only on the brand-neutral `fframes` engine.

pub mod airliner3d;
pub mod biome3d;
pub mod camera;
pub mod craft;
pub mod drone3d;
pub mod globe3d;
pub mod glow;
pub mod hd_terrain;
pub mod map_grade;
pub mod map_layers;
pub mod mechanics;
pub mod resolve;
pub mod tokens;
pub mod typography;

#[cfg(test)]
mod tests {
    use super::camera::{
        CameraState, ease_continuity_wipe, ease_in_expo, ease_in_out_cubic, ease_out_cubic,
        eval_keyframes, eval_log_zoom_spline, eval_spline,
    };
    use super::drone3d::{Drone3dRig, Drone3dWaypoint, PacingUrgency};
    use super::map_layers::{
        MercatorBounds, WipeDirection, continuity_wipe_x, continuity_wipe_x_dir,
        eval_lens_flare_alpha, eval_organic_spread_radius, eval_police_siren_phase,
        eval_province_cascade_progress, eval_winter_freeze_progress,
    };
    use super::typography::{
        eval_acronym_expansion, eval_icon_wave_scale, eval_number_ticker, eval_scale_collapse_exit,
        eval_word_morph_collapse, reveal_prefix,
    };

    #[test]
    fn camera_splines_log_zoom_and_projection_are_deterministic() {
        let keys = [(0.0, 0.44), (80.0, 1.49), (125.0, 1.76)];
        assert!((eval_keyframes(0.0, &keys) - 0.44).abs() < 1e-6);
        assert!((eval_spline(0.0, &keys) - 0.44).abs() < 1e-6);
        assert!((eval_spline(125.0, &keys) - 1.76).abs() < 1e-6);
        let mid_log = eval_log_zoom_spline(40.0, &keys);
        assert!(mid_log > 0.44 && mid_log < 1.49);

        let cam = CameraState {
            scale: 1.5,
            rot_deg: -24.0,
            pitch_deg: 22.0,
            screen_cx: 540.0,
            screen_cy: 960.0,
        };
        let tf = cam.svg_transform(1083.2, 2406.3);
        assert!(tf.contains("rotate(-24.000)"));
        assert!(tf.contains("scale(1.50000)"));
        let (sx, sy) = cam.project_to_screen(1083.2, 2406.3, 1083.2, 2406.3);
        assert!((sx - 540.0).abs() < 1e-6 && (sy - 960.0).abs() < 1e-6);
        assert_eq!(reveal_prefix("Rocky Mountains", 0.34), "Rocky ");
    }

    #[test]
    fn easings_and_wipe_respect_bounds() {
        assert!((ease_out_cubic(0.0)).abs() < 1e-6);
        assert!((ease_out_cubic(1.0) - 1.0).abs() < 1e-6);
        assert!((ease_in_out_cubic(0.5) - 0.5).abs() < 1e-6);

        assert!((continuity_wipe_x(110.0, 110.0) - 1080.0).abs() < 1e-3);
        assert!((continuity_wipe_x(119.0, 110.0)).abs() < 1e-3);
    }

    #[test]
    fn ticker_and_icon_wave_hit_calibrated_peaks() {
        assert!((eval_number_ticker(11.0, 11.0, 30.0, 0.0, 80.0)).abs() < 1e-3);
        assert!((eval_number_ticker(41.0, 11.0, 30.0, 0.0, 80.0) - 80.0).abs() < 1e-3);

        // Before start -> 0; around peak -> ~1.55x; after settle -> 1.0x
        assert!((eval_icon_wave_scale(1.0, 2.0, 0)).abs() < 1e-6);
        let peak = eval_icon_wave_scale(8.3, 2.0, 0);
        assert!(peak > 1.4 && peak <= 1.56);
        assert!((eval_icon_wave_scale(25.0, 2.0, 0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn mercator_projection_maps_spain_inside_europe_bounds() {
        let bounds = MercatorBounds {
            lon_min: -38.0,
            lon_max: 38.0,
            lat_min: -18.0,
            lat_max: 76.0,
            map_width: 2400.0,
        };
        let (x, y) = bounds.lonlat_to_px(-3.7, 40.2);
        assert!(x > 1000.0 && x < 1200.0);
        assert!(y > 2200.0 && y < 2600.0);
    }

    #[test]
    fn drone3d_rig_inertia_dynamic_fov_and_urgency_behave_physically() {
        let rig = Drone3dRig::new(
            vec![
                Drone3dWaypoint {
                    frame: 1.0,
                    target: [13.5, 0.2, 4.7],
                    distance: 6.0,
                    azimuth_deg: 18.0,
                    elevation_deg: 24.0,
                    fov_deg: 36.0,
                    roll_deg: 0.0,
                    focus_blur: 4.5,
                    urgency: PacingUrgency::Narrative,
                },
                Drone3dWaypoint {
                    frame: 45.0,
                    target: [-3.3, 0.3, 5.1],
                    distance: 6.5,
                    azimuth_deg: -16.0,
                    elevation_deg: 28.0,
                    fov_deg: 34.0,
                    roll_deg: 0.0,
                    focus_blur: 6.0,
                    urgency: PacingUrgency::WhipCut,
                },
                Drone3dWaypoint {
                    frame: 120.0,
                    target: [-5.0, 0.4, 1.5],
                    distance: 9.0,
                    azimuth_deg: 10.0,
                    elevation_deg: 42.0,
                    fov_deg: 28.0,
                    roll_deg: 0.0,
                    focus_blur: 5.0,
                    urgency: PacingUrgency::Contemplative,
                },
            ],
            30.0,
        );

        let start = rig.evaluate(1);
        let mid_whip = rig.evaluate(28);
        let settled = rig.evaluate(180);

        // 1. Mid-whip flight exhibits high speed, dynamic FOV widening (> base 36°), and automatic banking roll
        assert!(mid_whip.speed_mps > 4.0);
        assert!(mid_whip.fov_deg > start.fov_deg + 1.5);
        assert!(mid_whip.roll_rad.abs() > 0.01);

        // 2. Inertial dampening settles smoothly on final target with telephoto FOV (~28°) and zero residual velocity
        assert!((settled.target[0] - (-5.0)).abs() < 0.08);
        assert!((settled.fov_deg - 28.0).abs() < 0.4);
        assert!(settled.speed_mps < 0.15);
    }

    #[test]
    fn calibrated_wipe_lut_cascade_organic_spread_and_word_morph_match_telemetry() {
        // Late-peaking continuity wipe curve matches 30 FPS measured divider profile
        assert!((ease_continuity_wipe(0.0)).abs() < 1e-6);
        assert!((ease_continuity_wipe(0.5) - 0.2727).abs() < 1e-4);
        assert!((ease_continuity_wipe(0.7) - 0.6116).abs() < 1e-4);
        assert!((ease_continuity_wipe(1.0) - 1.0).abs() < 1e-6);
        assert!((ease_in_expo(0.0)).abs() < 1e-6);
        assert!((ease_in_expo(1.0) - 1.0).abs() < 1e-6);

        // Province cascade staggers at 1.7 frames per province
        assert!((eval_province_cascade_progress(10.0, 10.0, 0)).abs() < 1e-6);
        assert!(eval_province_cascade_progress(14.0, 10.0, 0) >= 0.99);
        assert!(eval_province_cascade_progress(14.0, 10.0, 4) < 0.01);

        // Organic radial spread grows smoothly to max radius
        assert!((eval_organic_spread_radius(16.0, 16.0, 20.0, 240.0)).abs() < 1e-6);
        assert!((eval_organic_spread_radius(36.0, 16.0, 20.0, 240.0) - 240.0).abs() < 1e-6);

        // Word morph: phase 1 shrinks dropped chars with red slash; phase 2 closes kerning gap
        let (sc0, sl0, cl0) = eval_word_morph_collapse(100.0, 100.0);
        assert!((sc0 - 1.0).abs() < 1e-6 && sl0 == 0.0 && cl0 == 0.0);
        let (sc_mid, sl_mid, cl_mid) = eval_word_morph_collapse(104.0, 100.0);
        assert!(sc_mid < 0.2 && sl_mid > 0.9 && cl_mid == 0.0);
        let (sc_end, sl_end, cl_end) = eval_word_morph_collapse(116.0, 100.0);
        assert!(sc_end == 0.0 && sl_end == 0.0 && (cl_end - 1.0).abs() < 1e-6);

        // Bi-directional continuity wipe (L->R for UAE scale grid exit)
        assert!((continuity_wipe_x_dir(580.0, 580.0, WipeDirection::LeftToRight)).abs() < 1e-3);
        assert!((continuity_wipe_x_dir(589.0, 580.0, WipeDirection::LeftToRight) - 1080.0).abs() < 1e-3);

        // Acronym expansion (28f), scale-collapse exit (5f), winter freeze (20f), police siren (10f), lens flare (6f)
        let (l0, r0, a0) = eval_acronym_expansion(252.0, 252.0);
        assert!(l0 == 0.0 && r0 == 0.0 && a0 == 0.0);
        let (l1, r1, a1) = eval_acronym_expansion(280.0, 252.0);
        assert!((l1 - 1.0).abs() < 1e-6 && (r1 - 1.0).abs() < 1e-6 && (a1 - 1.0).abs() < 1e-6);
        assert!((eval_scale_collapse_exit(99.0, 100.0) - 1.0).abs() < 1e-6);
        assert!((eval_scale_collapse_exit(105.0, 100.0)).abs() < 1e-6);
        assert!((eval_winter_freeze_progress(1300.0, 1280.0) - 1.0).abs() < 1e-6);
        let (is_red, alpha_r) = eval_police_siren_phase(1705.0, 1700.0);
        let (is_red2, alpha_b) = eval_police_siren_phase(1715.0, 1700.0);
        assert!(is_red && !is_red2 && alpha_r > 0.35 && alpha_b > 0.35);
        assert!(eval_lens_flare_alpha(2853.0, 2850.0) > 0.95);
        assert!((eval_lens_flare_alpha(2856.0, 2850.0)).abs() < 1e-6);
    }

    #[test]
    fn safe_zone_respects_asymmetric_right_rail_and_bands() {
        use super::tokens::safe_zone;

        // Upper half (y < 840) has wider right clearance (x <= 980)
        assert!((safe_zone::max_right_x(500.0, false) - 980.0).abs() < 1e-6);
        // Lower half (y >= 840) respects TikTok/Reels/Shorts right action rail (x <= 888)
        assert!((safe_zone::max_right_x(1100.0, false) - 888.0).abs() < 1e-6);
        // Centered label with half_w=100 at y=1100 clamps cleanly inside [172, 788]
        assert!((safe_zone::clamp_centered_x(950.0, 1100.0, 100.0, false) - 788.0).abs() < 1e-6);
        assert!((safe_zone::clamp_centered_x(20.0, 1100.0, 100.0, false) - 172.0).abs() < 1e-6);
        // Organic vs Strict bottom cap
        assert!((safe_zone::clamp_y(1600.0, false) - 1450.0).abs() < 1e-6);
        assert!((safe_zone::clamp_y(1600.0, true) - 1248.0).abs() < 1e-6);
    }

    #[test]
    fn craft_dsl_enforces_calm_whip_beats_auto_framing_and_traces() {
        use super::craft::{
            CameraBeat, FrameTrace, TextEntrance, TextExit, auto_frame_xz_for_9x16,
            compile_camera_beats, render_map_surface_label,
        };

        let beats = [
            CameraBeat {
                arrive_frame: 1.0,
                hold_end_frame: 90.0,
                target: [0.0, 0.3, 0.0],
                distance: 22.0,
                azimuth_deg: 0.0,
                elevation_deg: 38.0,
                fov_deg: 40.0,
                roll_deg: -1.5,
                creep_zoom_delta: -0.6,
                creep_az_delta_deg: 3.0,
                creep_roll_delta_deg: 2.0,
            },
            CameraBeat {
                arrive_frame: 112.0,
                hold_end_frame: 210.0,
                target: [5.0, 0.3, 4.0],
                distance: 14.0,
                azimuth_deg: -14.0,
                elevation_deg: 36.0,
                fov_deg: 36.0,
                roll_deg: 2.0,
                creep_zoom_delta: -0.4,
                creep_az_delta_deg: 2.0,
                creep_roll_delta_deg: -1.5,
            },
        ];
        let rig = compile_camera_beats(&beats, 30.0);
        let p_hold_a = rig.evaluate(45);
        let p_hold_b = rig.evaluate(46);
        // Hold frames are ultra-calm micro-creep
        assert!((p_hold_b.focus_distance - p_hold_a.focus_distance).abs() < 0.15);

        // Auto-framing expands distance to fit wide east-west corridors inside 9:16
        let (tgt, dist) = auto_frame_xz_for_9x16(&[[-6.0, -3.0], [5.2, 6.7]], 42.0, 48.0, 1.35);
        assert!(dist > 25.0 && tgt[0] > -0.5);

        // Map surface label emits zero-skating trace with valid JSONL serialization
        let (_svg, trace) = render_map_surface_label(
            50.0,
            "wib_zone",
            420.0,
            780.0,
            24.0,
            24.0,
            2.5,
            0.0,
            "WIB",
            None,
            48.0,
            "#ffffff",
            None,
            TextEntrance::CharPop { start_f: 30.0, stagger_f: 2.0 },
            TextExit::PanOff,
        );
        let tr = trace.expect("active map label should emit trace");
        assert_eq!(tr.plane, "map_surface_3d");
        assert!((tr.skating_px).abs() < 1e-6);
        let ft = FrameTrace {
            frame: 50,
            beat_id: "beat_1".to_string(),
            camera_regime: "hold_micro_creep",
            camera_vel_px: 0.42,
            mechanics: vec!["map_surface_3d".to_string()],
            labels: vec![tr],
        };
        assert!(ft.to_json_line().contains("\"skating_px\":0.00"));
    }

    #[test]
    fn baked_camera_path_matches_evaluate_and_keeps_hold_jerk_ultra_low() {
        let rig = Drone3dRig::new(
            vec![
                Drone3dWaypoint {
                    frame: 1.0,
                    target: [0.0, 0.3, 0.0],
                    distance: 20.0,
                    azimuth_deg: 0.0,
                    elevation_deg: 36.0,
                    fov_deg: 40.0,
                    roll_deg: -1.5,
                    focus_blur: 0.0,
                    urgency: PacingUrgency::Gliding,
                },
                Drone3dWaypoint {
                    frame: 45.0,
                    target: [4.0, 0.3, 2.5],
                    distance: 14.0,
                    azimuth_deg: 12.0,
                    elevation_deg: 34.0,
                    fov_deg: 36.0,
                    roll_deg: 2.0,
                    focus_blur: 0.0,
                    urgency: PacingUrgency::Narrative,
                },
                Drone3dWaypoint {
                    frame: 140.0,
                    target: [4.1, 0.3, 2.6],
                    distance: 13.6,
                    azimuth_deg: 14.0,
                    elevation_deg: 34.0,
                    fov_deg: 36.0,
                    roll_deg: 3.0,
                    focus_blur: 0.0,
                    urgency: PacingUrgency::Contemplative,
                },
            ],
            30.0,
        );
        let baked = rig.precompute(160);
        assert_eq!(baked.len(), 160);
        assert_eq!(baked.pose(45), rig.evaluate(45));
        assert_eq!(baked.pose(120), rig.evaluate(120));
        assert!(baked.max_hold_jerk() <= 0.05, "hold jerk too high: {}", baked.max_hold_jerk());
    }

    #[test]
    fn map_grade_and_globe_coords_are_physically_consistent() {
        // Water pixel (pastel Natural Earth ocean ~ 112, 165, 200) must deepen into teal-navy
        let mut rgba = [112u8, 165, 200, 255, 235, 238, 240, 255, 215, 195, 160, 255];
        super::map_grade::grade_natural_earth_satellite(&mut rgba);
        assert!(rgba[0] < 45 && rgba[2] > rgba[0]); // Deep bathymetric ocean
        assert!(rgba[4] > 170 && rgba[6] > 180); // Crisp ice/snow preserved
        assert!(rgba[8] > rgba[10]); // Warm desert land stays warm

        let normals = super::map_grade::generate_relief_normal_map(&rgba, 3, 1, 2.5);
        assert_eq!(normals.len(), 12);
        assert_eq!(normals[3], 255);

        #[cfg(feature = "three_d")]
        {
            let p0 = super::globe3d::lonlat_to_sphere_xyz(0.0, 0.0, 4.0);
            assert!((p0.x - 4.0).abs() < 1e-4 && p0.y.abs() < 1e-4 && p0.z.abs() < 1e-4);
            let arc = super::globe3d::build_geodesic_arc_on_sphere(67.0, 25.0, 160.0, 56.0, 4.0, 0.08, 32, 1.0);
            assert_eq!(arc.len(), 33);
            assert!((arc[0].length() - 4.08).abs() < 0.02);
        }
    }

    #[test]
    fn upgraded_craft_and_glow_primitives_eliminate_cartoon_outlines_and_jitter() {
        use super::craft::{
            render_camera_flythrough_exit, render_cross_section_frame, render_depth_dimension_ruler,
            render_diagonal_split_comparison, render_state_color_morph_title,
            render_tonal_infill_label, render_tonal_infill_territory,
        };
        use super::glow::{GlowPreset, render_ambient_halo_ellipse};
        use super::typography::render_map_integrated_label;
        use fframes::{Svgr, svgr};

        // 1. Diagonal split emits zero cartoon stroke-width="10" or "8"
        let split_svg = format!(
            "{}",
            render_diagonal_split_comparison(
                20.0, 1.0, 90.0, "Jakarta", "WIB", "#54c2ab", "Bali", "WITA", "#d1822a", "≠"
            )
        );
        assert!(!split_svg.contains("stroke-width=\"10\""));
        assert!(!split_svg.contains("stroke-width=\"8\""));

        // 2. Map-integrated label uses clip-path wipe instead of truncating centered text
        let lbl_svg = format!(
            "{}",
            render_map_integrated_label(
                "Pacific Ocean", 0.45, 540.0, 960.0, 54, -4.0, "#e4fcff", "#043242", 0.7, None, 1.0
            )
        );
        assert!(lbl_svg.contains("map-lbl-PacificOcean-540"), "got: {lbl_svg}");
        assert!(lbl_svg.contains("Pacific Ocean"), "got: {lbl_svg}");

        // 3. Editorial primitives render cleanly
        let tonal = format!(
            "{}",
            render_tonal_infill_label(20.0, 5.0, "Spain", 420.0, 720.0, -6.0, 64, "#b83b0a", "#5c1b02", 1.0)
        );
        assert!(tonal.contains("Spain") && tonal.contains("#b83b0a"));

        let morph = format!(
            "{}",
            render_state_color_morph_title(
                45.0, 10.0, 35.0, "SIMPLE", "SIMPLE?", 540.0, 780.0, -7.5, 96,
                GlowPreset::Emerald, GlowPreset::Crimson
            )
        );
        assert!(morph.contains("SIMPLE") && morph.contains('?'), "got morph: {morph}");

        let infill = format!(
            "{}",
            render_tonal_infill_territory(
                20.0,
                5.0,
                "spain",
                "M 100 100 L 200 100 L 200 200 Z",
                "#e8962e",
                "#b83b0a",
                "#ffd599",
                "Spain",
                150.0,
                150.0,
                -8.0,
                56,
                (120.0, 120.0),
                240.0,
            )
        );
        assert!(infill.contains("Spain") && infill.contains("tonal-clip-spain"));

        let ruler = format!(
            "{}",
            render_depth_dimension_ruler(20.0, 4.0, 480.0, 560.0, 1460.0, 900.0, "945 M", "(3100 FT)")
        );
        assert!(ruler.contains("945 M") && ruler.contains("3100 FT"));

        let fly = format!(
            "{}",
            render_camera_flythrough_exit(105.0, 100.0, 300.0, 600.0, svgr!(<circle cx="300" cy="600" r="40" />))
        );
        assert!(fly.contains("scale("));

        let cut = format!(
            "{}",
            render_cross_section_frame(520.0, 1480.0, Some(540.0), "Gibraltar 945m", "Channel 75m", Svgr::empty())
        );
        assert!(cut.contains("Gibraltar 945m"), "got cut: {cut}");
        assert!(cut.contains("540.00") || cut.contains("ffd23f"), "got cut: {cut}");

        let halo = format!(
            "{}",
            render_ambient_halo_ellipse(540.0, 960.0, 185.0, 135.0, GlowPreset::Cyan, 0.85)
        );
        assert!(halo.contains("geo-halo-cyan"), "got halo: {halo}");

        let mix = super::tokens::audio::master_mix_options();
        assert!((mix.limiter.expect("limiter").ceiling_db - (-1.5)).abs() < 1e-6);

        let (rev_svg, _) = super::craft::render_anchored_callout(
            104.0,
            "rev-test",
            540.0,
            900.0,
            "BALI",
            None,
            48,
            super::craft::AnchoredCalloutStyle::HighlighterTape {
                ribbon_fill: super::tokens::colors::HIGHLIGHTER_YELLOW,
                ink_fill: super::tokens::colors::HIGHLIGHTER_INK,
                leader_dx: 0.0,
                leader_dy: -70.0,
            },
            40.0,
            super::craft::TextExit::ReverseZSlam8f { start_f: 100.0 },
        );
        let rev_str = format!("{rev_svg}");
        assert!(rev_str.contains("scale(") && !rev_str.contains("scale(0."));
    }

    #[test]
    fn tokens_match_dtcg_json_single_source_of_truth() {
        use super::tokens::{audio, fonts, safe_zone, timing};
        use std::path::Path;

        let tokens_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tokens");
        let load = |name: &str| -> serde_json::Value {
            let raw = std::fs::read_to_string(tokens_dir.join(name))
                .unwrap_or_else(|e| panic!("failed reading {name}: {e}"));
            serde_json::from_str(&raw).unwrap_or_else(|e| panic!("invalid JSON in {name}: {e}"))
        };
        let parse_px = |v: &serde_json::Value| -> f64 {
            v.as_str()
                .expect("dimension string")
                .trim_end_matches("px")
                .parse::<f64>()
                .expect("valid px number")
        };

        let foundation = load("foundation.tokens.json");
        let motion = load("motion.tokens.json");
        let camera = load("camera.tokens.json");
        let audio_json = load("audio.tokens.json");

        let g_cam = &camera["geoverum"]["camera"];
        let g_mot = &motion["geoverum"]["motion"];
        let g_aud = &audio_json["geoverum"]["audio"];
        let g_sz = &foundation["geoverum"]["safe_zone_9x16"];
        let g_typ = &foundation["geoverum"]["typography"];

        assert!((timing::HOLD_JERK_MAX_PX_F2 - g_cam["smoothness_jerk_limits"]["hold_median_max_px_per_f2"]["$value"].as_f64().unwrap()).abs() < 1e-9);
        assert!((timing::LIVING_CAMERA_MIN_VEL_PX_F - g_cam["living_camera"]["min_active_velocity_px_per_f"]["$value"].as_f64().unwrap()).abs() < 1e-9);
        assert_eq!(timing::LIVING_CAMERA_MAX_STATIC_RUN_FRAMES as u64, g_cam["living_camera"]["max_static_run_frames"]["$value"].as_u64().unwrap());
        assert!((timing::PATTERN_INTERRUPT_MEDIAN_S - g_cam["pattern_interrupt_cadence"]["median_interval_s"]["$value"].as_f64().unwrap()).abs() < 1e-9);
        assert!((timing::SWOOSH_MEDIAN_FRAMES - g_cam["swoosh"]["median_duration_frames"]["$value"].as_f64().unwrap()).abs() < 1e-9);

        assert!((timing::VISUAL_ANTICIPATION_LEAD_FRAMES - g_mot["visual_anticipation_lead_frames"]["$value"].as_f64().unwrap()).abs() < 1e-9);
        assert!((timing::SUBTITLE_FADE_IN_FRAMES - g_mot["subtitle_editorial"]["fade_in_frames"]["$value"].as_f64().unwrap()).abs() < 1e-9);

        assert!((timing::AV_SYNC_PRELAP_FRAMES - g_aud["av_sync"]["transition_prelap_frames"]["$value"].as_f64().unwrap()).abs() < 1e-9);
        assert!((f64::from(audio::MASTER_INTEGRATED_LUFS) - g_aud["master_integrated_lufs_target"]["$value"].as_f64().unwrap()).abs() < 1e-5);
        assert!((f64::from(audio::TRUE_PEAK_CEILING_DBFS) - g_aud["true_peak_ceiling_dbfs"]["$value"].as_f64().unwrap()).abs() < 1e-5);
        assert!((f64::from(audio::NARRATION_LUFS) - g_aud["layers"]["narration_lufs"]["$value"].as_f64().unwrap()).abs() < 1e-5);

        let canvas_h = parse_px(&g_sz["canvas_height_px"]["$value"]);
        assert!((safe_zone::RIGHT_RAIL_START_Y - parse_px(&g_sz["right_rail_start_y_px"]["$value"])).abs() < 1e-9);
        assert!((safe_zone::ORGANIC_TOP - parse_px(&g_sz["organic"]["top_px"]["$value"])).abs() < 1e-9);
        assert!((safe_zone::ORGANIC_BOTTOM_MARGIN - parse_px(&g_sz["organic"]["bottom_px"]["$value"])).abs() < 1e-9);
        assert!((safe_zone::ORGANIC_MAX_Y - (canvas_h - parse_px(&g_sz["organic"]["bottom_px"]["$value"]))).abs() < 1e-9);
        assert!((safe_zone::ORGANIC_LEFT - parse_px(&g_sz["organic"]["left_px"]["$value"])).abs() < 1e-9);
        assert!((safe_zone::ORGANIC_RIGHT_UPPER_MARGIN - parse_px(&g_sz["organic"]["right_upper_px"]["$value"])).abs() < 1e-9);
        assert!((safe_zone::ORGANIC_RIGHT_LOWER_MARGIN - parse_px(&g_sz["organic"]["right_lower_px"]["$value"])).abs() < 1e-9);

        assert_eq!(fonts::DISPLAY_NEOGROTESK, g_typ["display_neogrotesk"]["$value"].as_str().unwrap());
        assert_eq!(fonts::DISPLAY_HEAVY, g_typ["display_heavy"]["$value"].as_str().unwrap());
        assert_eq!(fonts::HISTORICAL_SERIF, g_typ["historical_serif"]["$value"].as_str().unwrap());
        assert_eq!(fonts::SUBTITLE_EDITORIAL, g_typ["subtitle_editorial"]["$value"].as_str().unwrap());
        assert_eq!(fonts::ANNOTATION_HANDWRITTEN, g_typ["annotation_handwritten"]["$value"].as_str().unwrap());
    }

    #[test]
    fn voice_align_captions_fixture_parses_strictly_with_fframes_subtitles() {
        use fframes::media::Subtitles;
        use std::path::Path;

        let cap_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../studio/pipeline/tests/fixtures/visual_audit_captions.json");
        let raw = std::fs::read_to_string(&cap_path)
            .unwrap_or_else(|e| panic!("failed reading {}: {e}", cap_path.display()));
        let track = Subtitles::parse(&raw).expect("voice_align captions.json must pass strict fframes::media::Subtitles::parse");
        assert!(track.cues().len() >= 8);
        let total_words: usize = track.cues().iter().map(|c| c.words.len()).sum();
        assert_eq!(total_words, 31);

        // Verify fframes rejects malformed captions.json with extra top-level `words` key
        let mut bad_json: serde_json::Value = serde_json::from_str(&raw).unwrap();
        bad_json["words"] = serde_json::json!([]);
        assert!(Subtitles::parse(&bad_json.to_string()).is_err());
    }

    #[test]
    fn seam_locked_suffix_morph_living_camera_and_3d_pine_forest() {
        use super::craft::{
            clamped_callout_offset, estimate_display_text_width, render_state_color_morph_title,
        };
        use super::drone3d::{Drone3dRig, Drone3dWaypoint, LivingCameraDrift, PacingUrgency};
        use super::glow::GlowPreset;

        // 1. Proportional width accurately sizes wide uppercase Montserrat display strings
        let w_massive = estimate_display_text_width("MASSIVE", 94.0);
        assert!(w_massive > 440.0 && w_massive < 520.0, "unexpected wide uppercase width: {w_massive}");

        // 2. Suffix morph locks `text_before` to text-anchor="end" and `suffix` to text-anchor="start"
        let morph = format!(
            "{}",
            render_state_color_morph_title(
                230.0, 166.0, 214.0, "MASSIVE", "MASSIVE?", 520.0, 440.0, -4.0, 94,
                GlowPreset::Emerald, GlowPreset::Crimson
            )
        );
        assert!(morph.contains("name: text-anchor, value: end"), "base must anchor end: {morph}");
        assert!(morph.contains("name: text-anchor, value: start"), "suffix must anchor start: {morph}");
        assert!(morph.contains("MASSIVE") && morph.contains('?'));

        // 3. Safe-zone callout clamp keeps wide uppercase ribbons inside organic right rail
        let (dx, dy) = clamped_callout_offset(880.0, 1020.0, "NORTHERN PLAINS", 36, 60.0, 0.0, false);
        let cx = 880.0 + dx;
        let ribbon_w = estimate_display_text_width("NORTHERN PLAINS", 36.0) + 52.0;
        let half_w = ribbon_w * 0.5;
        assert!(cx + half_w <= 888.0, "callout exceeded lower-right rail: {}", cx + half_w);
        assert!(1020.0 + dy >= 269.0);

        // 4. LivingCameraDrift keeps 3D eye always moving smoothly across calm holds
        let living_rig = Drone3dRig::new(
            vec![
                Drone3dWaypoint {
                    frame: 1.0,
                    target: [0.0, 0.0, 0.0],
                    distance: 46.0,
                    azimuth_deg: -4.0,
                    elevation_deg: 60.0,
                    fov_deg: 44.0,
                    roll_deg: -1.0,
                    focus_blur: 0.0,
                    urgency: PacingUrgency::Gliding,
                },
                Drone3dWaypoint {
                    frame: 150.0,
                    target: [0.0, 0.0, 0.0],
                    distance: 42.0,
                    azimuth_deg: 4.0,
                    elevation_deg: 56.0,
                    fov_deg: 44.0,
                    roll_deg: 1.0,
                    focus_blur: 0.0,
                    urgency: PacingUrgency::Narrative,
                },
            ],
            30.0,
        )
        .with_living_drift(LivingCameraDrift::documentary_gentle());
        let baked = living_rig.precompute(150);
        let min_eye_speed = (10..=145)
            .map(|f| baked.pose(f).camera_speed_mps)
            .fold(f32::INFINITY, f32::min);
        assert!(min_eye_speed > 0.25, "living camera stalled: {min_eye_speed}");
        assert!(baked.max_hold_jerk() <= 0.05, "hold jerk too high: {}", baked.max_hold_jerk());

        // 5. Batched 3D boreal pine forest constructs valid trunk, canopy, and snow-cap geometry
        #[cfg(feature = "three_d")]
        {
            use super::biome3d::{PineForest3dMeshes, PineTreePlacement};
            let forest = PineForest3dMeshes::from_placements(&[
                PineTreePlacement { x: -2.0, z: -1.0, scale: 1.0, rot_y: 0.2, snow_eligible: true },
                PineTreePlacement { x: 1.5, z: 0.5, scale: 0.85, rot_y: 1.1, snow_eligible: false },
            ]);
            assert_eq!(forest.tree_count, 2);
            assert!(forest.trunks.triangle_count() > 0);
            assert!(forest.lower_canopy.triangle_count() > 0);
            assert!(forest.upper_canopy.triangle_count() > 0);
            assert!(forest.snow_caps.as_ref().expect("snow caps").triangle_count() > 0);
        }
    }

    #[test]
    fn hd_terrain_parallel_grading_cache_and_widgets_work_deterministically() {
        use super::glow::GlowPreset;
        use super::hd_terrain::{
            DemSurfaces, GradedTexture, MercSlabBounds, TerrainGrade, grade_terrain_parallel,
            load_or_build_graded_terrain_cached,
        };
        use super::map_layers::{
            render_city_pin, render_diegetic_watch_dial, render_telecom_signal_waves,
        };
        use super::typography::render_crisp_text;

        let bounds = MercSlabBounds {
            lon_min: 100.0,
            lon_max: 120.0,
            lat_min: -10.0,
            lat_max: 10.0,
            slab_w: 32.0,
            slab_d: 30.0,
        };
        let center = bounds.lonlat_to_slab(110.0, 0.0, 0.5);
        assert!(center[0].abs() < 1e-4 && (center[1] - 0.5).abs() < 1e-6 && center[2].abs() < 1e-3);

        // Synthetic 32x24 Terrarium DEM (left ocean ~-1000m, right mountain ~+1200m)
        let (w, h) = (32usize, 24usize);
        let mut dem_rgba = vec![0u8; w * h * 4];
        let mut sat_rgba = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let elev_m = if x < w / 2 { -1000.0f32 } else { 1200.0f32 };
                let val = elev_m + 32768.0;
                let r = (val / 256.0).floor() as u8;
                let g = (val - f32::from(r) * 256.0).floor() as u8;
                let o = (y * w + x) * 4;
                dem_rgba[o] = r;
                dem_rgba[o + 1] = g;
                dem_rgba[o + 2] = 0;
                dem_rgba[o + 3] = 255;
                sat_rgba[o] = 60;
                sat_rgba[o + 1] = 120;
                sat_rgba[o + 2] = 90;
                sat_rgba[o + 3] = 255;
            }
        }

        let dem = DemSurfaces::from_terrarium_rgba(&dem_rgba, w, h, 1.35);
        assert_eq!(dem.normal_rgba.len(), w * h * 4);
        assert!(dem.elev[0] < 0.0 && dem.elev[w - 1] > 0.0);

        let sat = grade_terrain_parallel(
            Some(&sat_rgba),
            &dem,
            TerrainGrade::TropicalSatellite { skirt_rgb: [12.0, 50.0, 74.0] },
        );
        let parch = grade_terrain_parallel(
            None,
            &dem,
            TerrainGrade::HistoricalParchment { skirt_rgb: [80.0, 100.0, 102.0] },
        );
        assert_eq!(sat.len(), w * h * 4);
        assert_eq!(parch.len(), w * h * 4);

        // Disk cache round-trip in temp directory
        let cache_file = std::env::temp_dir().join("geoverum_hd_terrain_unit_test.gvtx");
        let _ = std::fs::remove_file(&cache_file);
        let mut build_calls = 0usize;
        let first = load_or_build_graded_terrain_cached(&cache_file, w as u32, h as u32, || {
            build_calls += 1;
            GradedTexture {
                width: w as u32,
                height: h as u32,
                color_rgba: sat.clone(),
                normal_rgba: dem.normal_rgba.clone(),
            }
        });
        let second = load_or_build_graded_terrain_cached(&cache_file, w as u32, h as u32, || {
            build_calls += 1;
            unreachable!("cache hit should bypass rebuild")
        });
        assert_eq!(build_calls, 1);
        assert_eq!(first.color_rgba, second.color_rgba);
        assert_eq!(first.normal_rgba, second.normal_rgba);
        let _ = std::fs::remove_file(&cache_file);

        // Promoted UI widgets render non-empty SVG cleanly
        assert!(!render_crisp_text("WITA", 540.0, 960.0, "Montserrat", 56, 900, "#ffffff", 1.0).svg_tree.nodes.is_empty());
        assert!(!render_diegetic_watch_dial(540.0, 650.0, 58.0, 12.5, "#00d4ff", GlowPreset::Cyan, "BALI", "WITA", 1.0, 1.0).svg_tree.nodes.is_empty());
        assert!(!render_city_pin(540.0, 960.0, "#00d4ff", 1.0, 1.0).svg_tree.nodes.is_empty());
        assert!(!render_telecom_signal_waves(20.0, 5.0, 540.0, 960.0, 120.0, 1.0).svg_tree.nodes.is_empty());
    }

    #[test]
    fn studio_mechanics_primitives_render_deterministically() {
        use super::glow::GlowPreset;
        use super::map_layers::WipeDirection;
        use super::mechanics::{
            LeaderboardRow, render_35mm_film_strip_transition, render_abyss_spotlight_mask,
            render_animated_leaderboard, render_blueprint_fact_sheet_backdrop,
            render_color_matched_region_tag, render_dual_glow_hero_title, render_fog_of_war_mask,
            render_molten_frontline_seam, render_radar_radius_sweep, render_radial_chord_network,
            render_rubber_stamp_slam, render_shadow_curtain_wipe, render_strikethrough_swap_title,
        };
        use super::tokens::colors;

        let stamp = format!("{}", render_rubber_stamp_slam(28.0, 20.0, "FREE", 540.0, 920.0, -8.0, 124, colors::RUBBER_STAMP_CRIMSON));
        assert!(stamp.contains("FREE") && stamp.contains(colors::RUBBER_STAMP_CRIMSON));

        let film = format!("{}", render_35mm_film_strip_transition(120.0, 100.0, "1876-1878", true));
        assert!(film.contains("1876-1878") && film.contains("50MM"));
        let scratch = format!("{}", render_35mm_film_strip_transition(200.0, 100.0, "1876-1878", true));
        assert!(scratch.contains("<line") || scratch.contains("line"));

        let seam = format!("{}", render_molten_frontline_seam(40.0, 10.0, 45.0, "M 100 900 L 900 880", 800.0, 6.0, 1.0));
        assert!(seam.contains(colors::MOLTEN_SEAM_OUTER) && seam.contains(colors::MOLTEN_SEAM_CORE));

        let radar = format!("{}", render_radar_radius_sweep(60.0, 20.0, 540.0, 960.0, 320.0, -45.0, Some("2,440 km"), 1.0));
        assert!(radar.contains("geo-radar-hatch") && radar.contains("2,440 km"));

        let fog = format!("{}", render_fog_of_war_mask("fog-test", &[(540.0, 960.0, 220.0)], 1.0));
        assert!(fog.contains("fog-test") && fog.contains(colors::FOG_OF_WAR_DARK));

        let net = format!(
            "{}",
            render_radial_chord_network(80.0, 20.0, 50.0, 540.0, 960.0, 260.0, &["Glass", "Green", "Hagan", "Swain"], Some("97%"), 1.0)
        );
        assert!(net.contains("Glass") && net.contains("97%"));

        let dual = format!(
            "{}",
            render_dual_glow_hero_title(60.0, 20.0, 45.0, "Super", "El Nino", 540.0, 740.0, 104, GlowPreset::Crimson, GlowPreset::RoyalBlue)
        );
        assert!(dual.contains("Super") && dual.contains("El Nino"));

        let swap = format!("{}", render_strikethrough_swap_title(90.0, 50.0, "Caspian", "Sea", "Lake", 540.0, 820.0, 76));
        assert!(swap.contains("Caspian") && swap.contains("Lake"));

        let bp = format!("{}", render_blueprint_fact_sheet_backdrop(1.0));
        assert!(bp.contains("geo-blueprint-grid"));

        let tag = format!("{}", render_color_matched_region_tag(40.0, 20.0, 540.0, 960.0, 360.0, 800.0, "South Asia", "#22a830", "#ffffff", 34));
        assert!(tag.contains("South Asia") && tag.contains("#22a830"));

        let abyss = format!("{}", render_abyss_spotlight_mask("abyss-test", 540.0, 920.0, 240.0, 1.0));
        assert!(abyss.contains("abyss-test") && abyss.contains(colors::ABYSS_OCEAN_VOID));

        let shadow = format!("{}", render_shadow_curtain_wipe(106.0, 100.0, WipeDirection::RightToLeft));
        assert!(shadow.contains("geo-shadow-wipe-grad"));

        let board = format!(
            "{}",
            render_animated_leaderboard(
                50.0,
                10.0,
                25.0,
                "WEALTH INDEX",
                1100.0,
                &[
                    LeaderboardRow { label: "Saudi Arabia", value_label: "100", start_rank: 0, end_rank: 0, start_bar_frac: 1.0, end_bar_frac: 1.0, highlighted: false },
                    LeaderboardRow { label: "Nauru", value_label: "98", start_rank: 2, end_rank: 1, start_bar_frac: 0.15, end_bar_frac: 0.96, highlighted: true },
                    LeaderboardRow { label: "USA", value_label: "48", start_rank: 1, end_rank: 2, start_bar_frac: 0.48, end_bar_frac: 0.48, highlighted: false },
                ],
            )
        );
        assert!(board.contains("WEALTH INDEX") && board.contains("Nauru"));
    }
}
