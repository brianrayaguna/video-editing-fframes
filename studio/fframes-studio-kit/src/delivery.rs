//! Studio mastering, broadcast delivery, and `DaVinci` Resolve `ProRes` encoder presets.
//!
//! All video presets explicitly set `YuvMatrix::Bt709` (never relying on `fframes`'s `Bt601`
//! default), and audio presets default to 48 kHz studio sample rate.

use fframes::{
    AVPixelFormat, EncoderOptions, MKTAG, YuvMatrix,
    ffmpeg_sys_fframes::{AVCodecID, AVSampleFormat},
};

/// Selects which visual layers an episode renders for single-pass or multi-layer NLE handoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderPass {
    /// Complete composited frame (background + overlays).
    #[default]
    Full,
    /// `V1` clean plate / textless master without typography, captions, or UI overlays.
    CleanPlate,
    /// `V2` transparent overlay pass (typography, labels, captions) rendered over alpha `0`.
    OverlayAlpha,
}

impl RenderPass {
    /// Parses a pass name (`"full"`, `"clean"`, `"clean_plate"`, `"textless"`, `"overlay"`, `"overlay_alpha"`).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "full" | "composite" => Some(Self::Full),
            "clean" | "clean_plate" | "clean-plate" | "textless" | "v1" => Some(Self::CleanPlate),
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

/// Studio archive & platform delivery codec presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryCodec {
    /// Apple `ProRes` 422 HQ 10-bit 4:2:2 intra-frame `.mov` archive/grading master.
    ProRes422Hq,
    /// Apple `ProRes` 4444 10-bit 4:4:4 + 16-bit Straight Alpha `.mov` overlay master.
    ProRes4444Alpha,
    /// H.264 High Profile 8-bit 4:2:0 closed-GOP `.mp4` delivery master (`libx264`).
    H264High,
    /// Apple `VideoToolbox` hardware H.264 High Profile 8-bit 4:2:0 closed-GOP `.mp4` delivery master.
    H264VideoToolbox,
    /// H.265 / HEVC Main10 10-bit 4:2:0 closed-GOP (`hvc1`) `.mp4` delivery master.
    H265Main10,
    /// AV1 (`libsvtav1`) 8-bit 4:2:0 closed-GOP `.mp4` streaming master.
    Av1,
}

const PRORES_422_HQ_PARAMS: &[(&str, &str)] = &[("profile", "3"), ("vendor", "apl0")];
const PRORES_4444_ALPHA_PARAMS: &[(&str, &str)] = &[
    ("profile", "4"),
    ("alpha_bits", "16"),
    ("vendor", "apl0"),
];
const H264_HIGH_PARAMS: &[(&str, &str)] = &[
    ("crf", "18"),
    ("preset", "slow"),
    ("profile", "high"),
    ("x264-params", "scenecut=0:open-gop=0"),
];
const H264_VIDEOTOOLBOX_PARAMS: &[(&str, &str)] = &[("profile", "high"), ("realtime", "0")];
const H265_MAIN10_PARAMS: &[(&str, &str)] = &[
    ("crf", "20"),
    ("preset", "medium"),
    ("profile", "main10"),
    ("x265-params", "open-gop=0:scenecut=0"),
];
const AV1_PARAMS: &[(&str, &str)] = &[("crf", "24"), ("preset", "6")];

/// Apple `ProRes` 422 HQ (`yuv422p10le`, BT.709, intra-frame) preset for `V1` color grading.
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

/// Returns video `EncoderOptions` enforcing explicit `YuvMatrix::Bt709` and 2-second closed GOPs.
pub fn encoder_options_for_codec(codec: DeliveryCodec, fps: usize) -> EncoderOptions<'static> {
    let closed_gop = (fps.max(1) * 2) as i32;
    match codec {
        DeliveryCodec::ProRes422Hq => prores_422_hq_encoder_options(),
        DeliveryCodec::ProRes4444Alpha => prores_4444_alpha_encoder_options(),
        DeliveryCodec::H264High => EncoderOptions {
            codec: Some(AVCodecID::AV_CODEC_ID_H264),
            preferred_encoder: Some("libx264"),
            pixel_format: AVPixelFormat::AV_PIX_FMT_YUV420P,
            color_matrix: YuvMatrix::Bt709,
            gop_size: closed_gop,
            codec_params: Some(H264_HIGH_PARAMS),
            ..Default::default()
        },
        DeliveryCodec::H264VideoToolbox => EncoderOptions {
            codec: Some(AVCodecID::AV_CODEC_ID_H264),
            preferred_encoder: Some("h264_videotoolbox"),
            pixel_format: AVPixelFormat::AV_PIX_FMT_YUV420P,
            color_matrix: YuvMatrix::Bt709,
            gop_size: closed_gop,
            bitrate: Some(12_000_000),
            codec_params: Some(H264_VIDEOTOOLBOX_PARAMS),
            ..Default::default()
        },
        DeliveryCodec::H265Main10 => EncoderOptions {
            codec: Some(AVCodecID::AV_CODEC_ID_HEVC),
            preferred_encoder: Some("libx265"),
            pixel_format: AVPixelFormat::AV_PIX_FMT_YUV420P10LE,
            color_matrix: YuvMatrix::Bt709,
            gop_size: closed_gop,
            codec_params: Some(H265_MAIN10_PARAMS),
            tag: Some(MKTAG!('h', 'v', 'c', '1')),
            ..Default::default()
        },
        DeliveryCodec::Av1 => EncoderOptions {
            codec: Some(AVCodecID::AV_CODEC_ID_AV1),
            preferred_encoder: Some("libsvtav1"),
            pixel_format: AVPixelFormat::AV_PIX_FMT_YUV420P,
            color_matrix: YuvMatrix::Bt709,
            gop_size: closed_gop,
            codec_params: Some(AV1_PARAMS),
            ..Default::default()
        },
    }
}

/// Returns studio 48 kHz audio `EncoderOptions` (24-bit PCM for `.mov` masters or 256 kbps AAC for `.mp4`).
pub fn audio_encoder_options_48khz(pcm_24bit: bool) -> EncoderOptions<'static> {
    if pcm_24bit {
        EncoderOptions {
            codec: Some(AVCodecID::AV_CODEC_ID_PCM_S24LE),
            preferred_encoder: Some("pcm_s24le"),
            sample_rate: 48_000,
            sample_format: AVSampleFormat::AV_SAMPLE_FMT_S32,
            ..Default::default()
        }
    } else {
        EncoderOptions {
            codec: Some(AVCodecID::AV_CODEC_ID_AAC),
            preferred_encoder: Some("aac"),
            sample_rate: 48_000,
            sample_format: AVSampleFormat::AV_SAMPLE_FMT_FLTP,
            bitrate: Some(256_000),
            ..Default::default()
        }
    }
}

/// Formats a 0-indexed frame number into non-drop-frame SMPTE `HH:MM:SS:FF`.
pub fn format_smpte_timecode(frame: usize, fps: usize) -> String {
    if fps == 0 {
        return "00:00:00:00".to_string();
    }
    let ff = frame % fps;
    let total_secs = frame / fps;
    let ss = total_secs % 60;
    let total_mins = total_secs / 60;
    let mm = total_mins % 60;
    let hh = total_mins / 60;
    format!("{hh:02}:{mm:02}:{ss:02}:{ff:02}")
}

fn escape_xml(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders an SVG review burn-in bar containing SMPTE timecode, frame counter, and shot ID.
pub fn render_burn_in_overlay(
    frame: usize,
    fps: usize,
    shot_id: &str,
    width: u32,
    height: u32,
) -> String {
    let tc = format_smpte_timecode(frame, fps);
    let safe_shot = escape_xml(shot_id);
    let bar_h = ((height as f32) * 0.036).clamp(28.0, 56.0);
    let font_size = (bar_h * 0.56).round();
    let pad_x = ((width as f32) * 0.025).clamp(16.0, 48.0);
    let text_y = (bar_h * 0.70).round();
    format!(
        r##"<g id="studio-burn-in"><rect x="0" y="0" width="{width}" height="{bar_h:.0}" fill="#000000" fill-opacity="0.62" /><text x="{pad_x:.0}" y="{text_y:.0}" fill="#FFFFFF" font-family="monospace" font-size="{font_size:.0}" font-weight="600">TC {tc} | F {frame:05}</text><text x="{rx:.0}" y="{text_y:.0}" text-anchor="end" fill="#FDE047" font-family="monospace" font-size="{font_size:.0}" font-weight="600">{safe_shot}</text></g>"##,
        rx = (width as f32) - pad_x
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use fframes::{AVPixelFormat, YuvMatrix};

    #[test]
    fn delivery_presets_enforce_bt709_closed_gop_and_48khz() {
        let h264 = encoder_options_for_codec(DeliveryCodec::H264High, 30);
        assert_eq!(h264.color_matrix, YuvMatrix::Bt709);
        assert_eq!(h264.gop_size, 60);

        let h264_vt = encoder_options_for_codec(DeliveryCodec::H264VideoToolbox, 30);
        assert_eq!(h264_vt.preferred_encoder, Some("h264_videotoolbox"));
        assert_eq!(h264_vt.color_matrix, YuvMatrix::Bt709);
        assert_eq!(h264_vt.gop_size, 60);
        assert_eq!(h264_vt.bitrate, Some(12_000_000));

        let hevc = encoder_options_for_codec(DeliveryCodec::H265Main10, 24);
        assert_eq!(hevc.pixel_format, AVPixelFormat::AV_PIX_FMT_YUV420P10LE);
        assert_eq!(hevc.gop_size, 48);
        let hevc_params = hevc.codec_params.expect("hevc codec_params");
        assert!(hevc_params.contains(&("profile", "main10")));
        assert!(
            hevc_params
                .iter()
                .find(|(k, _)| *k == "x265-params")
                .is_some_and(|(_, v)| !v.contains("profile="))
        );

        let av1 = encoder_options_for_codec(DeliveryCodec::Av1, 30);
        assert_eq!(av1.preferred_encoder, Some("libsvtav1"));
        assert_eq!(av1.color_matrix, YuvMatrix::Bt709);

        let pcm = audio_encoder_options_48khz(true);
        assert_eq!(pcm.sample_rate, 48_000);
        assert_eq!(pcm.preferred_encoder, Some("pcm_s24le"));
        let aac = audio_encoder_options_48khz(false);
        assert_eq!(aac.sample_rate, 48_000);
        assert_eq!(aac.bitrate, Some(256_000));

        assert_eq!(format_smpte_timecode(90, 30), "00:00:03:00");
        assert_eq!(format_smpte_timecode(0, 0), "00:00:00:00");
        let svg = render_burn_in_overlay(45, 30, "S02_B04", 1920, 1080);
        assert!(svg.contains("00:00:01:15") && svg.contains("S02_B04"));
    }

    #[test]
    fn render_pass_supports_textless_alias() {
        assert_eq!(RenderPass::parse("textless"), Some(RenderPass::CleanPlate));
        assert!(RenderPass::CleanPlate.includes_background());
        assert!(!RenderPass::CleanPlate.includes_overlays());
    }
}
