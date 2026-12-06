#!/usr/bin/env python3
"""Dual-track Multimodal Critic & Surgical Fault-Routing Loop (Auto-Director + EditDuet + Crayotter).

Evaluates deterministic scene traces, linter output, ground-truth mp4 telemetry, voice QA, and
optional SlowFast VLM keyframe inspection to freeze passing beats and route failing beats to one
dominant typed repair signal (`F_retrieval | F_script | F_layout | F_timing`) with a strict
iteration bound (`max_iterations = 3`).
"""

from __future__ import annotations

import abc
import argparse
import json
import shlex
import subprocess
import sys
import tempfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.brand_profile import (
    GEOVERUM_EXTRA_RULE_TO_FAULT,
    STUDIO_BASE_RULE_TO_FAULT,
    load_brand_profile,
)

FAULT_PRIORITY: dict[str, int] = {
    "F_retrieval": 0,
    "F_script": 1,
    "F_layout": 2,
    "F_timing": 3,
}

RULE_TO_FAULT: dict[str, str] = {
    **STUDIO_BASE_RULE_TO_FAULT,
    **GEOVERUM_EXTRA_RULE_TO_FAULT,
}

SUGGESTED_SCOPE: dict[str, str] = {
    "F_retrieval": "asset_index_or_map_extent",
    "F_script": "beat_narration_or_value_shift",
    "F_layout": "beat_typography_and_safe_zone",
    "F_timing": "camera_rig_easing_or_av_prelap",
}


class VisionCriticBackend(abc.ABC):
    """Abstract multimodal vision critic interface for optional SlowFast keyframe/strip review."""

    @abc.abstractmethod
    def inspect_keyframes(self, ir: dict, strip_path: Path | None) -> list[dict]:
        """Return structured findings `{rule, beat_id?, frame?, detail}` from visual review."""


class NoopVisionBackend(VisionCriticBackend):
    """Default zero-cost deterministic backend (relying on pixel/audio/trace telemetry)."""

    def inspect_keyframes(self, ir: dict, strip_path: Path | None) -> list[dict]:
        return []


class CommandVisionBackend(VisionCriticBackend):
    """Opt-in external VLM CLI backend (`{ir_file}` and `{strip}` command template placeholders)."""

    def __init__(self, cmd_template: str) -> None:
        self.cmd_template = cmd_template

    def inspect_keyframes(self, ir: dict, strip_path: Path | None) -> list[dict]:
        if strip_path is None or not strip_path.exists():
            return []
        with tempfile.NamedTemporaryFile(suffix=".json", mode="w", encoding="utf-8", delete=False) as tf:
            json.dump(ir, tf)
            ir_file = Path(tf.name)
        try:
            rendered = (
                self.cmd_template
                .replace("{ir_file}", shlex.quote(str(ir_file)))
                .replace("{strip}", shlex.quote(str(strip_path)))
            )
            proc = subprocess.run(shlex.split(rendered), capture_output=True, text=True, check=True)
            payload = json.loads(proc.stdout)
            return payload if isinstance(payload, list) else payload.get("findings", [])
        finally:
            if ir_file.exists():
                ir_file.unlink()


def classify_fault(rule: str, rule_map: dict[str, str] | None = None) -> str:
    table = rule_map if rule_map is not None else RULE_TO_FAULT
    if rule in table:
        return table[rule]
    if rule.startswith("NO_"):
        return "F_layout"
    return "F_timing"


def _beat_spans(ir: dict) -> list[tuple[str, str, int, int, bool]]:
    fps = int(ir.get("fps", 30) or 30)
    spans: list[tuple[str, str, int, int, bool]] = []
    for b in ir.get("beats", []):
        bid = str(b["id"])
        act_id = str(b.get("act_id", ""))
        rng = b.get("range", {})
        st = rng.get("start", {})
        dur = rng.get("duration", {})
        rate = float(st.get("rate", fps) or fps)
        start_f = int(round((float(st.get("value", 0)) / rate) * fps))
        dur_rate = float(dur.get("rate", rate) or rate)
        dur_f = int(round((float(dur.get("value", 0)) / dur_rate) * fps))
        spans.append((bid, act_id, start_f, start_f + max(1, dur_f), bool(b.get("frozen", False))))
    return spans


def _resolve_beat_ids(
    finding: dict,
    spans: list[tuple[str, str, int, int, bool]],
    trace_index_base: int = 0,
    prior_frozen: set[str] | None = None,
) -> list[str]:
    valid_ids = {bid for bid, _, _, _, _ in spans}
    frozen_set = prior_frozen or set()
    explicit = finding.get("beat_id") or finding.get("beat")
    if isinstance(explicit, str) and explicit in valid_ids:
        return [explicit]

    frame = finding.get("frame")
    if frame is not None:
        f_int = max(0, int(frame) - max(0, trace_index_base))
        for bid, _aid, s_f, e_f, _ in spans:
            if s_f <= f_int < e_f:
                return [bid]
        if trace_index_base == 0:
            for bid, _aid, s_f, e_f, _ in spans:
                if s_f <= max(0, f_int - 1) < e_f:
                    return [bid]

    act_ref = explicit if (isinstance(explicit, str) and explicit) else finding.get("act_id")
    if isinstance(act_ref, str) and act_ref:
        act_beats = [
            bid
            for bid, aid, _, _, is_frz in spans
            if aid == act_ref and not is_frz and bid not in frozen_set
        ]
        if act_beats:
            return act_beats
        any_act_beats = [bid for bid, aid, _, _, _ in spans if aid == act_ref]
        if any_act_beats:
            return any_act_beats
    return ["__global__"]


def evaluate_critic(
    ir: dict,
    craft_findings: list[dict],
    lint_findings: list[dict],
    ground_truth_qc: dict | None,
    voice_qc: dict | None,
    prev_report: dict | None = None,
    max_iterations: int = 3,
    vision_findings: list[dict] | None = None,
    spec_findings: list[dict] | None = None,
    trace_index_base: int = 0,
    *,
    brand: str = "geoverum",
    studio_qc: dict | None = None,
    rights_audit: dict | None = None,
    include_advisories: bool = False,
) -> dict:
    profile = load_brand_profile(brand)
    rule_map = profile.rule_to_fault
    spans = _beat_spans(ir)
    prior_frozen = set(prev_report.get("frozen_beats", [])) if isinstance(prev_report, dict) else set()
    for bid, _aid, _, _, is_frz in spans:
        if is_frz:
            prior_frozen.add(bid)

    raw_events: list[dict] = []

    def _emit(finding: dict, rule: str, detail: str, idx_base: int = 0) -> None:
        ftype = classify_fault(rule, rule_map)
        for bid in _resolve_beat_ids(
            finding,
            spans,
            trace_index_base=idx_base,
            prior_frozen=prior_frozen,
        ):
            raw_events.append({
                "beat_id": bid,
                "rule": rule,
                "fault_type": ftype,
                "detail": detail,
            })

    for sf in spec_findings or []:
        rule = str(sf.get("rule", "spec_invalid"))
        _emit(sf, rule, str(sf.get("detail", rule)), 0)

    for f in craft_findings:
        rule = str(f.get("rule", "unknown_craft"))
        _emit(f, rule, str(f.get("detail", rule)), trace_index_base)

    for v in lint_findings:
        rule = str(v.get("rule", "NO_SLOP"))
        detail = f"{v.get('path', '')}:{v.get('line', 0)} {v.get('message', '')}".strip()
        _emit(v, rule, detail, 0)

    if isinstance(ground_truth_qc, dict):
        for hf in ground_truth_qc.get("hard_failures", []):
            metric = str(hf.get("metric", hf.get("rule", "ground_truth")))
            _emit(hf, metric, f"{metric}={hf.get('actual')} (expected {hf.get('expected')})", 0)
        if include_advisories:
            for adv in ground_truth_qc.get("advisories", []):
                metric = str(adv.get("metric", adv.get("rule", "ground_truth_advisory")))
                _emit(adv, metric, f"{metric}={adv.get('actual')} (expected {adv.get('expected')})", 0)

    if isinstance(voice_qc, dict):
        for vf in voice_qc.get("findings", []):
            rule = str(vf.get("rule", "voice_qc"))
            _emit(vf, rule, str(vf.get("detail", rule)), 0)

    if isinstance(studio_qc, dict):
        for sf in studio_qc.get("hard_failures", []):
            rule = str(sf.get("rule", "studio_qc"))
            _emit(sf, rule, str(sf.get("detail", rule)), 0)
        if include_advisories:
            for adv in studio_qc.get("advisories", []):
                rule = str(adv.get("rule", "studio_qc_advisory"))
                _emit(adv, rule, str(adv.get("detail", rule)), 0)

    if isinstance(rights_audit, dict):
        for rf in rights_audit.get("hard_failures", []):
            rule = str(rf.get("rule", "rights_audit"))
            _emit(rf, rule, str(rf.get("detail", rule)), 0)

    for vis_f in vision_findings or []:
        rule = str(vis_f.get("rule", "vlm_aesthetic_defect"))
        _emit(vis_f, rule, str(vis_f.get("detail", rule)), trace_index_base)

    # Collapse per beat to one single dominant cause (surgical routing)
    by_beat: dict[str, list[dict]] = {}
    for ev in raw_events:
        by_beat.setdefault(ev["beat_id"], []).append(ev)

    has_global_fault = "__global__" in by_beat
    failing_beats = {bid for bid in by_beat if bid != "__global__"}
    frozen_beats: list[str] = []
    if not has_global_fault:
        for bid, _aid, _, _, _ in spans:
            if bid not in failing_beats:
                frozen_beats.append(bid)
        for bid in sorted(prior_frozen):
            if bid not in failing_beats and bid not in frozen_beats:
                frozen_beats.append(bid)

    repair_signals: list[dict] = []
    for bid, events in by_beat.items():
        if bid in frozen_beats:
            continue
        dominant = min(events, key=lambda e: FAULT_PRIORITY.get(e["fault_type"], 99))
        ftype = dominant["fault_type"]
        repair_signals.append({
            "beat_id": bid,
            "fault_type": ftype,
            "primary_rule": dominant["rule"],
            "detail": dominant["detail"],
            "suggested_scope": SUGGESTED_SCOPE[ftype],
            "total_findings_for_beat": len(events),
        })

    prev_iter = int(prev_report.get("iteration", 0)) if isinstance(prev_report, dict) else 0
    if not repair_signals:
        status = "PASS"
        iteration = prev_iter + 1
    elif prev_iter >= max_iterations:
        status = "MAX_ITERATIONS_EXCEEDED"
        iteration = prev_iter
    else:
        status = "REPAIR_REQUIRED"
        iteration = prev_iter + 1

    return {
        "episode_id": ir.get("episode_id", ""),
        "status": status,
        "iteration": iteration,
        "max_iterations": max_iterations,
        "frozen_beats": frozen_beats,
        "repair_signals": repair_signals,
    }


def _load_optional_json(path: Path | None) -> dict | list | None:
    if path is None or not path.exists():
        return None
    return json.loads(path.read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser(description="Run dual-track fault-routing Critic over episode telemetry.")
    parser.add_argument("--ir", type=Path, required=True, help="Path to director_ir.json")
    parser.add_argument("--spec-report", type=Path, default=None, help="Optional JSON output from validate_spec.py")
    parser.add_argument("--craft-report", type=Path, default=None, help="JSON output from verify_craft.py")
    parser.add_argument("--lint-report", type=Path, default=None, help="JSON output from lint_anti_slop.py --json")
    parser.add_argument("--ground-truth", type=Path, default=None, help="JSON output from analyze_samples.py --gate-mp4")
    parser.add_argument("--studio-qc", type=Path, default=None, help="JSON output from studio_qc.py")
    parser.add_argument("--rights-audit", type=Path, default=None, help="JSON output from rights_audit.py")
    parser.add_argument("--voice-qc", type=Path, default=None, help="JSON output from voice_align.py --out-qc")
    parser.add_argument("--brand", type=str, default="geoverum", help="Brand profile id (or studio-default)")
    parser.add_argument("--include-advisories", action="store_true")
    parser.add_argument("--prev-report", type=Path, default=None, help="Previous critic_report.json for freeze/iteration continuity")
    parser.add_argument("--strip", type=Path, default=None, help="Optional contact sheet strip.png for VLM inspection")
    parser.add_argument("--trace-index-base", type=int, choices=(0, 1), default=1, help="Frame index base in scene_trace.jsonl (default 1)")
    parser.add_argument("--vlm-backend", choices=("none", "cmd"), default="none")
    parser.add_argument("--vlm-cmd", type=str, default=None, help="Command template when --vlm-backend cmd")
    parser.add_argument("--max-iterations", type=int, default=3)
    parser.add_argument("--out", type=Path, default=None, help="Optional path to write critic_report.json")
    args = parser.parse_args()

    ir = json.loads(args.ir.read_text(encoding="utf-8"))
    spec_raw = _load_optional_json(args.spec_report)
    spec_findings = spec_raw.get("findings", []) if isinstance(spec_raw, dict) else (spec_raw or [])
    craft_raw = _load_optional_json(args.craft_report)
    craft_findings = craft_raw.get("findings", []) if isinstance(craft_raw, dict) else (craft_raw or [])
    lint_raw = _load_optional_json(args.lint_report)
    lint_findings = lint_raw.get("violations", []) if isinstance(lint_raw, dict) else (lint_raw or [])
    gt_qc = _load_optional_json(args.ground_truth)
    st_qc = _load_optional_json(args.studio_qc)
    r_audit = _load_optional_json(args.rights_audit)
    voice_qc = _load_optional_json(args.voice_qc)
    prev = _load_optional_json(args.prev_report)

    backend: VisionCriticBackend
    if args.vlm_backend == "cmd" and args.vlm_cmd:
        backend = CommandVisionBackend(args.vlm_cmd)
    else:
        backend = NoopVisionBackend()
    vis_findings = backend.inspect_keyframes(ir, args.strip)

    report = evaluate_critic(
        ir=ir,
        craft_findings=craft_findings,
        lint_findings=lint_findings,
        ground_truth_qc=gt_qc if isinstance(gt_qc, dict) else None,
        voice_qc=voice_qc if isinstance(voice_qc, dict) else None,
        prev_report=prev if isinstance(prev, dict) else None,
        max_iterations=args.max_iterations,
        vision_findings=vis_findings,
        spec_findings=spec_findings,
        trace_index_base=args.trace_index_base,
        brand=args.brand,
        studio_qc=st_qc if isinstance(st_qc, dict) else None,
        rights_audit=r_audit if isinstance(r_audit, dict) else None,
        include_advisories=args.include_advisories,
    )
    rendered = json.dumps(report, indent=2, ensure_ascii=False)
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(rendered + "\n", encoding="utf-8")
    print(rendered)
    return 0 if report["status"] == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
