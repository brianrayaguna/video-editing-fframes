//! `DaVinci` Resolve grading-ready `ProRes` encoder presets and multi-layer render pass helpers.
//!
//! Uses `fframes`'s built-in `EncoderOptions` (`prores_ks` + `YuvMatrix::Bt709`) without
//! modifying core engine crates:
//! - [`prores_422_hq_encoder_options`]: 10-bit 4:2:2 `ProRes` 422 HQ for `V1` clean plate / master.
//! - [`prores_4444_alpha_encoder_options`]: 10-bit 4:4:4 + 16-bit Straight Alpha `ProRes` 4444 for
//!   `V2` typography, captions, and graphic overlays (`fframes` automatically unpremultiplies
//!   renderer RGBA into Straight Alpha during encoding, matching `DaVinci` Resolve's default).

use fframes::{AVPixelFormat, EncoderOptions, YuvMatrix, ffmpeg_sys_fframes::AVCodecID};

/// Selects which visual layers an episode renders for single-pass or multi-layer Resolve handoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderPass {
    /// Complete composited frame (background + overlays).
    #[default]
    Full,
    /// `V1` clean plate (maps, 3D globes, plates) without typography, captions, or UI overlays.
    CleanPlate,
    /// `V2` transparent overlay pass (typography, labels, captions) rendered over alpha `0`.
    OverlayAlpha,
}

impl RenderPass {
    /// Parses a pass name (`"full"`, `"clean"`, `"clean_plate"`, `"overlay"`, `"overlay_alpha"`).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "full" | "composite" => Some(Self::Full),
            "clean" | "clean_plate" | "clean-plate" | "v1" => Some(Self::CleanPlate),
            "overlay" | "overlay_alpha" | "overlay-alpha" | "alpha" | "v2" => {
                Some(Self::OverlayAlpha)
            }
            _ => None,
        }
    }

    /// Reads `FFRAMES_RENDER_PASS` from the environment, defaulting to [`RenderPass::Full`].
    pub fn from_env() -> Self {
        std::env::var("FFRAMES_RENDER_PASS")
            .ok()
            .and_then(|v| Self::parse(&v))
            .unwrap_or(Self::Full)
    }

    pub const fn includes_background(self) -> bool {
        matches!(self, Self::Full | Self::CleanPlate)
    }

    pub const fn includes_overlays(self) -> bool {
        matches!(self, Self::Full | Self::OverlayAlpha)
    }

    pub const fn default_extension(self) -> &'static str {
        match self {
            Self::Full => "mp4",
            Self::CleanPlate | Self::OverlayAlpha => "mov",
        }
    }
}

const PRORES_422_HQ_PARAMS: &[(&str, &str)] = &[("profile", "3"), ("vendor", "apl0")];
const PRORES_4444_ALPHA_PARAMS: &[(&str, &str)] = &[
    ("profile", "4"),
    ("alpha_bits", "16"),
    ("vendor", "apl0"),
];

/// Apple `ProRes` 422 HQ (`yuv422p10le`, BT.709, intra-frame) preset for `V1` color grading.
///
/// Write output to a `.mov` container.
pub fn prores_422_hq_encoder_options() -> EncoderOptions<'static> {
    EncoderOptions {
        codec: Some(AVCodecID::AV_CODEC_ID_PRORES),
        preferred_encoder: Some("prores_ks"),
        pixel_format: AVPixelFormat::AV_PIX_FMT_YUV422P10LE,
        color_matrix: YuvMatrix::Bt709,
        gop_size: 1,
        codec_params: Some(PRORES_422_HQ_PARAMS),
        ..Default::default()
    }
}

/// Apple `ProRes` 4444 with 16-bit Straight Alpha (`yuva444p10le`, BT.709, intra-frame) for `V2`.
///
/// Write output to a `.mov` container. Set `const BACKGROUND_COLOR: Color = Color::TRANSPARENT`
/// on the overlay `Video` implementation; `fframes` converts premultiplied RGBA to Straight Alpha
/// automatically so `DaVinci` Resolve composites clean edges without halos.
pub fn prores_4444_alpha_encoder_options() -> EncoderOptions<'static> {
    EncoderOptions {
        codec: Some(AVCodecID::AV_CODEC_ID_PRORES),
        preferred_encoder: Some("prores_ks"),
        pixel_format: AVPixelFormat::AV_PIX_FMT_YUVA444P10LE,
        color_matrix: YuvMatrix::Bt709,
        gop_size: 1,
        codec_params: Some(PRORES_4444_ALPHA_PARAMS),
        ..Default::default()
    }
}

/// Returns the recommended grading `EncoderOptions` for a given [`RenderPass`].
pub fn encoder_options_for_pass(pass: RenderPass) -> EncoderOptions<'static> {
    match pass {
        RenderPass::Full | RenderPass::CleanPlate => prores_422_hq_encoder_options(),
        RenderPass::OverlayAlpha => prores_4444_alpha_encoder_options(),
    }
}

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
        assert_eq!(RenderPass::parse("overlay-alpha"), Some(RenderPass::OverlayAlpha));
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
