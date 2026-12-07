//! Governed **Show Package** crate for **Geoverum** (`1080x1920 @ 30 FPS`) per ADR-0002.
//!
//! Lean, overflow-safe, reference-faithful cartographic & typographic primitives organized into
//! `theme`, `typography`, `callouts`, `data`, and `stages`. Every text stroke strictly obeys
//! [`MAX_STROKE_PX`] (`<= 2.5 px`) and every font family is verified in `assets/fonts/MANIFEST.json`.

pub mod callouts;
pub mod data;
pub mod stages;
mod svg;
pub mod theme;
pub mod typography;

pub use callouts::{
    CurvedArrowSpec, DarkGlassPillSpec, HairlinePinSpec, PlacardSpec, curved_pointer_arrow,
    dark_glass_pill, hairline_pin_callout, placard_label,
};
pub use data::{
    DenialBadgeSpec, DimensionBracketSpec, DistanceBeamSpec, TerritoryHighlightSpec,
    TerritoryHighlightStyle, denial_x_badge, dimension_bracket_odometer, distance_beam_callout,
    territory_highlight_overlay, vertical_wipe_bar,
};
pub use stages::{BokehPropSpec, CrossSectionSpec, bokeh_prop_stage, cross_section_cutaway};
pub use theme::{
    ACCENT_YELLOW, ANNOTATION_ITALIC_FONT, ANNOTATION_SERIF_FONT, BODY_FONT, CYAN_GLOW,
    DISPLAY_FONT, FACTION_BLUE, GLASS_DARK, HISTORICAL_BLUE, HISTORICAL_CRIMSON, MAX_STROKE_PX,
    OCEAN_BASE_RAW, OUTLINE_DARK, SKY_ACCENT, STAMP_RED, SUBTITLE_FADE_S, SUBTITLE_FONT,
    SUBTITLE_FONT_SIZE_1080, SUBTITLE_Y_RATIO, VINTAGE_LAND, VINTAGE_SEA, map_tilt_camera_rig,
    parchment_atlas_grade, satellite_atlas_grade,
};
pub use typography::{
    DisplayTitleSpec, OrganicAnnotationSpec, QuadraticArrow, StrikeTwistSpec, TerritoryLabelSpec,
    display_title_callout, lower_third_subtitle, lower_third_subtitle_with_id, organic_annotation,
    strike_twist_headline, subtitle_cue_opacity, territory_label,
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
    fn theme_tokens_and_presets_hold_brand_invariants() {
        const { assert!(MAX_STROKE_PX <= 2.5) };
        assert_eq!(CYAN_GLOW, "#2AA8FF");
        assert_eq!(subtitle_cue_opacity(0.0, 1.0, 2.0), 0.0);
        assert_eq!(subtitle_cue_opacity(1.0, 1.0, 1.0), 0.0);
        assert!((subtitle_cue_opacity(1.5, 1.0, 2.0) - 1.0).abs() < 1e-4);

        let rig = map_tilt_camera_rig(30.0, 0.0, 90.0, 14.0, 9.0);
        assert_eq!(rig.waypoints.len(), 3);
        assert!((rig.waypoints[0].fov_deg - 36.0).abs() < 1e-6);
        assert!(rig.living_drift.is_some());

        assert!(satellite_atlas_grade().shader.sksl_source().contains("uOceanTint"));
        assert!(parchment_atlas_grade().shader.sksl_source().contains("uExposureEv"));
    }

    #[test]
    fn typography_primitives_validate_usvgr_and_auto_measure() {
        let sub = parse_valid_svg(lower_third_subtitle(
            "Across the narrow strait",
            1.0,
            1080.0,
            1920.0,
            SUBTITLE_FONT,
        ));
        assert!(sub.contains(SUBTITLE_FONT));
        let sub2 = parse_valid_svg(lower_third_subtitle_with_id("alt", "Word", 1.0, 1080.0, 1920.0, SUBTITLE_FONT));
        assert!(sub2.contains("gv-sub-sh-alt"));
        assert_empty(lower_third_subtitle("   ", 1.0, 1080.0, 1920.0, SUBTITLE_FONT));
        assert_empty(lower_third_subtitle("Text", 0.0, 1080.0, 1920.0, SUBTITLE_FONT));

        let dt = parse_valid_svg(display_title_callout(&DisplayTitleSpec {
            accent_prefix: "LARGEST",
            subtitle_line: Some("by surface area"),
            glow_hex: Some(CYAN_GLOW),
            rotate_deg: -6.0,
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

        let tlab = parse_valid_svg(territory_label(&TerritoryLabelSpec {
            accent_prefix: "North",
            glow_hex: Some(CYAN_GLOW),
            rotate_deg: -8.0,
            ..TerritoryLabelSpec::new("nd", "Dakota", 480.0, 740.0)
        }));
        assert!(tlab.contains("North"));
        assert!(tlab.contains("Dakota"));
        assert_empty(territory_label(&TerritoryLabelSpec::new("e", "  ", 0.0, 0.0)));

        let oa = parse_valid_svg(organic_annotation(&OrganicAnnotationSpec {
            font_family: ANNOTATION_ITALIC_FONT,
            arrow: Some(((540.0, 640.0), (490.0, 720.0), (520.0, 810.0))),
            ..OrganicAnnotationSpec::new("p1", "Paratethys", 540.0, 620.0)
        }));
        assert!(oa.contains("Paratethys"));
        assert!(oa.contains("italic"));
        assert_empty(organic_annotation(&OrganicAnnotationSpec::new("p0", " ", 0.0, 0.0)));
    }

    #[test]
    fn callouts_auto_size_and_validate_usvgr() {
        let short_pill = parse_valid_svg(dark_glass_pill(&DarkGlassPillSpec::new("10 AM", 360.0, 720.0)));
        let long_pill = parse_valid_svg(dark_glass_pill(&DarkGlassPillSpec {
            rotate_deg: -4.0,
            with_notch: true,
            pin_dot_below: true,
            ..DarkGlassPillSpec::new("1:30 PM NDT", 360.0, 720.0)
        }));
        assert!(short_pill.contains("10 AM"));
        assert!(long_pill.contains("1:30 PM NDT"));
        assert_ne!(short_pill, long_pill);
        assert_empty(dark_glass_pill(&DarkGlassPillSpec::new(" ", 360.0, 720.0)));

        let plac = parse_valid_svg(placard_label(&PlacardSpec {
            leader_target: Some((420.0, 800.0)),
            ..PlacardSpec::new("UTC-8", "#1780C4", 540.0, 960.0)
        }));
        assert!(plac.contains("UTC-8"));
        assert!(plac.contains("line"));
        assert_empty(placard_label(&PlacardSpec::new(" ", "#1780C4", 540.0, 960.0)));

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
    }

    #[test]
    fn data_overlays_and_cutaway_stages_validate_usvgr() {
        let beam = parse_valid_svg(distance_beam_callout(&DistanceBeamSpec {
            secondary_label: Some("1,200 km"),
            double_headed: true,
            ..DistanceBeamSpec::new("b1", (480.0, 680.0), (580.0, 1220.0), "745 mi")
        }));
        assert!(beam.contains("745 mi"));
        assert!(beam.contains("1,200 km"));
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

        let poly = "M300,600 L420,580 L480,690 L380,760 L290,710 Z";
        for style in [
            TerritoryHighlightStyle::FlashAndTint {
                fill_hex: FACTION_BLUE,
                fill_opacity: 0.55,
                flash_progress: 0.8,
            },
            TerritoryHighlightStyle::DiagonalHatch {
                hatch_hex: "#FFFFFF",
                bloom_hex: CYAN_GLOW,
                spacing: 16.0,
            },
            TerritoryHighlightStyle::CrimsonIsolation,
        ] {
            let h = parse_valid_svg(territory_highlight_overlay(&TerritoryHighlightSpec::new("th", poly, style)));
            assert!(h.contains("path"));
        }
        assert_empty(territory_highlight_overlay(&TerritoryHighlightSpec::new(
            "empty",
            "  ",
            TerritoryHighlightStyle::CrimsonIsolation,
        )));

        let cs = parse_valid_svg(cross_section_cutaway(
            &CrossSectionSpec {
                secondary_metric: Some("(1,025 m)"),
                landmark_label: Some("Burj Khalifa"),
                landmark_metric: Some("2,717 ft"),
                ..CrossSectionSpec::new(
                    "cs1",
                    1080.0,
                    1920.0,
                    "M0,1200 L340,1380 L760,1320 L1080,1180 L1080,1920 L0,1920 Z",
                    "3,363 ft",
                )
            },
            Some(fframes::svgr!(<rect x="260" y="760" width="24" height="580" fill="#FFFFFF" />)),
        ));
        assert!(cs.contains("3,363 ft"));
        assert!(cs.contains("Burj Khalifa"));

        let bk = parse_valid_svg(bokeh_prop_stage(
            &BokehPropSpec::new("bk1", 1080.0, 1920.0, 0.85),
            fframes::svgr!(<rect x="0" y="0" width="1080" height="1920" fill="#083848" />),
            fframes::svgr!(<circle cx="540" cy="960" r="240" fill="#FFFFFF" />),
        ));
        assert!(bk.contains("feGaussianBlur"));
    }
}
