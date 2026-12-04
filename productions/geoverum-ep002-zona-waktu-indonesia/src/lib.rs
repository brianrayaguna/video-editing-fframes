//! Geoverum Episode 002 — Sejarah Zona Waktu Indonesia: Bali, Jakarta & Kalimantan (1963–1988).
//!
//! 1080×1920 @ 30 FPS (63.50s / 1,905 frames):
//! - Native True-3D Metal `wgpu` PBR Stage (`fframes::three_d` + `Drone3dRig` spring-damper physics)
//! - Natural Earth 1:10m 3D extruded Indonesian islands/provinces with real directional shadows
//! - Physical 3D city clock towers with live rotating 3D hands, 3D flight tubes & meridian walls
//! - Dual-world 9-frame bi-directional 18px white-bar continuity wipes (Tropical Satellite ↔ 1963 Atlas)
//! - 1.3x Indonesian narration + Epidemic Sound score + frame-synced tactile Foley SFX

pub mod audio;
pub mod camera;
pub mod geo_data;
pub mod overlays;
pub mod stage3d;
pub mod subtitles;

use fframes::{AudioMap, Color, Duration, FFramesContext, Frame, Svgr, Video, svgr};
use fframes_geoverum_kit::{
    camera::ease_out_cubic,
    craft::render_full_bleed_archival_page_swipe,
    glow::standard_defs,
    map_layers::{WipeDirection, continuity_wipe_x_dir, render_wipe_divider_dir},
    tokens::{FPS, HEIGHT, WIDTH, timing},
    typography::render_editorial_subtitle,
};
use stage3d::{WorldStyle, render_3d_stage};
use subtitles::SUBTITLE_CUES;

/// 63.50s @ 30 FPS (62.50s 1.3x narration + 1.00s grand closing hold).
pub const TOTAL_FRAMES: usize = 1905;

/// Wipe #1 (Right-to-Left, 9 frames): Sunlit Tropical 3D Satellite -> 1963 Historical Parchment Atlas.
const WIPE_TO_1963_START_F: f64 = 344.0;
/// Transition #2 (Full-Bleed 1080x1920 Archival Page Swipe, 10 frames): 1963 Historical Atlas swipes diagonally off upper-left revealing Sunlit Tropical Satellite!
const PAGE_SWIPE_TO_1988_START_F: f64 = 871.0;
const PAGE_SWIPE_TO_1988_DUR_F: f64 = 10.0;

pub struct ZonaWaktuIndonesiaVideo;

impl Video for ZonaWaktuIndonesiaVideo {
    const FPS: usize = FPS;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::hex("#185264");

    fn duration(&self) -> Duration<'_> {
        Duration::Frames(TOTAL_FRAMES)
    }

    fn audio(&self) -> AudioMap<'_> {
        audio::build_audio_map()
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let f1 = (frame.index + 1) as f64;
        let pose = camera::evaluate_camera(frame.index + 1);
        let cam3d = pose.to_three_d_camera();

        let wipe1_active = f1 >= WIPE_TO_1963_START_F
            && f1 < WIPE_TO_1963_START_F + timing::CONTINUITY_WIPE_FRAMES;
        let page_swipe_active = f1 >= PAGE_SWIPE_TO_1988_START_F
            && f1 < PAGE_SWIPE_TO_1988_START_F + PAGE_SWIPE_TO_1988_DUR_F;
        let pure_1963 = f1 >= WIPE_TO_1963_START_F + timing::CONTINUITY_WIPE_FRAMES
            && f1 < PAGE_SWIPE_TO_1988_START_F;

        let world_layer = if wipe1_active {
            let img_sat = render_3d_stage(f1, &cam3d, WorldStyle::TropicalSatellite);
            let img_hist = render_3d_stage(f1, &cam3d, WorldStyle::Historical1963);
            let wx = continuity_wipe_x_dir(f1, WIPE_TO_1963_START_F, WipeDirection::RightToLeft);
            svgr!(
                <g>
                    <defs>
                        <clipPath id="w1-left"><rect x="0" y="0" width={wx} height={HEIGHT} /></clipPath>
                        <clipPath id="w1-right"><rect x={wx} y="0" width={(WIDTH as f64 - wx).max(0.0)} height={HEIGHT} /></clipPath>
                    </defs>
                    <g clip-path="url(#w1-left)">
                        <image href={img_sat.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />
                    </g>
                    <g clip-path="url(#w1-right)">
                        <image href={img_hist.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />
                    </g>
                    {render_wipe_divider_dir(f1, WIPE_TO_1963_START_F, WipeDirection::RightToLeft)}
                </g>
            )
        } else if page_swipe_active {
            let img_hist = render_3d_stage(f1, &cam3d, WorldStyle::Historical1963);
            let img_sat = render_3d_stage(f1, &cam3d, WorldStyle::TropicalSatellite);
            render_full_bleed_archival_page_swipe(
                f1,
                PAGE_SWIPE_TO_1988_START_F,
                PAGE_SWIPE_TO_1988_DUR_F,
                svgr!(<image href={img_hist.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />),
                svgr!(<image href={img_sat.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />),
            )
        } else {
            let style = if pure_1963 {
                WorldStyle::Historical1963
            } else {
                WorldStyle::TropicalSatellite
            };
            let img = render_3d_stage(f1, &cam3d, style);
            svgr!(<image href={img.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />)
        };

        let (diegetic, _traces, _mechs) = overlays::render_diegetic_overlays_with_trace(
            f1,
            &cam3d,
            pose.roll_rad.to_degrees() as f64,
        );
        let subtitle = render_editorial_subtitle(f1, SUBTITLE_CUES, timing::SUBTITLE_CALIBRATED_Y);

        let fade_in = 1.0 - ease_out_cubic(f1 / 8.0);
        let fade_out = if f1 > (TOTAL_FRAMES as f64 - 14.0) {
            ease_out_cubic((f1 - (TOTAL_FRAMES as f64 - 14.0)) / 14.0)
        } else {
            0.0
        };
        let black_op = fade_in.max(fade_out);

        svgr!(
            <svg viewBox="0 0 1080 1920" width="1080" height="1920" xmlns="http://www.w3.org/2000/svg">
                {standard_defs()}
                {world_layer}
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette-daylight)" />
                {diegetic}
                {subtitle}
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="#000000" opacity={format!("{black_op:.4}")} />
            </svg>
        )
    }
}
