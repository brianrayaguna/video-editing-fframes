use fframes::{CombinedMediaProvider, MediaDirectory, MediaProvider};
use fframes::three_d::vec3;
use fframes_geoverum_kit::craft::FrameTrace;
use geoverum_ep002_zona_waktu_indonesia::{
    TOTAL_FRAMES, ZonaWaktuIndonesiaVideo, camera, geo_data, overlays,
};
use std::io::Write;
use std::path::{Path, PathBuf};

fn resolve_dir(manifest_rel: &str, workspace_rel: &str) -> PathBuf {
    let from_manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join(manifest_rel);
    if from_manifest.is_dir() {
        from_manifest
    } else {
        PathBuf::from(workspace_rel)
    }
}

fn export_scene_trace(out_path: &str) -> std::process::ExitCode {
    let mut file = match std::fs::File::create(out_path) {
        Ok(f) => std::io::BufWriter::new(f),
        Err(e) => {
            eprintln!("Failed to create trace file {out_path}: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };

    let mut prev_ref_xy: Option<(f64, f64)> = None;
    for f_idx in 0..TOTAL_FRAMES {
        let f1 = (f_idx + 1) as f64;
        let pose = camera::evaluate_camera(f_idx + 1);
        let cam3d = pose.to_three_d_camera();
        let (regime, beat_id) = camera::camera_regime_for_frame(f1);

        // Measure screen-space camera velocity on the live camera's own world target point
        let ref_world = vec3(
            geo_data::DENPASAR_XZ[0] * 0.5,
            0.3,
            geo_data::DENPASAR_XZ[1] * 0.5,
        );
        let cam_vel_px = if let Some(p) = cam3d.project(ref_world, 1080.0, 1920.0) {
            let cur = (f64::from(p.x), f64::from(p.y));
            let v = prev_ref_xy
                .map(|(px, py)| (cur.0 - px).hypot(cur.1 - py))
                .unwrap_or(0.0);
            prev_ref_xy = Some(cur);
            v
        } else {
            0.0
        };

        let (_svg, labels, mut mechanics) = overlays::render_diegetic_overlays_with_trace(
            f1,
            &cam3d,
            pose.roll_rad.to_degrees() as f64,
        );
        if (344.0..353.0).contains(&f1) {
            mechanics.push("continuity_wipe_9f".to_string());
        }
        if (871.0..881.0).contains(&f1) {
            mechanics.push("full_bleed_archival_page_swipe".to_string());
        }

        let trace = FrameTrace {
            frame: f_idx + 1,
            beat_id: beat_id.to_string(),
            camera_regime: regime,
            camera_vel_px: cam_vel_px,
            mechanics,
            labels,
        };
        if let Err(e) = writeln!(file, "{}", trace.to_json_line()) {
            eprintln!("Write error: {e}");
            return std::process::ExitCode::FAILURE;
        }
    }
    eprintln!("Exported {TOTAL_FRAMES} frame traces to {out_path}");
    std::process::ExitCode::SUCCESS
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1] == "--trace" {
        return export_scene_trace(&args[2]);
    }

    let (fonts_dir, _) = MediaDirectory::read_folder_with_report(resolve_dir(
        "../../assets/fonts",
        "assets/fonts",
    ))
    .expect("read shared fonts directory");
    let (ep_dir, _) = MediaDirectory::read_folder_with_report(resolve_dir(
        "media",
        "productions/geoverum-ep002-zona-waktu-indonesia/media",
    ))
    .expect("read ep002 media directory");
    let fonts_media = fonts_dir.process_media_source().expect("load shared fonts");
    let ep_media = ep_dir.process_media_source().expect("load ep002 media");
    let media = CombinedMediaProvider::from([
        &fonts_media as &dyn MediaProvider,
        &ep_media as &dyn MediaProvider,
    ]);
    let video = ZonaWaktuIndonesiaVideo;
    fframes::cli::new(
        &video,
        fframes::RenderOptions {
            media: Some(&media),
            ..Default::default()
        },
    )
    .renderers(fframes_skia_renderer::cli::SkiaRenderers::gpu(
        fframes_skia_renderer::SkiaPipelineConfig::default(),
    ))
    .run()
}
