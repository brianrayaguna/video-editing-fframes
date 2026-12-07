//! `cargo run --release -p fframes_native_player --example hello_world`
use std::sync::Arc;

use fframes::{
    AudioMap, Color, Duration, DynamicMediaProvider, FFramesContext, Frame, RawFontData, Svgr,
    Video, svgr,
};

struct HelloWorldVideo {
    slug: &'static str,
}

impl Video for HelloWorldVideo {
    const FPS: usize = 30;
    const WIDTH: usize = 1280;
    const HEIGHT: usize = 720;
    const BACKGROUND_COLOR: Color = Color::hex("#0f172a");

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(4.0)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let pulse = 58.0 + 14.0 * (frame.index as f32 * 0.12).sin();
        svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 720" width="1280" height="720">
                <defs>
                    <linearGradient id="bg" x1="0%" y1="0%" x2="100%" y2="100%">
                        <stop offset="0%" stop-color="#0f172a" />
                        <stop offset="100%" stop-color="#1e293b" />
                    </linearGradient>
                </defs>
                <rect x="0" y="0" width="1280" height="720" fill="url(#bg)" />
                <circle cx="640" cy="270" r={pulse} fill="#38bdf8" opacity="0.85" />
                <text
                    x="640"
                    y="440"
                    text-anchor="middle"
                    font-family="DM Sans"
                    font-size="72"
                    font-weight="500"
                    fill="#f8fafc"
                >
                    {self.slug}
                </text>
            </svg>
        )
    }
}

fn main() {
    let media = DynamicMediaProvider::default().with_font(RawFontData {
        file_name: "DMSans-Medium.ttf".to_owned(),
        data: Arc::new(include_bytes!("../../assets/fonts/DMSans-Medium.ttf").as_slice()),
    });
    let video = HelloWorldVideo {
        slug: "Native player!",
    };

    fframes_native_player::play(
        &video,
        &fframes_native_player::PlayerOptions {
            media: Some(&media),
            title: "hello-world",
            ..Default::default()
        },
    )
    .unwrap();
}
