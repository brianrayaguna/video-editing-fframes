#!/usr/bin/env python3
"""Parallel DAG orchestrator for the studio neuro-symbolic directing and verification pipeline.

Coordinates:
  Stage 1 (parallel): validate_spec.py (emits director_ir.json) || voice_align.py (when words JSON supplied)
  Stage 2:            fframes-director validate <director_ir.json>
  Stage 3:            Episode/example trace export (via FFRAMES_TRACE_OUT env) + contact sheet strip
  Stage 4 (parallel): lint_anti_slop.py || verify_craft.py || analyze_samples.py --gate-mp4 (when mp4 supplied)
  Stage 5:            critic_loop.py (freezes passing beats & emits typed F_* repair signals)
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import os
import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
BRAND_ANALYSIS_DIR = REPO_ROOT / "brands" / "geoverum" / "analysis"
BRAND_TOKENS_DIR = REPO_ROOT / "brands" / "geoverum" / "tokens"
STUDIO_PIPELINE_DIR = REPO_ROOT / "studio" / "pipeline"


def build_dag_plan(
    target_dir: Path,
    spec_path: Path,
    out_dir: Path,
    *,
    mode: str = "episode",
    example_name: str | None = None,
    words_json: Path | None = None,
    mp4_path: Path | None = None,
    preview_dir: Path | None = None,
    allow_no_audio: bool = False,
    tokens_dir: Path = BRAND_TOKENS_DIR,
) -> list[list[dict]]:
    """Construct the 5-stage parallel DAG execution plan."""
    ir_path = out_dir / "director_ir.json"
    trace_path = out_dir / "scene_trace.jsonl"
    strip_path = out_dir / "strip.png"
    lint_report = out_dir / "lint_report.json"
    craft_report = out_dir / "craft_report.json"
    gt_report = out_dir / "ground_truth_qc.json"
    voice_qc_path = out_dir / "voice_qc.json"
    captions_path = out_dir / "captions.json"
    anchors_path = out_dir / "keyword_anchors.json"
    critic_report = out_dir / "critic_report.json"

    # Stage 1: Spec validation + IR emit || Voice alignment (parallel)
    stage1: list[dict] = [
        {
            "name": "validate_spec",
            "cmd": [
                sys.executable,
                str(BRAND_ANALYSIS_DIR / "validate_spec.py"),
                str(spec_path),
                "--tokens-dir",
                str(tokens_dir),
                "--emit-ir",
                str(ir_path),
                "--json",
            ],
            "env": {},
            "capture_json": str(out_dir / "spec_report.json"),
            "allow_nonzero": False,
        }
    ]
    if words_json is not None:
        stage1.append({
            "name": "voice_align",
            "cmd": [
                sys.executable,
                str(STUDIO_PIPELINE_DIR / "voice_align.py"),
                "--words-json",
                str(words_json),
                "--tokens",
                str(tokens_dir),
                "--out-captions",
                str(captions_path),
                "--out-anchors",
                str(anchors_path),
                "--out-qc",
                str(voice_qc_path),
            ],
            "env": {},
            "capture_json": None,
            "expect_json": str(voice_qc_path),
            "allow_nonzero": True,  # critic consumes voice_qc.json (exit 1 valid, exit >=2 or missing JSON fails)
        })

    # Stage 2: Rust fframes-director IR validation
    stage2: list[dict] = [
        {
            "name": "director_validate",
            "cmd": [
                "cargo",
                "run",
                "--quiet",
                "-p",
                "fframes-director",
                "--",
                "validate",
                str(ir_path),
            ],
            "env": {},
            "capture_json": str(out_dir / "director_validate.json"),
            "allow_nonzero": False,
        }
    ]

    # Stage 3: Deterministic trace export (via env, never nonexistent --trace CLI flag) + strip
    if mode == "example":
        ex_name = example_name or "visual_audit"
        render_cmd = [
            "cargo",
            "run",
            "--release",
            "-p",
            "fframes-geoverum-kit",
            "--example",
            ex_name,
            "--features",
            "showcase,three_d",
            "--",
            "strip",
            "-n",
            "10",
            "-o",
            str(strip_path),
        ]
    else:
        render_cmd = [
            "cargo",
            "run",
            "--release",
            "--manifest-path",
            str(target_dir / "Cargo.toml"),
            "--target-dir",
            str(REPO_ROOT / "target"),
            "--",
            "strip",
            "-n",
            "12",
            "-o",
            str(strip_path),
        ]

    stage3: list[dict] = [
        {
            "name": "render_trace_and_strip",
            "cmd": render_cmd,
            "env": {
                "FFRAMES_TRACE_OUT": str(trace_path),
                "GEOVERUM_AUDIT_TRACE": str(trace_path),
            },
            "capture_json": None,
            "allow_nonzero": False,
        }
    ]

    # Stage 4: Static anti-slop lint || Spatio-temporal verify_craft || Ground-truth .mp4 gate (parallel)
    lint_target = (target_dir / "examples" / (example_name or "visual_audit")) if mode == "example" else target_dir
    resolved_preview_dir = preview_dir
    if resolved_preview_dir is None and mode == "episode":
        default_prev = target_dir / "output" / "preview" / "frames"
        if default_prev.is_dir():
            resolved_preview_dir = default_prev

    craft_cmd = [
        sys.executable,
        str(BRAND_ANALYSIS_DIR / "verify_craft.py"),
        "--trace",
        str(trace_path),
        "--spec",
        str(spec_path),
        "--tokens-dir",
        str(tokens_dir),
    ]
    if resolved_preview_dir is not None:
        craft_cmd.extend(["--preview-dir", str(resolved_preview_dir)])

    stage4: list[dict] = [
        {
            "name": "lint_anti_slop",
            "cmd": [
                sys.executable,
                str(BRAND_ANALYSIS_DIR / "lint_anti_slop.py"),
                str(lint_target),
                "--json",
            ],
            "env": {},
            "capture_json": str(lint_report),
            "expect_json": str(lint_report),
            "allow_nonzero": True,  # critic consumes lint_report.json
        },
        {
            "name": "verify_craft",
            "cmd": craft_cmd,
            "env": {},
            "capture_json": str(craft_report),
            "expect_json": str(craft_report),
            "allow_nonzero": True,  # critic consumes craft_report.json
        },
    ]
    if mp4_path is not None:
        gt_cmd = [
            sys.executable,
            str(BRAND_ANALYSIS_DIR / "analyze_samples.py"),
            "--gate-mp4",
            str(mp4_path),
            "--gate-tokens",
            str(tokens_dir),
            "--json-out",
            str(gt_report),
        ]
        if words_json is not None:
            gt_cmd.extend(["--transcript", str(captions_path)])
        if allow_no_audio:
            gt_cmd.append("--allow-no-audio")
        stage4.append({
            "name": "ground_truth_mp4",
            "cmd": gt_cmd,
            "env": {},
            "capture_json": None,
            "expect_json": str(gt_report),
            "allow_nonzero": True,  # critic consumes ground_truth_qc.json
        })

    # Stage 5: Dual-track fault-routing Critic
    critic_cmd = [
        sys.executable,
        str(STUDIO_PIPELINE_DIR / "critic_loop.py"),
        "--ir",
        str(ir_path),
        "--spec-report",
        str(out_dir / "spec_report.json"),
        "--craft-report",
        str(craft_report),
        "--lint-report",
        str(lint_report),
        "--strip",
        str(strip_path),
        "--trace-index-base",
        "1",
        "--out",
        str(critic_report),
    ]
    if mp4_path is not None:
        critic_cmd.extend(["--ground-truth", str(gt_report)])
    if words_json is not None:
        critic_cmd.extend(["--voice-qc", str(voice_qc_path)])

    stage5: list[dict] = [
        {
            "name": "critic_loop",
            "cmd": critic_cmd,
            "env": {},
            "capture_json": None,
            "expect_json": str(critic_report),
            "allow_nonzero": True,
        }
    ]

    return [stage1, stage2, stage3, stage4, stage5]


def _is_valid_json_file(path_str: str) -> bool:
    p = Path(path_str)
    if not p.exists():
        return False
    try:
        json.loads(p.read_text(encoding="utf-8"))
        return True
    except (OSError, json.JSONDecodeError):
        return False


def _run_node(node: dict) -> dict:
    env = os.environ.copy()
    env.update(node.get("env", {}))
    proc = subprocess.run(
        node["cmd"],
        cwd=str(REPO_ROOT),
        env=env,
        capture_output=True,
        text=True,
    )
    cap_path = node.get("capture_json")
    if cap_path and proc.stdout.strip():
        Path(cap_path).write_text(proc.stdout, encoding="utf-8")

    expect_json = node.get("expect_json")
    if node.get("allow_nonzero"):
        # Exit 0 or 1 is valid only when expected structured JSON output is present and parseable
        ok = proc.returncode in (0, 1) and (not expect_json or _is_valid_json_file(expect_json))
    else:
        ok = proc.returncode == 0 and (not expect_json or _is_valid_json_file(expect_json))

    return {
        "name": node["name"],
        "returncode": proc.returncode,
        "ok": ok,
        "stdout_tail": proc.stdout[-500:],
        "stderr_tail": proc.stderr[-500:],
    }


def run_pipeline(
    target_dir: Path,
    spec_path: Path,
    out_dir: Path,
    *,
    mode: str = "episode",
    example_name: str | None = None,
    words_json: Path | None = None,
    mp4_path: Path | None = None,
    preview_dir: Path | None = None,
    allow_no_audio: bool = False,
    dry_run: bool = False,
) -> dict:
    out_dir.mkdir(parents=True, exist_ok=True)
    if not dry_run:
        for stale in (
            "spec_report.json",
            "director_validate.json",
            "lint_report.json",
            "craft_report.json",
            "ground_truth_qc.json",
            "voice_qc.json",
            "critic_report.json",
        ):
            p = out_dir / stale
            if p.exists():
                p.unlink()
    plan = build_dag_plan(
        target_dir=target_dir,
        spec_path=spec_path,
        out_dir=out_dir,
        mode=mode,
        example_name=example_name,
        words_json=words_json,
        mp4_path=mp4_path,
        preview_dir=preview_dir,
        allow_no_audio=allow_no_audio,
    )

    if dry_run:
        summary = {
            "status": "DRY_RUN",
            "mode": mode,
            "target_dir": str(target_dir),
            "spec_path": str(spec_path),
            "out_dir": str(out_dir),
            "stages": [[{k: v for k, v in n.items() if k in ("name", "cmd", "env")} for n in stage] for stage in plan],
        }
        (out_dir / "pipeline_summary.json").write_text(
            json.dumps(summary, indent=2, ensure_ascii=False) + "\n",
            encoding="utf-8",
        )
        return summary

    stage_results: list[list[dict]] = []
    aborted = False
    for stage in plan:
        if len(stage) == 1:
            results = [_run_node(stage[0])]
        else:
            with concurrent.futures.ThreadPoolExecutor(max_workers=len(stage)) as pool:
                futs = [pool.submit(_run_node, node) for node in stage]
                results = [f.result() for f in futs]
        stage_results.append(results)
        if any(not r["ok"] for r in results):
            aborted = True
            break

    critic_file = out_dir / "critic_report.json"
    critic_status = None
    if critic_file.exists():
        critic_status = json.loads(critic_file.read_text(encoding="utf-8")).get("status")

    final_status = "FAIL" if aborted else (critic_status or "PASS")
    summary = {
        "status": final_status,
        "mode": mode,
        "target_dir": str(target_dir),
        "spec_path": str(spec_path),
        "out_dir": str(out_dir),
        "stages": stage_results,
    }
    (out_dir / "pipeline_summary.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    return summary


def main() -> int:
    parser = argparse.ArgumentParser(description="Run parallel studio directing & verification DAG.")
    parser.add_argument("--target-dir", type=Path, required=True, help="Episode crate or kit directory")
    parser.add_argument("--spec", type=Path, required=True, help="Path to episode_spec.json")
    parser.add_argument("--out-dir", type=Path, required=True, help="Directory for pipeline artifacts")
    parser.add_argument("--mode", choices=("episode", "example"), default="episode")
    parser.add_argument("--example-name", type=str, default=None)
    parser.add_argument("--words-json", type=Path, default=None)
    parser.add_argument("--mp4", type=Path, default=None)
    parser.add_argument("--preview-dir", type=Path, default=None)
    parser.add_argument("--allow-no-audio", action="store_true")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()

    summary = run_pipeline(
        target_dir=args.target_dir,
        spec_path=args.spec,
        out_dir=args.out_dir,
        mode=args.mode,
        example_name=args.example_name,
        words_json=args.words_json,
        mp4_path=args.mp4,
        preview_dir=args.preview_dir,
        allow_no_audio=args.allow_no_audio,
        dry_run=args.dry_run,
    )
    print(json.dumps(summary, indent=2, ensure_ascii=False))
    return 0 if summary["status"] in ("PASS", "DRY_RUN") else 1


if __name__ == "__main__":
    sys.exit(main())
