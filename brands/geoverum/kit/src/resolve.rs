//! `DaVinci` Resolve grading-ready `ProRes` encoder presets and multi-layer render pass helpers.
//!
//! Re-exported from the brand-neutral `fframes-studio-kit::delivery` module.

pub use fframes_studio_kit::delivery::{
    RenderPass, encoder_options_for_pass, prores_422_hq_encoder_options,
    prores_4444_alpha_encoder_options,
};

#[cfg(test)]
mod tests {
    use super::*;
    use fframes::{
        AudioMap, Color, Duration, FFramesContext, Frame, RenderOptions, Svgr, Video,
        cpu::CpuRenderingBackend, fframes_logger::FFramesLoggerVariant,
    };

    struct TinyOverlay;

    impl Video for TinyOverlay {
        const FPS: usize = 30;
        const WIDTH: usize = 64;
        const HEIGHT: usize = 64;
        const BACKGROUND_COLOR: Color = Color::TRANSPARENT;

        fn duration(&self) -> Duration<'_> {
            Duration::Frames(2)
        }

        fn audio(&self) -> AudioMap<'_> {
            AudioMap::none()
        }

        fn render_frame<'a>(&'a self, _frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
            fframes::svgr!(
                <svg xmlns="http://www.w3.org/2000/svg" width="64" height="64">
                    <rect x="8" y="8" width="48" height="48" fill="#E84A27" fill-opacity="0.75" />
                </svg>
            )
        }
    }

    #[test]
    fn render_pass_parsing_and_layer_predicates_match_contract() {
        assert_eq!(RenderPass::parse("full"), Some(RenderPass::Full));
        assert_eq!(RenderPass::parse("clean_plate"), Some(RenderPass::CleanPlate));
        assert_eq!(RenderPass::parse("v1"), Some(RenderPass::CleanPlate));
        assert_eq!(
            RenderPass::parse("overlay-alpha"),
            Some(RenderPass::OverlayAlpha)
        );
        assert_eq!(RenderPass::parse("v2"), Some(RenderPass::OverlayAlpha));
        assert_eq!(RenderPass::parse("unknown"), None);

        assert!(RenderPass::Full.includes_background());
        assert!(RenderPass::Full.includes_overlays());
        assert!(RenderPass::CleanPlate.includes_background());
        assert!(!RenderPass::CleanPlate.includes_overlays());
        assert!(!RenderPass::OverlayAlpha.includes_background());
        assert!(RenderPass::OverlayAlpha.includes_overlays());
    }

    #[test]
    fn prores_presets_encode_real_mov_files_through_fframes() {
        let dir = std::env::temp_dir().join(format!(
            "geoverum-prores-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        for (label, opts) in [
            ("prores422hq", prores_422_hq_encoder_options()),
            ("prores4444_alpha", prores_4444_alpha_encoder_options()),
        ] {
            let out = dir.join(format!("{label}.mov"));
            let chunks = dir.join(format!("chunks_{label}"));
            fframes::render(
                &out,
                &TinyOverlay,
                CpuRenderingBackend {
                    concurrency: 1,
                    ..Default::default()
                },
                &RenderOptions {
                    logger: FFramesLoggerVariant::Silent,
                    tmp_files_directory: Some(&chunks),
                    video_encoder_options: opts,
                    ..Default::default()
                },
            )
            .unwrap_or_else(|err| panic!("{label} encode failed: {err}"));

            let meta = std::fs::metadata(&out).unwrap();
            assert!(meta.len() > 1024, "{label} output file unexpectedly empty");
        }

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
