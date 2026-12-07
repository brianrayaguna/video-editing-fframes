//! CLI validator, inspector, and OTIO exporter for `DirectorTimeline` IR documents.

use fframes_director::{
    AudioStemSpec, BrandContract, CompileError, CompiledTimeline, DirectorTimeline,
    EpisodeBlueprint, MediaAssetSpec, OtioExportConfig, OtioPathMode, SplitGranularity,
    build_otio_timeline, compile_blueprint_to_ir_with_brand, validate_otio_config,
};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

fn print_usage() {
    eprintln!(
        "Usage:\n  \
         fframes-director validate <director_ir.json>\n  \
         fframes-director inspect <director_ir.json> [--json]\n  \
         fframes-director from-spec <episode_blueprint.json> --out <director_ir.json> [--brand-config <brand.json>] [--repo-root <dir>]\n  \
         fframes-director export-otio <director_ir.json> --out <output.otio> [options]\n\n\
         export-otio options:\n  \
           --split-by act|beat               Cut granularity for video tracks (default: act)\n  \
           --video-master <path>             V1 clean plate or master video path\n  \
           --overlay-alpha <path>            Optional V2 ProRes 4444 alpha overlay path\n  \
           --audio-stem <name>=<path>        Repeatable audio stem (e.g. A1_Voice=vo.wav)\n  \
           --audio-stem-frames <name>=<f>    Optional available frame count for a named audio stem\n  \
           --audio-stem-start <name>=<f>     Optional start frame offset for a named audio stem\n  \
           --audio-stem-duration <name>=<f>  Optional explicit duration for a named audio stem\n  \
           --audio-stem-disabled <name>      Mark a named audio stem disabled in the timeline\n  \
           --emit-transitions                Emit Resolve-compatible SMPTE_Dissolve transitions\n  \
           --dissolve-frames <frames>        Default dissolve length in frames (default: 12)\n  \
           --media-frames <frames>           Exact available frame count for V1 video track\n  \
           --overlay-frames <frames>         Exact available frame count for V2 overlay track\n  \
           --global-start-frame <frames>     Timeline start offset in frames (default: 0)\n  \
           --file-urls                       Emit absolute file:/// URIs instead of relative media/ paths"
    );
}

fn next_arg<'a>(args: &'a [String], idx: &mut usize, flag: &str) -> Result<&'a str, String> {
    *idx += 1;
    args.get(*idx)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn absolutize_if_file_url(path: &str, mode: OtioPathMode) -> String {
    if mode != OtioPathMode::FileUrl || path.starts_with("file://") {
        return path.to_string();
    }
    let p = Path::new(path);
    if p.is_absolute() {
        return path.to_string();
    }
    if let Ok(canon) = fs::canonicalize(p) {
        return canon.to_string_lossy().into_owned();
    }
    match env::current_dir() {
        Ok(cwd) => cwd.join(p).to_string_lossy().into_owned(),
        Err(_) => path.to_string(),
    }
}

fn run_from_spec(raw: &str, opts: &[String]) -> ExitCode {
    let mut out_path: Option<String> = None;
    let mut brand_config: Option<String> = None;
    let mut repo_root: Option<String> = None;
    let mut i = 0;
    while i < opts.len() {
        match opts[i].as_str() {
            "--out" => match next_arg(opts, &mut i, "--out") {
                Ok(v) => out_path = Some(v.to_string()),
                Err(msg) => {
                    eprintln!("error: {msg}");
                    return ExitCode::from(2);
                }
            },
            "--brand-config" => match next_arg(opts, &mut i, "--brand-config") {
                Ok(v) => brand_config = Some(v.to_string()),
                Err(msg) => {
                    eprintln!("error: {msg}");
                    return ExitCode::from(2);
                }
            },
            "--repo-root" => match next_arg(opts, &mut i, "--repo-root") {
                Ok(v) => repo_root = Some(v.to_string()),
                Err(msg) => {
                    eprintln!("error: {msg}");
                    return ExitCode::from(2);
                }
            },
            "--validate" => {}
            other => {
                eprintln!("error: unknown option '{other}'");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let Some(out_path) = out_path else {
        eprintln!("error: --out <director_ir.json> is required");
        return ExitCode::from(2);
    };
    let bp: EpisodeBlueprint = match serde_json::from_str(raw) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("error parsing EpisodeBlueprint JSON: {err}");
            return ExitCode::FAILURE;
        }
    };
    let contract = if let Some(cfg_path) = brand_config {
        match BrandContract::load_from_path(Path::new(&cfg_path)) {
            Ok(c) => Some(c),
            Err(err) => {
                eprintln!("error loading --brand-config: {err}");
                return ExitCode::FAILURE;
            }
        }
    } else if let Some(root) = repo_root {
        match BrandContract::resolve_for_brand(&bp.brand, Path::new(&root)) {
            Ok(c) => c,
            Err(err) => {
                eprintln!("error loading brand contract: {err}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        match env::current_dir()
            .ok()
            .and_then(|cwd| BrandContract::resolve_for_brand(&bp.brand, &cwd).transpose())
        {
            Some(Ok(c)) => Some(c),
            Some(Err(err)) => {
                eprintln!("error loading brand contract: {err}");
                return ExitCode::FAILURE;
            }
            None => None,
        }
    };
    let ir = match compile_blueprint_to_ir_with_brand(&bp, contract.as_ref()) {
        Ok(t) => t,
        Err(err) => {
            eprintln!("blueprint compilation failed: {err}");
            return ExitCode::FAILURE;
        }
    };
    let json = match serde_json::to_string_pretty(&ir) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("failed to serialize DirectorTimeline JSON: {err}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(parent) = Path::new(&out_path).parent()
        && !parent.as_os_str().is_empty()
        && let Err(err) = fs::create_dir_all(parent)
    {
        eprintln!("failed to create directory {}: {err}", parent.display());
        return ExitCode::FAILURE;
    }
    if let Err(err) = fs::write(&out_path, format!("{json}\n")) {
        eprintln!("failed to write {out_path}: {err}");
        return ExitCode::FAILURE;
    }
    let summary = serde_json::json!({
        "status": "PASS",
        "out": out_path,
        "episode_id": ir.episode_id,
        "acts": ir.acts.len(),
        "beats": ir.beats.len(),
    });
    println!("{summary}");
    ExitCode::SUCCESS
}

fn run_export_otio(raw: &str, opts: &[String]) -> ExitCode {
    let timeline: DirectorTimeline = match serde_json::from_str(raw) {
        Ok(tl) => tl,
        Err(err) => {
            eprintln!("error parsing DirectorTimeline JSON: {err}");
            return ExitCode::FAILURE;
        }
    };
    let compiled = match CompiledTimeline::from_timeline(&timeline) {
        Ok(c) => c,
        Err(errs) => {
            let out = serde_json::json!({
                "status": "FAIL",
                "errors": errs,
            });
            eprintln!("{out}");
            return ExitCode::FAILURE;
        }
    };

    let mut out_path: Option<String> = None;
    let mut video_master_path: Option<String> = None;
    let mut overlay_alpha_path: Option<String> = None;
    let mut media_frames: Option<usize> = None;
    let mut overlay_frames: Option<usize> = None;
    let mut audio_stem_frames: BTreeMap<String, usize> = BTreeMap::new();
    let mut audio_stem_starts: BTreeMap<String, usize> = BTreeMap::new();
    let mut audio_stem_durations: BTreeMap<String, usize> = BTreeMap::new();
    let mut audio_stem_disabled: Vec<String> = Vec::new();
    let mut config = OtioExportConfig::default();

    let mut i = 0;
    while i < opts.len() {
        let flag = opts[i].as_str();
        let res: Result<(), String> = match flag {
            "--out" => next_arg(opts, &mut i, flag).map(|v| out_path = Some(v.to_string())),
            "--split-by" => next_arg(opts, &mut i, flag).and_then(|v| match v {
                "act" => {
                    config.split_by = SplitGranularity::Act;
                    Ok(())
                }
                "beat" => {
                    config.split_by = SplitGranularity::Beat;
                    Ok(())
                }
                other => Err(format!("invalid --split-by '{other}', expected 'act' or 'beat'")),
            }),
            "--video-master" => {
                next_arg(opts, &mut i, flag).map(|v| video_master_path = Some(v.to_string()))
            }
            "--overlay-alpha" => {
                next_arg(opts, &mut i, flag).map(|v| overlay_alpha_path = Some(v.to_string()))
            }
            "--audio-stem" => next_arg(opts, &mut i, flag).and_then(|v| {
                let (name, path) = v.split_once('=').ok_or_else(|| {
                    format!("invalid --audio-stem '{v}', expected <TrackName>=<Path>")
                })?;
                if name.is_empty() || path.is_empty() {
                    return Err(format!(
                        "invalid --audio-stem '{v}', track name and path must be non-empty"
                    ));
                }
                config.audio_stems.push(AudioStemSpec::new(name, path));
                Ok(())
            }),
            "--audio-stem-frames" => next_arg(opts, &mut i, flag).and_then(|v| {
                let (name, frames_str) = v.split_once('=').ok_or_else(|| {
                    format!("invalid --audio-stem-frames '{v}', expected <TrackName>=<Frames>")
                })?;
                let frames = frames_str
                    .parse::<usize>()
                    .map_err(|_| format!("invalid frame count in --audio-stem-frames '{v}'"))?;
                audio_stem_frames.insert(name.to_string(), frames);
                Ok(())
            }),
            "--audio-stem-start" => next_arg(opts, &mut i, flag).and_then(|v| {
                let (name, val) = v.split_once('=').ok_or_else(|| {
                    format!("invalid --audio-stem-start '{v}', expected <TrackName>=<Frame>")
                })?;
                let frame = val
                    .parse::<usize>()
                    .map_err(|_| format!("invalid frame offset in --audio-stem-start '{v}'"))?;
                audio_stem_starts.insert(name.to_string(), frame);
                Ok(())
            }),
            "--audio-stem-duration" => next_arg(opts, &mut i, flag).and_then(|v| {
                let (name, val) = v.split_once('=').ok_or_else(|| {
                    format!("invalid --audio-stem-duration '{v}', expected <TrackName>=<Frames>")
                })?;
                let dur = val
                    .parse::<usize>()
                    .map_err(|_| format!("invalid duration in --audio-stem-duration '{v}'"))?;
                audio_stem_durations.insert(name.to_string(), dur);
                Ok(())
            }),
            "--audio-stem-disabled" => next_arg(opts, &mut i, flag).map(|v| {
                audio_stem_disabled.push(v.to_string());
            }),
            "--emit-transitions" => {
                config.emit_transitions = true;
                Ok(())
            }
            "--dissolve-frames" => next_arg(opts, &mut i, flag).and_then(|v| {
                let n = v
                    .parse::<i64>()
                    .map_err(|_| format!("invalid --dissolve-frames '{v}'"))?;
                if n < 0 {
                    return Err(format!("--dissolve-frames must be >= 0 (got {n})"));
                }
                config.default_dissolve_frames = n;
                Ok(())
            }),
            "--media-frames" => next_arg(opts, &mut i, flag).and_then(|v| {
                v.parse::<usize>()
                    .map(|n| media_frames = Some(n))
                    .map_err(|_| format!("invalid --media-frames '{v}'"))
            }),
            "--overlay-frames" => next_arg(opts, &mut i, flag).and_then(|v| {
                v.parse::<usize>()
                    .map(|n| overlay_frames = Some(n))
                    .map_err(|_| format!("invalid --overlay-frames '{v}'"))
            }),
            "--global-start-frame" => next_arg(opts, &mut i, flag).and_then(|v| {
                v.parse::<i64>()
                    .map(|n| config.global_start_frame = n)
                    .map_err(|_| format!("invalid --global-start-frame '{v}'"))
            }),
            "--file-urls" => {
                config.path_mode = OtioPathMode::FileUrl;
                Ok(())
            }
            other => Err(format!("unknown option '{other}'")),
        };

        if let Err(msg) = res {
            eprintln!("error: {msg}");
            print_usage();
            return ExitCode::from(2);
        }
        i += 1;
    }

    let Some(out_path) = out_path else {
        eprintln!("error: --out <output.otio> is required");
        print_usage();
        return ExitCode::from(2);
    };

    if let Some(path) = video_master_path {
        config.video_master = Some(MediaAssetSpec {
            path: absolutize_if_file_url(&path, config.path_mode),
            available_frames: media_frames,
            name: None,
        });
    }
    if let Some(path) = overlay_alpha_path {
        config.overlay_alpha = Some(MediaAssetSpec {
            path: absolutize_if_file_url(&path, config.path_mode),
            available_frames: overlay_frames.or(media_frames),
            name: None,
        });
    }
    let declared_stems: std::collections::HashSet<&str> = config
        .audio_stems
        .iter()
        .map(|s| s.track_name.as_str())
        .collect();
    for name in audio_stem_frames
        .keys()
        .chain(audio_stem_starts.keys())
        .chain(audio_stem_durations.keys())
        .chain(audio_stem_disabled.iter())
    {
        if !declared_stems.contains(name.as_str()) {
            eprintln!("error: audio stem option references undeclared stem '{name}'");
            return ExitCode::from(2);
        }
    }
    for stem in &mut config.audio_stems {
        stem.path = absolutize_if_file_url(&stem.path, config.path_mode);
        if let Some(&frames) = audio_stem_frames.get(&stem.track_name) {
            stem.available_frames = Some(frames);
        }
        if let Some(&start_f) = audio_stem_starts.get(&stem.track_name) {
            stem.start_frame = start_f;
        }
        if let Some(&dur_f) = audio_stem_durations.get(&stem.track_name) {
            stem.duration_frames = Some(dur_f);
        }
        if audio_stem_disabled.iter().any(|n| n == &stem.track_name) {
            stem.enabled = false;
        }
    }

    if let Err(err) = validate_otio_config(&compiled, &config) {
        eprintln!("error: {err}");
        return ExitCode::FAILURE;
    }

    let otio = build_otio_timeline(&compiled, &timeline, &config);
    let json = match serde_json::to_string_pretty(&otio) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("failed to serialize OTIO JSON: {err}");
            return ExitCode::FAILURE;
        }
    };

    if let Some(parent) = Path::new(&out_path).parent()
        && !parent.as_os_str().is_empty()
        && let Err(err) = fs::create_dir_all(parent)
    {
        eprintln!("failed to create directory {}: {err}", parent.display());
        return ExitCode::FAILURE;
    }

    if let Err(err) = fs::write(&out_path, format!("{json}\n")) {
        eprintln!("failed to write {out_path}: {err}");
        return ExitCode::FAILURE;
    }

    let summary = serde_json::json!({
        "status": "OK",
        "out": out_path,
        "episode_id": compiled.episode_id,
        "fps": compiled.fps,
        "total_frames": compiled.total_frames(),
        "tracks": otio.tracks.children.len(),
        "split_by": config.split_by,
        "path_mode": config.path_mode,
    });
    println!("{summary}");
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        print_usage();
        return ExitCode::from(2);
    }

    let cmd = args[0].as_str();
    let path = &args[1];
    let raw = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("error reading {path}: {err}");
            return ExitCode::from(2);
        }
    };

    match cmd {
        "validate" => match CompiledTimeline::from_json_str(&raw) {
            Ok(compiled) => {
                let out = serde_json::json!({
                    "status": "PASS",
                    "episode_id": compiled.episode_id,
                    "total_frames": compiled.total_frames(),
                    "acts": compiled.act_windows().len(),
                    "beats": compiled.beat_windows().len(),
                    "errors": [],
                });
                println!("{out}");
                ExitCode::SUCCESS
            }
            Err(CompileError::Json(err)) => {
                let out = serde_json::json!({
                    "status": "FAIL",
                    "errors": [{ "kind": "json_parse", "detail": err.to_string() }],
                });
                println!("{out}");
                ExitCode::FAILURE
            }
            Err(CompileError::Validation(errs)) => {
                let out = serde_json::json!({
                    "status": "FAIL",
                    "errors": errs,
                });
                println!("{out}");
                ExitCode::FAILURE
            }
        },
        "inspect" => match CompiledTimeline::from_json_str(&raw) {
            Ok(compiled) => {
                let json_out = args.iter().any(|a| a == "--json");
                if json_out {
                    match serde_json::to_string_pretty(&compiled) {
                        Ok(s) => println!("{s}"),
                        Err(err) => {
                            eprintln!("serialization error: {err}");
                            return ExitCode::FAILURE;
                        }
                    }
                } else {
                    println!(
                        "{} ({}, {}x{} @ {} fps, {} frames)",
                        compiled.episode_id,
                        compiled.brand,
                        compiled.width,
                        compiled.height,
                        compiled.fps,
                        compiled.total_frames()
                    );
                    for act in compiled.act_windows() {
                        println!(
                            "  ACT {:<24} [{}..{}) ({}f) world={} out={}",
                            act.id,
                            act.start_frame,
                            act.end_frame,
                            act.duration_frames(),
                            act.world,
                            act.transition_out
                        );
                    }
                    for beat in compiled.beat_windows() {
                        println!(
                            "  BEAT {:<23} act={} [{}..{}) regime={} lead={}f prelap={}f frozen={}",
                            beat.id,
                            beat.act_id,
                            beat.start_frame,
                            beat.end_frame,
                            beat.camera_regime,
                            beat.visual_anticipation_lead_f,
                            beat.audio_prelap_f,
                            beat.frozen
                        );
                    }
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("{err}");
                ExitCode::FAILURE
            }
        },
        "from-spec" => run_from_spec(&raw, &args[2..]),
        "export-otio" => run_export_otio(&raw, &args[2..]),
        _ => {
            print_usage();
            ExitCode::from(2)
        }
    }
}
