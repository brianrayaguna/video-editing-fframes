//! CLI validator and inspector for `DirectorTimeline` IR documents (zero Rust codegen).

use fframes_director::{CompileError, CompiledTimeline};
use std::env;
use std::fs;
use std::process::ExitCode;

fn print_usage() {
    eprintln!("Usage:\n  fframes-director validate <director_ir.json>\n  fframes-director inspect <director_ir.json> [--json]");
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
        _ => {
            print_usage();
            ExitCode::from(2)
        }
    }
}
