//! Governed **Show Package** crate for **Geoverum** (`1080x1920 @ 30 FPS`) per ADR-0002.
//!
//! Organized into cohesive submodules (`theme`, `typography`, `callouts`, `data`, `stages`) with
//! typed specification structs and zero single-Episode hardcodes. Brand-neutral **Craft
//! Primitives** (`split_divider`, `diagonal_hatch_pattern`, `tracking_collapse_title`,
//! `film_strip_sprocket_frame`, `meter_rise_state`, `Drone3dRig::tilted_plane_sweep`) live in
//! `fframes-studio-kit`.

pub mod callouts;
pub mod data;
pub mod stages;
mod svg;
pub mod theme;
pub mod typography;

pub use callouts::{
    BadgeIcon, CurvedArrowSpec, DarkGlassPillSpec, HairlinePinSpec, LanguageCalloutSpec,
    MicroTagSpec, PlacardSpec, SpecPillSpec, SpeechCalloutSpec, curved_pointer_arrow,
    dark_glass_pill, hairline_pin_callout, language_callout_badge, placard_label, spec_pill_badge,
    speech_callout, terrain_micro_tag,
};
pub use data::{
    DenialBadgeSpec, DimensionBracketSpec, DistanceBeamSpec, ImpactStampSpec,
    ThermometerCalloutSpec, denial_x_badge, dimension_bracket_odometer, distance_beam_callout,
    impact_stamp, mercury_thermometer_callout, vertical_wipe_bar,
};
pub use stages::{
    BlueprintStageSpec, CutoutSpecimenSpec, RibbonBannerSpec, ScrollCardSpec, blueprint_grid_stage,
    cutout_specimen_card, parchment_ribbon_banner, parchment_scroll_card,
};
pub use theme::{
    ACCENT_YELLOW, BLUEPRINT_ACCENT, BLUEPRINT_GRADIENT_STOPS, BODY_FONT, CYAN_GLOW, DISPLAY_FONT,
    FACTION_BLUE, GLASS_DARK, OUTLINE_DARK, PARCHMENT_INK, SERIF_FONT, SKY_ACCENT, STAMP_FONT,
    STAMP_RED, SUBTITLE_FADE_S, SUBTITLE_FONT, SUBTITLE_FONT_SIZE_1080, SUBTITLE_Y_RATIO,
    THERMAL_RAMP_STOPS, VINTAGE_LAND, VINTAGE_SEA, blueprint_comparison_rig, parchment_atlas_grade,
    satellite_atlas_grade, scientific_anomaly_field, thermal_rise_state,
};
pub use typography::{
    DisplayTitleSpec, EraHeaderSpec, NeonHeadlineSpec, StatHeadlineSpec, StrikeTwistSpec,
    display_title_callout, era_serif_header, lower_third_subtitle, neon_headline,
    stat_accent_headline, strike_twist_headline, subtitle_cue_opacity,
};

#[cfg(test)]
mod tests {
    use fframes::{Svgr, usvgr};

    use super::*;

    fn parse_valid_svg(node: Svgr<'static>) -> String {
        let debug = format!("{:?}", node.svg_tree);
        assert_ne!(node.svg_tree.nodes.len(), 0, "expected non-empty SVG subtree");
        let doc = fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width="1080" height="1920" viewBox="0 0 1080 1920">
                {node}
            </svg>
        );
        let mut cache = usvgr::Cache::new_with_text_cache(16);
        let fontdb = usvgr::fontdb::Database::default();
        doc.into_svg_tree(&usvgr::Options::default(), &mut cache, &fontdb)
            .expect("component must produce valid usvgr tree");
        debug
    }

    fn assert_empty(node: Svgr<'static>) {
        assert_eq!(node.as_subtree().len(), 0, "expected empty Svgr");
    }

    #[test]
    fn theme_evaluators_and_degenerate_bounds() {
        assert_eq!(subtitle_cue_opacity(0.0, 1.0, 2.0), 0.0);
        assert_eq!(subtitle_cue_opacity(1.0, 1.0, 1.0), 0.0);
        assert_eq!(subtitle_cue_opacity(1.5, 2.0, 1.0), 0.0);
        assert!((subtitle_cue_opacity(1.5, 1.0, 2.0) - 1.0).abs() < 1e-4);

        let (fill, val, col) = thermal_rise_state(3.0, 1.0, 1.5, 3.4, 3.6);
        assert!(fill > 0.9 && (val - 3.4).abs() < 1e-3 && col == "#EE2230");

        let rig = blueprint_comparison_rig(30.0, 0.0, 90.0, 14.0, 9.0);
        assert_eq!(rig.waypoints.len(), 3);
        assert!((rig.waypoints[0].fov_deg - 36.0).abs() < 1e-6);
        assert!(rig.living_drift.is_some());

        assert!(satellite_atlas_grade().shader.sksl_source().contains("uOceanTint"));
        assert!(parchment_atlas_grade().shader.sksl_source().contains("uExposureEv"));
        assert!(scientific_anomaly_field(0.4).shader.sksl_source().contains("uContourDensity"));
    }

    #[test]
    fn typography_components_validate_usvgr_and_edge_cases() {
        let sub = parse_valid_svg(lower_third_subtitle(
            "Across the narrow strait",
            1.0,
            1080.0,
            1920.0,
            SUBTITLE_FONT,
        ));
        assert!(sub.contains(SUBTITLE_FONT));
        assert_empty(lower_third_subtitle("   ", 1.0, 1080.0, 1920.0, SUBTITLE_FONT));
        assert_empty(lower_third_subtitle("Text", 0.0, 1080.0, 1920.0, SUBTITLE_FONT));

        let dt = parse_valid_svg(display_title_callout(&DisplayTitleSpec {
            accent_prefix: "LARGEST",
            subtitle_line: Some("by surface area"),
            glow_hex: Some(CYAN_GLOW),
            ..DisplayTitleSpec::new("t1", "lake", 540.0, 620.0)
        }));
        assert!(dt.contains("LARGEST"));
        assert!(dt.contains("by surface area"));
        assert_empty(display_title_callout(&DisplayTitleSpec::new("t0", "  ", 540.0, 620.0)));

        let twist_mid = parse_valid_svg(strike_twist_headline(&StrikeTwistSpec {
            strike_progress: 0.85,
            replace_progress: 0.0,
            ..StrikeTwistSpec::new("st1", "Caspian", "Sea", "Lake", 540.0, 960.0)
        }));
        assert!(twist_mid.contains("Caspian"));
        assert!(twist_mid.contains("Sea"));
        let twist_end = parse_valid_svg(strike_twist_headline(&StrikeTwistSpec {
            strike_progress: 1.0,
            replace_progress: 1.0,
            ..StrikeTwistSpec::new("st2", "Caspian", "Sea", "Lake", 540.0, 960.0)
        }));
        assert!(twist_end.contains("Lake"));
        assert_empty(strike_twist_headline(&StrikeTwistSpec::new("st0", "", "", "", 540.0, 960.0)));

        let plain_neon = parse_valid_svg(neon_headline(&NeonHeadlineSpec::new(
            "h1", "Headline", "#FF2A2A", 540.0, 900.0,
        )));
        assert!(!plain_neon.contains("Ellipse"));

        let aura_neon = parse_valid_svg(neon_headline(&NeonHeadlineSpec {
            backdrop_ellipse: true,
            ..NeonHeadlineSpec::new("h2", "$10,000", "#3BFF4C", 540.0, 720.0)
        }));
        assert!(aura_neon.contains("ellipse"));
        assert_empty(neon_headline(&NeonHeadlineSpec::new(
            "h3", "   ", "#FF2A2A", 540.0, 900.0,
        )));

        let stat_both = parse_valid_svg(stat_accent_headline(&StatHeadlineSpec::new(
            "42%", "coverage", 540.0, 820.0,
        )));
        assert!(stat_both.contains(" coverage"));
        let stat_rest_only = parse_valid_svg(stat_accent_headline(&StatHeadlineSpec::new(
            "", "coverage", 540.0, 820.0,
        )));
        assert!(!stat_rest_only.contains(" coverage"));
        assert_empty(stat_accent_headline(&StatHeadlineSpec::new(
            "  ", "", 540.0, 820.0,
        )));

        let era = parse_valid_svg(era_serif_header(&EraHeaderSpec {
            with_shadow: true,
            ..EraHeaderSpec::new("1750s", 540.0, 740.0)
        }));
        assert!(era.contains(SERIF_FONT));
        assert_empty(era_serif_header(&EraHeaderSpec::new(" ", 540.0, 740.0)));
    }

    #[test]
    fn callouts_components_validate_usvgr_and_edge_cases() {
        let plain = PlacardSpec::new("UTC-8", "#1780C4", 540.0, 960.0);
        let plain_dbg = parse_valid_svg(placard_label(&plain));
        assert!(!plain_dbg.contains("line"));
        let leader_dbg = parse_valid_svg(placard_label(&PlacardSpec {
            leader_target: Some((420.0, 800.0)),
            ..plain
        }));
        assert!(leader_dbg.contains("line"));
        assert_empty(placard_label(&PlacardSpec::new(" ", "#1780C4", 540.0, 960.0)));

        let glass = parse_valid_svg(dark_glass_pill(&DarkGlassPillSpec {
            with_rim: true,
            with_notch: true,
            pin_dot_below: true,
            ..DarkGlassPillSpec::new("Calgary", 360.0, 720.0)
        }));
        assert!(glass.contains("Calgary"));
        assert_empty(dark_glass_pill(&DarkGlassPillSpec::new(" ", 360.0, 720.0)));

        let hpin = parse_valid_svg(hairline_pin_callout(&HairlinePinSpec {
            elbow_pos: Some((680.0, 620.0)),
            dot_fill_hex: STAMP_RED,
            ..HairlinePinSpec::new("Bosphorus", (560.0, 610.0), (740.0, 690.0))
        }));
        assert!(hpin.contains("Bosphorus"));
        assert_empty(hairline_pin_callout(&HairlinePinSpec::new(" ", (0.0, 0.0), (10.0, 10.0))));

        let arrow = parse_valid_svg(curved_pointer_arrow(&CurvedArrowSpec::new(
            (540.0, 640.0),
            (460.0, 780.0),
            (520.0, 920.0),
        )));
        assert!(arrow.contains("path"));
        assert_empty(curved_pointer_arrow(&CurvedArrowSpec {
            progress: 0.0,
            ..CurvedArrowSpec::new((0.0, 0.0), (50.0, 50.0), (100.0, 100.0))
        }));

        let speech_accent_only = parse_valid_svg(speech_callout(&SpeechCalloutSpec {
            accent: Some("NORTH"),
            ..SpeechCalloutSpec::new("", 540.0, 520.0, (540.0, 540.0), (520.0, 610.0))
        }));
        assert!(!speech_accent_only.contains(" NORTH"));
        assert_empty(speech_callout(&SpeechCalloutSpec {
            accent: Some("   "),
            ..SpeechCalloutSpec::new("", 540.0, 520.0, (540.0, 540.0), (520.0, 610.0))
        }));

        for icon in [BadgeIcon::None, BadgeIcon::Weight, BadgeIcon::Ruler, BadgeIcon::Clock] {
            let dbg = parse_valid_svg(spec_pill_badge(&SpecPillSpec {
                icon,
                ..SpecPillSpec::new("120 km", "75 mi", 480.0, 1240.0)
            }));
            assert!(dbg.contains(DISPLAY_FONT));
            assert!(dbg.contains(BODY_FONT));
        }
        assert_empty(spec_pill_badge(&SpecPillSpec::new(" ", "", 480.0, 1240.0)));

        parse_valid_svg(terrain_micro_tag(&MicroTagSpec::new("Ridge", 500.0, 800.0)));
        assert_empty(terrain_micro_tag(&MicroTagSpec::new("  ", 500.0, 800.0)));

        let lang_left = parse_valid_svg(language_callout_badge(&LanguageCalloutSpec {
            label_on_right: false,
            ..LanguageCalloutSpec::new("Dialect", (600.0, 780.0), (690.0, 570.0))
        }));
        assert!(lang_left.contains("end"));
        assert_empty(language_callout_badge(&LanguageCalloutSpec::new(
            " ",
            (600.0, 780.0),
            (690.0, 570.0),
        )));
    }

    #[test]
    fn data_and_stages_components_validate_usvgr_and_edge_cases() {
        let beam = parse_valid_svg(distance_beam_callout(&DistanceBeamSpec {
            secondary_label: Some("1,200 km"),
            double_headed: true,
            ..DistanceBeamSpec::new("b1", (480.0, 680.0), (580.0, 1220.0), "745 mi")
        }));
        assert!(beam.contains("745 mi"));
        assert!(beam.contains("1,200 km"));
        let beam_early = parse_valid_svg(distance_beam_callout(&DistanceBeamSpec {
            progress: 0.20,
            secondary_label: Some("1,200 km"),
            ..DistanceBeamSpec::new("b2", (480.0, 680.0), (580.0, 1220.0), "745 mi")
        }));
        assert!(!beam_early.contains("745 mi"));
        assert_empty(distance_beam_callout(&DistanceBeamSpec {
            progress: 0.0,
            ..DistanceBeamSpec::new("b0", (0.0, 0.0), (100.0, 100.0), "10 km")
        }));

        let dx = parse_valid_svg(denial_x_badge(&DenialBadgeSpec::new("x1", 540.0, 860.0)));
        assert!(dx.contains("circle"));
        assert_empty(denial_x_badge(&DenialBadgeSpec {
            opacity: 0.0,
            ..DenialBadgeSpec::new("x0", 540.0, 860.0)
        }));

        let wipe = parse_valid_svg(vertical_wipe_bar(540.0, 1920.0, 28.0, 1.0));
        assert!(wipe.contains("rect"));
        assert_empty(vertical_wipe_bar(540.0, 1920.0, 28.0, 0.0));

        let bracket = parse_valid_svg(dimension_bracket_odometer(&DimensionBracketSpec {
            secondary_paren: Some("(62 mi)"),
            ..DimensionBracketSpec::new(280.0, 980.0, 800.0, 940.0, 790.0, "100", "km")
        }));
        assert!(bracket.contains(" km"));
        assert!(bracket.contains("(62 mi)"));
        let bracket_no_unit = parse_valid_svg(dimension_bracket_odometer(
            &DimensionBracketSpec::new(280.0, 980.0, 800.0, 940.0, 790.0, "100", ""),
        ));
        assert!(!bracket_no_unit.contains("\" \""));
        assert_empty(dimension_bracket_odometer(&DimensionBracketSpec::new(
            280.0, 980.0, 800.0, 940.0, 790.0, "", "",
        )));

        parse_valid_svg(mercury_thermometer_callout(&ThermometerCalloutSpec::new(
            540.0, 960.0, 0.85, "#EE2230", "+2.0°C",
        )));
        assert_empty(mercury_thermometer_callout(&ThermometerCalloutSpec {
            opacity: 0.0,
            ..ThermometerCalloutSpec::new(540.0, 960.0, 0.85, "#EE2230", "+2.0°C")
        }));

        let stamp = parse_valid_svg(impact_stamp(&ImpactStampSpec::new(
            "STAMP", 480.0, 960.0, 1.2, 1.0,
        )));
        assert!(stamp.contains(STAMP_FONT));
        assert_empty(impact_stamp(&ImpactStampSpec {
            fade_out_start_s: Some(2.0),
            ..ImpactStampSpec::new("STAMP", 480.0, 960.0, 2.5, 1.0)
        }));

        parse_valid_svg(blueprint_grid_stage(&BlueprintStageSpec {
            pan_x: -45.0,
            pan_y: -30.0,
            ..BlueprintStageSpec::new("bp", 1080.0, 1920.0)
        }));
        assert_empty(blueprint_grid_stage(&BlueprintStageSpec {
            opacity: 0.0,
            ..BlueprintStageSpec::new("bp", 1080.0, 1920.0)
        }));

        parse_valid_svg(parchment_ribbon_banner(&RibbonBannerSpec::new(
            "NORTH", 540.0, 680.0,
        )));
        assert_empty(parchment_ribbon_banner(&RibbonBannerSpec::new(
            "  ", 540.0, 680.0,
        )));

        let unsigned = parse_valid_svg(parchment_scroll_card(&ScrollCardSpec {
            sign_progress: 0.0,
            ..ScrollCardSpec::new("doc0", ["Charter", "", ""], 540.0, 920.0)
        }));
        assert!(!unsigned.contains("stroke-dashoffset"));
        let signed = parse_valid_svg(parchment_scroll_card(&ScrollCardSpec::new(
            "doc1",
            ["Charter", "of", "Navigation"],
            540.0,
            920.0,
        )));
        assert!(signed.contains("stroke-dashoffset"));

        let specimen = parse_valid_svg(cutout_specimen_card(&CutoutSpecimenSpec {
            silhouette_path: "M-20,-10 L20,-10 L10,20 Z",
            ..CutoutSpecimenSpec::new("sp1", "1.", "Mariana", "10,984 m", 680.0, 620.0)
        }));
        assert!(specimen.contains("Mariana"));
        assert_empty(cutout_specimen_card(&CutoutSpecimenSpec::new(
            "sp0", "", "", "", 680.0, 620.0,
        )));
    }
}
