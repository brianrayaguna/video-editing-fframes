#!/usr/bin/env python3
"""Parallel DAG orchestrator for the uniform declarative Studio pipeline.

Coordinates one uniform multi-stage DAG parameterized exclusively by `BrandGuardrails`:
  Stage 0 (optional, non-blocking): visual_ledger.py check (when active Brand enables Visual Ledger)
  Stage 1 (parallel):               fframes-director from-spec || voice_align.py (when words JSON supplied)
  Stage 2:                          fframes-director validate <director_ir.json>
  Stage 3:                          Episode/example trace export (FFRAMES_TRACE_OUT env) + contact strip
  Stage 4 (parallel):               studio_qc.py --brand <id> (when mp4 supplied) || rights_audit.py (when rights manifest supplied)
  Stage 5:                          critic_loop.py --brand <id> (freezes passing beats, routes F_* faults, keeps ledger advisories non-blocking)
  Stage 6 (optional):               resolve_handoff.py (DaVinci Resolve OTIO handoff bundle)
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
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.brand import BrandGuardrails, resolve_brand, validate_blueprint_format

STUDIO_PIPELINE_DIR = REPO_ROOT / "studio" / "pipeline"


def _infer_package_name(target_dir: Path, default: str = "fframes-studio-kit") -> str:
    manifest = target_dir / "Cargo.toml"
    if manifest.is_file():
        for line in manifest.read_text(encoding="utf-8").splitlines():
            s = line.strip()
            if s.startswith("name") and "=" in s:
                val = s.split("=", 1)[1].strip().strip('"').strip("'")
                if val:
                    return val
    return default


def _director_cmd(repo_root: Path, *args: str) -> list[str]:
    """Use prebuilt `fframes-director` binary when present to avoid repeated `cargo run` startup cost."""
    for profile in ("release", "debug"):
        candidate = repo_root / "target" / profile / "fframes-director"
        if candidate.is_file() and os.access(candidate, os.X_OK):
            return [str(candidate), *args]
    return ["cargo", "run", "--quiet", "-p", "fframes-director", "--", *args]


def _try_load_json_dict(path: Path | None) -> dict | None:
    if path is None or not path.is_file():
        return None
    try:
        parsed = json.loads(path.read_text(encoding="utf-8"))
        return parsed if isinstance(parsed, dict) else None
    except (OSError, json.JSONDecodeError):
        return None


def build_dag_plan(
    target_dir: Path,
    spec_path: Path,
    out_dir: Path,
    *,
    mode: str = "episode",
    example_name: str | None = None,
    words_json: Path | None = None,
    mp4_path: Path | None = None,
    allow_no_audio: bool = False,
    brand: BrandGuardrails | str | None = None,
    prev_report: Path | None = None,
    vlm_backend: str = "none",
    vlm_cmd: str | None = None,
    rights_manifest: Path | None = None,
    run_studio_qc: bool = True,
    audio_profile: str | None = None,
    run_resolve_handoff: bool = False,
    repo_root: Path = REPO_ROOT,
) -> list[list[dict]]:
    """Construct the uniform multi-stage parallel DAG execution plan from declarative BrandGuardrails."""
    spec_doc = None if isinstance(brand, BrandGuardrails) else _try_load_json_dict(spec_path)
    guardrails = resolve_brand(brand, document=spec_doc, repo_root=repo_root)

    ledger_report = out_dir / "visual_ledger_report.json"
    ir_path = out_dir / "director_ir.json"
    spec_report = out_dir / "spec_report.json"
    director_report = out_dir / "director_validate.json"
    trace_path = out_dir / "scene_trace.jsonl"
    strip_path = out_dir / "strip.png"
    studio_qc_report = out_dir / "studio_qc.json"
    telemetry_report = out_dir / "telemetry_gate.json"
    asset_gate_report = out_dir / "asset_gate.json"
    rights_report = out_dir / "rights_audit.json"
    voice_qc_path = out_dir / "voice_qc.json"
    captions_path = out_dir / "captions.json"
    anchors_path = out_dir / "keyword_anchors.json"
    critic_report = out_dir / "critic_report.json"

    stages: list[list[dict]] = []

    # Stage 0 (optional, non-blocking): Visual Ledger soft variety check
    run_ledger = guardrails.variety.ledger_enabled and spec_path is not None
    if run_ledger:
        stages.append([
            {
                "name": "visual_ledger_check",
                "cmd": [
                    sys.executable,
                    str(STUDIO_PIPELINE_DIR / "visual_ledger.py"),
                    "check",
                    "--blueprint",
                    str(spec_path),
                    "--brand",
                    guardrails.brand_id,
                    "--repo-root",
                    str(repo_root),
                    "--out",
                    str(ledger_report),
                ],
                "env": {},
                "capture_json": None,
                "expect_json": str(ledger_report),
                "allow_nonzero": False,
                "non_blocking": True,
            }
        ])

    # Stage 1 (parallel): Episode Blueprint -> IR emit || Asset gate || Voice alignment
    stage1: list[dict] = [
        {
            "name": "compile_blueprint",
            "cmd": _director_cmd(
                REPO_ROOT,
                "from-spec",
                str(spec_path),
                "--repo-root",
                str(repo_root),
                "--out",
                str(ir_path),
            ),
            "env": {},
            "capture_json": str(spec_report),
            "allow_nonzero": False,
        }
    ]
    if guardrails.directing.has_asset_checks():
        stage1.append({
            "name": "asset_gate",
            "cmd": [
                sys.executable,
                str(STUDIO_PIPELINE_DIR / "asset_gate.py"),
                "--blueprint",
                str(spec_path),
                "--target-dir",
                str(target_dir),
                "--brand",
                guardrails.brand_id,
                "--repo-root",
                str(repo_root),
                "--json-out",
                str(asset_gate_report),
            ],
            "env": {},
            "capture_json": None,
            "expect_json": str(asset_gate_report),
            "allow_nonzero": False,
        })
    if words_json is not None:
        stage1.append({
            "name": "voice_align",
            "cmd": [
                sys.executable,
                str(STUDIO_PIPELINE_DIR / "voice_align.py"),
                "--words-json",
                str(words_json),
                "--brand",
                guardrails.brand_id,
                "--repo-root",
                str(repo_root),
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
            "allow_nonzero": True,
        })
    stages.append(stage1)

    # Stage 2: Rust fframes-director IR validation
    stages.append([
        {
            "name": "director_validate",
            "cmd": _director_cmd(REPO_ROOT, "validate", str(ir_path)),
            "env": {},
            "capture_json": str(director_report),
            "allow_nonzero": False,
        }
    ])

    # Stage 3: Deterministic trace export (via env, never nonexistent --trace CLI flag) + strip
    if mode == "example":
        ex_name = example_name or "visual_audit"
        pkg_name = _infer_package_name(target_dir)
        render_cmd = [
            "cargo",
            "run",
            "--release",
            "-p",
            pkg_name,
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

    stages.append([
        {
            "name": "render_trace_and_strip",
            "cmd": render_cmd,
            "env": {
                "FFRAMES_TRACE_OUT": str(trace_path),
            },
            "capture_json": None,
            "allow_nonzero": False,
        }
    ])

    # Stage 4 (parallel): Studio QC || Telemetry gate || Rights audit
    stage4: list[dict] = []
    include_studio_qc = run_studio_qc and mp4_path is not None
    include_telemetry_gate = mp4_path is not None and guardrails.telemetry.has_motion_corridors()
    if include_studio_qc:
        sqc_cmd = [
            sys.executable,
            str(STUDIO_PIPELINE_DIR / "studio_qc.py"),
            str(mp4_path),
            "--brand",
            guardrails.brand_id,
            "--repo-root",
            str(repo_root),
            "--json-out",
            str(studio_qc_report),
        ]
        if audio_profile is not None:
            sqc_cmd.extend(["--audio-profile", audio_profile])
        if allow_no_audio:
            sqc_cmd.append("--allow-no-audio")
        stage4.append({
            "name": "studio_qc",
            "cmd": sqc_cmd,
            "env": {},
            "capture_json": None,
            "expect_json": str(studio_qc_report),
            "allow_nonzero": True,
        })
    if include_telemetry_gate:
        stage4.append({
            "name": "telemetry_gate",
            "cmd": [
                sys.executable,
                str(STUDIO_PIPELINE_DIR / "telemetry_gate.py"),
                str(mp4_path),
                "--brand",
                guardrails.brand_id,
                "--repo-root",
                str(repo_root),
                "--json-out",
                str(telemetry_report),
            ],
            "env": {},
            "capture_json": None,
            "expect_json": str(telemetry_report),
            "allow_nonzero": True,
        })
    if rights_manifest is not None:
        stage4.append({
            "name": "rights_audit",
            "cmd": [
                sys.executable,
                str(STUDIO_PIPELINE_DIR / "rights_audit.py"),
                str(rights_manifest),
                "--json-out",
                str(rights_report),
            ],
            "env": {},
            "capture_json": None,
            "expect_json": str(rights_report),
            "allow_nonzero": True,
        })
    if stage4:
        stages.append(stage4)

    # Stage 5: Dual-track fault-routing Critic
    critic_cmd = [
        sys.executable,
        str(STUDIO_PIPELINE_DIR / "critic_loop.py"),
        "--ir",
        str(ir_path),
        "--brand",
        guardrails.brand_id,
        "--repo-root",
        str(repo_root),
        "--spec-report",
        str(spec_report),
        "--director-report",
        str(director_report),
        "--strip",
        str(strip_path),
        "--trace-index-base",
        "1",
        "--out",
        str(critic_report),
    ]
    if run_ledger:
        critic_cmd.extend(["--ledger-report", str(ledger_report)])
    if include_studio_qc:
        critic_cmd.extend(["--studio-qc", str(studio_qc_report)])
    if include_telemetry_gate:
        critic_cmd.extend(["--telemetry-report", str(telemetry_report)])
    if rights_manifest is not None:
        critic_cmd.extend(["--rights-audit", str(rights_report)])
    if words_json is not None:
        critic_cmd.extend(["--voice-qc", str(voice_qc_path)])
    if prev_report is not None:
        critic_cmd.extend(["--prev-report", str(prev_report)])
    if vlm_backend != "none":
        critic_cmd.extend(["--vlm-backend", vlm_backend])
        if vlm_cmd:
            critic_cmd.extend(["--vlm-cmd", vlm_cmd])

    stages.append([
        {
            "name": "critic_loop",
            "cmd": critic_cmd,
            "env": {},
            "capture_json": None,
            "expect_json": str(critic_report),
            "allow_nonzero": True,
        }
    ])

    # Optional Stage 6: DaVinci Resolve OTIO handoff
    if run_resolve_handoff:
        handoff_cmd = [
            sys.executable,
            str(STUDIO_PIPELINE_DIR / "resolve_handoff.py"),
            "--ir",
            str(ir_path),
            "--out-dir",
            str(out_dir / "resolve_handoff"),
            "--json",
        ]
        if mp4_path is not None:
            handoff_cmd.extend(["--video-master", str(mp4_path)])
        stages.append([
            {
                "name": "resolve_handoff",
                "cmd": handoff_cmd,
                "env": {},
                "capture_json": None,
                "allow_nonzero": False,
            }
        ])

    return stages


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
        "non_blocking": bool(node.get("non_blocking", False)),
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
    allow_no_audio: bool = False,
    dry_run: bool = False,
    brand: BrandGuardrails | str | None = None,
    prev_report: Path | None = None,
    vlm_backend: str = "none",
    vlm_cmd: str | None = None,
    rights_manifest: Path | None = None,
    run_studio_qc: bool = True,
    audio_profile: str | None = None,
    run_resolve_handoff: bool = False,
    repo_root: Path = REPO_ROOT,
) -> dict:
    out_dir.mkdir(parents=True, exist_ok=True)
    if not dry_run:
        for stale in (
            "visual_ledger_report.json",
            "spec_report.json",
            "asset_gate.json",
            "director_validate.json",
            "studio_qc.json",
            "telemetry_gate.json",
            "rights_audit.json",
            "voice_qc.json",
            "critic_report.json",
        ):
            p = out_dir / stale
            if p.exists():
                p.unlink()
    spec_doc = _try_load_json_dict(spec_path)
    guardrails = resolve_brand(brand, document=spec_doc, repo_root=repo_root)
    if not dry_run and spec_doc is not None:
        format_errors = validate_blueprint_format(spec_doc, guardrails)
        if format_errors:
            summary = {
                "status": "FAIL",
                "brand": guardrails.brand_id,
                "mode": mode,
                "target_dir": str(target_dir),
                "spec_path": str(spec_path),
                "out_dir": str(out_dir),
                "format_errors": format_errors,
                "stages": [],
            }
            (out_dir / "pipeline_summary.json").write_text(
                json.dumps(summary, indent=2, ensure_ascii=False) + "\n",
                encoding="utf-8",
            )
            return summary

    plan = build_dag_plan(
        target_dir=target_dir,
        spec_path=spec_path,
        out_dir=out_dir,
        mode=mode,
        example_name=example_name,
        words_json=words_json,
        mp4_path=mp4_path,
        allow_no_audio=allow_no_audio,
        brand=guardrails,
        prev_report=prev_report,
        vlm_backend=vlm_backend,
        vlm_cmd=vlm_cmd,
        rights_manifest=rights_manifest,
        run_studio_qc=run_studio_qc,
        audio_profile=audio_profile,
        run_resolve_handoff=run_resolve_handoff,
        repo_root=repo_root,
    )

    if dry_run:
        summary = {
            "status": "DRY_RUN",
            "brand": guardrails.brand_id,
            "mode": mode,
            "target_dir": str(target_dir),
            "spec_path": str(spec_path),
            "out_dir": str(out_dir),
            "stages": [
                [{k: v for k, v in n.items() if k in ("name", "cmd", "env", "non_blocking")} for n in stage]
                for stage in plan
            ],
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
        if any(not r["ok"] and not n.get("non_blocking", False) for n, r in zip(stage, results)):
            aborted = True
            break

    critic_file = out_dir / "critic_report.json"
    critic_status = None
    if critic_file.exists():
        critic_status = json.loads(critic_file.read_text(encoding="utf-8")).get("status")

    final_status = "FAIL" if aborted else (critic_status or "PASS")
    summary = {
        "status": final_status,
        "brand": guardrails.brand_id,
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


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Run uniform declarative Studio directing & verification DAG.")
    parser.add_argument("--target-dir", type=Path, required=True, help="Episode crate or kit directory")
    parser.add_argument("--spec", type=Path, required=True, help="Path to episode_blueprint.json")
    parser.add_argument("--out-dir", type=Path, required=True, help="Directory for pipeline artifacts")
    parser.add_argument("--mode", choices=("episode", "example"), default="episode")
    parser.add_argument("--example-name", type=str, default=None)
    parser.add_argument("--words-json", type=Path, default=None)
    parser.add_argument("--mp4", type=Path, default=None)
    parser.add_argument("--brand", type=str, default=None, help="Brand ID override (defaults to blueprint.brand or studio-default)")
    parser.add_argument("--repo-root", type=Path, default=REPO_ROOT, help="Repository root containing brands/")
    parser.add_argument("--prev-report", type=Path, default=None)
    parser.add_argument("--vlm-backend", choices=("none", "cmd"), default="none")
    parser.add_argument("--vlm-cmd", type=str, default=None)
    parser.add_argument("--rights-manifest", type=Path, default=None)
    parser.add_argument("--studio-qc", dest="studio_qc", action="store_true", default=True)
    parser.add_argument("--skip-studio-qc", dest="studio_qc", action="store_false")
    parser.add_argument("--audio-profile", type=str, default=None)
    parser.add_argument("--resolve-handoff", action="store_true")
    parser.add_argument("--allow-no-audio", action="store_true")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)

    summary = run_pipeline(
        target_dir=args.target_dir,
        spec_path=args.spec,
        out_dir=args.out_dir,
        mode=args.mode,
        example_name=args.example_name,
        words_json=args.words_json,
        mp4_path=args.mp4,
        allow_no_audio=args.allow_no_audio,
        dry_run=args.dry_run,
        brand=args.brand,
        prev_report=args.prev_report,
        vlm_backend=args.vlm_backend,
        vlm_cmd=args.vlm_cmd,
        rights_manifest=args.rights_manifest,
        run_studio_qc=args.studio_qc,
        audio_profile=args.audio_profile,
        run_resolve_handoff=args.resolve_handoff,
        repo_root=args.repo_root,
    )
    print(json.dumps(summary, indent=2, ensure_ascii=False))
    return 0 if summary["status"] in ("PASS", "DRY_RUN") else 1


if __name__ == "__main__":
    sys.exit(main())
