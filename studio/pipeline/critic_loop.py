#!/usr/bin/env python3
"""Dual-track Multimodal Critic & Surgical Fault-Routing Loop (Auto-Director + EditDuet + Crayotter).

Normalizes upstream Studio reports (Director compilation/validation, voice QA, Studio mastering QC,
rights audit, optional VLM keyframe review, and caller-supplied findings) into a single canonical
`Finding` envelope before freezing passing beats and routing failing beats to one dominant typed
repair signal (`F_retrieval > F_script > F_layout > F_timing`) with a strict iteration cap.

Visual Ledger outputs are routed strictly into non-blocking `advisories` and never flip pass/fail
status, mutate `frozen_beats`, or emit hard `F_*` repair signals.
"""

from __future__ import annotations

import abc
import argparse
import json
import shlex
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.brand import (
    STUDIO_BASE_RULE_TO_FAULT,
    BrandGuardrails,
    resolve_brand,
)

FAULT_PRIORITY: dict[str, int] = {
    "F_retrieval": 0,
    "F_script": 1,
    "F_layout": 2,
    "F_timing": 3,
}

RULE_TO_FAULT: dict[str, str] = dict(STUDIO_BASE_RULE_TO_FAULT)

SUGGESTED_SCOPE: dict[str, str] = {
    "F_retrieval": "asset_index_or_map_extent",
    "F_script": "beat_narration_or_value_shift",
    "F_layout": "beat_typography_and_safe_zone",
    "F_timing": "camera_rig_easing_or_av_prelap",
}


@dataclass(frozen=True)
class Finding:
    """Canonical fault finding envelope ingested by the Critic fault router."""

    source: str
    rule: str
    severity: str
    detail: str
    beat_id: str | None = None
    act_id: str | None = None
    frame: int | None = None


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


def _normalize_frame(raw_frame: Any, index_base: int = 0) -> int | None:
    if raw_frame is None:
        return None
    return max(0, int(raw_frame) - max(0, index_base))


def _coerce_opt_str(value: Any) -> str | None:
    if isinstance(value, str) and value.strip():
        return value.strip()
    return None


def _finding_from_mapping(
    raw: dict[str, Any],
    *,
    default_source: str,
    default_rule: str,
    default_severity: str = "high",
    index_base: int = 0,
) -> Finding:
    source = _coerce_opt_str(raw.get("source")) or default_source
    rule = (
        _coerce_opt_str(raw.get("rule"))
        or _coerce_opt_str(raw.get("metric"))
        or _coerce_opt_str(raw.get("kind"))
        or default_rule
    )
    severity = _coerce_opt_str(raw.get("severity")) or default_severity
    raw_detail = raw.get("detail") or raw.get("message")
    if raw_detail:
        detail = str(raw_detail)
    elif "expected" in raw:
        detail = f"{rule}={raw.get('actual')} (expected {raw.get('expected')})"
    else:
        detail = rule
    beat_id = _coerce_opt_str(raw.get("beat_id")) or _coerce_opt_str(raw.get("beat"))
    act_id = _coerce_opt_str(raw.get("act_id"))
    frame = _normalize_frame(raw.get("frame"), index_base=index_base)
    return Finding(
        source=source,
        rule=rule,
        severity=severity,
        detail=detail,
        beat_id=beat_id,
        act_id=act_id,
        frame=frame,
    )


def _normalize_director_items(report: dict | list | None, *, default_source: str) -> list[Finding]:
    if report is None:
        return []
    items: list[Any]
    if isinstance(report, list):
        items = report
    elif isinstance(report, dict):
        if isinstance(report.get("findings"), list):
            items = report["findings"]
        elif isinstance(report.get("errors"), list):
            items = report["errors"]
        else:
            return []
    else:
        return []

    out: list[Finding] = []
    for item in items:
        if isinstance(item, Finding):
            out.append(item)
        elif isinstance(item, str):
            out.append(Finding(source=default_source, rule=item, severity="high", detail=item))
        elif isinstance(item, dict):
            if len(item) == 1 and "rule" not in item and "kind" not in item:
                variant, body = next(iter(item.items()))
                if isinstance(body, dict):
                    out.append(
                        Finding(
                            source=default_source,
                            rule=str(variant),
                            severity="high",
                            detail=str(body.get("detail") or json.dumps(body, sort_keys=True)),
                            beat_id=_coerce_opt_str(body.get("beat_id")),
                            act_id=_coerce_opt_str(body.get("act_id")),
                            frame=_normalize_frame(body.get("frame"), index_base=0),
                        )
                    )
                    continue
            out.append(
                _finding_from_mapping(
                    item,
                    default_source=default_source,
                    default_rule="director_validation_error",
                    default_severity="high",
                    index_base=0,
                )
            )
    return out


def normalize_findings(
    *,
    findings: list[Finding | dict[str, Any]] | None = None,
    spec_report: dict | list | None = None,
    director_report: dict | list | None = None,
    voice_qc: dict | None = None,
    studio_qc: dict | None = None,
    telemetry_report: dict | None = None,
    rights_audit: dict | None = None,
    vision_findings: list[dict[str, Any]] | None = None,
    trace_index_base: int = 0,
    include_advisories: bool = False,
) -> list[Finding]:
    """Normalize heterogeneous Studio reports into a single canonical list of `Finding` objects."""
    normalized: list[Finding] = []

    for item in findings or []:
        if isinstance(item, Finding):
            frame = _normalize_frame(item.frame, index_base=trace_index_base)
            normalized.append(
                Finding(
                    source=item.source,
                    rule=item.rule,
                    severity=item.severity,
                    detail=item.detail,
                    beat_id=item.beat_id,
                    act_id=item.act_id,
                    frame=frame,
                )
            )
        elif isinstance(item, dict):
            normalized.append(
                _finding_from_mapping(
                    item,
                    default_source="finding",
                    default_rule="unknown_finding",
                    default_severity="high",
                    index_base=trace_index_base,
                )
            )

    normalized.extend(_normalize_director_items(spec_report, default_source="director"))
    normalized.extend(_normalize_director_items(director_report, default_source="director"))

    if isinstance(voice_qc, dict):
        for vf in voice_qc.get("findings", []):
            if isinstance(vf, dict):
                normalized.append(
                    _finding_from_mapping(
                        vf,
                        default_source="voice_qc",
                        default_rule="voice_qc",
                        default_severity="high",
                        index_base=0,
                    )
                )

    if isinstance(studio_qc, dict):
        for hf in studio_qc.get("hard_failures", []):
            if isinstance(hf, dict):
                normalized.append(
                    _finding_from_mapping(
                        hf,
                        default_source="studio_qc",
                        default_rule="studio_qc",
                        default_severity="hard",
                        index_base=0,
                    )
                )
        if include_advisories:
            for adv in studio_qc.get("advisories", []):
                if isinstance(adv, dict):
                    normalized.append(
                        _finding_from_mapping(
                            adv,
                            default_source="studio_qc",
                            default_rule="studio_qc_advisory",
                            default_severity="advisory",
                            index_base=0,
                        )
                    )

    if isinstance(telemetry_report, dict):
        for tf in telemetry_report.get("hard_failures", []):
            if isinstance(tf, dict):
                normalized.append(
                    _finding_from_mapping(
                        tf,
                        default_source="telemetry",
                        default_rule="telemetry_gate",
                        default_severity="hard",
                        index_base=0,
                    )
                )
        if include_advisories:
            for adv in telemetry_report.get("advisories", []):
                if isinstance(adv, dict):
                    normalized.append(
                        _finding_from_mapping(
                            adv,
                            default_source="telemetry",
                            default_rule="telemetry_advisory",
                            default_severity="advisory",
                            index_base=0,
                        )
                    )

    if isinstance(rights_audit, dict):
        for rf in rights_audit.get("hard_failures", []):
            if isinstance(rf, dict):
                normalized.append(
                    _finding_from_mapping(
                        rf,
                        default_source="rights_audit",
                        default_rule="rights_audit",
                        default_severity="hard",
                        index_base=0,
                    )
                )

    for vis_f in vision_findings or []:
        if isinstance(vis_f, dict):
            normalized.append(
                _finding_from_mapping(
                    vis_f,
                    default_source="vision",
                    default_rule="vlm_aesthetic_defect",
                    default_severity="high",
                    index_base=trace_index_base,
                )
            )

    return normalized


def _extract_ledger_advisories(ledger_report: dict | None) -> list[dict[str, Any]]:
    """Extract Visual Ledger outputs strictly as non-blocking advisories."""
    if not isinstance(ledger_report, dict):
        return []
    ledger_status = str(ledger_report.get("status", "ADVISORY"))
    rationale = ledger_report.get("rationale")
    advisories: list[dict[str, Any]] = []
    for adv in ledger_report.get("advisories", []):
        if not isinstance(adv, dict):
            continue
        advisories.append({
            "source": "visual_ledger",
            "code": str(adv.get("code", "VISUAL_LEDGER_ADVISORY")),
            "severity": "advisory",
            "status": ledger_status,
            "message": str(adv.get("message") or adv.get("detail") or ""),
            "overlapping_episodes": list(adv.get("overlapping_episodes", [])),
            "rationale": rationale,
        })
    return advisories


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
    finding: Finding,
    spans: list[tuple[str, str, int, int, bool]],
    prior_frozen: set[str] | None = None,
) -> list[str]:
    valid_ids = {bid for bid, _, _, _, _ in spans}
    frozen_set = prior_frozen or set()

    if finding.beat_id and finding.beat_id in valid_ids:
        return [finding.beat_id]

    if finding.frame is not None:
        f_int = max(0, finding.frame)
        for bid, _aid, s_f, e_f, _ in spans:
            if s_f <= f_int < e_f:
                return [bid]
        for bid, _aid, s_f, e_f, _ in spans:
            if s_f <= max(0, f_int - 1) < e_f:
                return [bid]

    act_ref = finding.act_id or finding.beat_id
    if act_ref:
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
    *,
    findings: list[Finding | dict[str, Any]] | None = None,
    spec_report: dict | list | None = None,
    director_report: dict | list | None = None,
    voice_qc: dict | None = None,
    studio_qc: dict | None = None,
    telemetry_report: dict | None = None,
    rights_audit: dict | None = None,
    vision_findings: list[dict[str, Any]] | None = None,
    ledger_report: dict | None = None,
    prev_report: dict | None = None,
    max_iterations: int = 3,
    trace_index_base: int = 0,
    brand: BrandGuardrails | str | None = None,
    repo_root: Path = REPO_ROOT,
    include_advisories: bool = False,
) -> dict:
    guardrails = resolve_brand(brand, document=ir, repo_root=repo_root)
    rule_map = guardrails.rule_to_fault
    spans = _beat_spans(ir)
    prior_frozen = set(prev_report.get("frozen_beats", [])) if isinstance(prev_report, dict) else set()
    for bid, _aid, _, _, is_frz in spans:
        if is_frz:
            prior_frozen.add(bid)

    canonical_findings = normalize_findings(
        findings=findings,
        spec_report=spec_report,
        director_report=director_report,
        voice_qc=voice_qc,
        studio_qc=studio_qc,
        telemetry_report=telemetry_report,
        rights_audit=rights_audit,
        vision_findings=vision_findings,
        trace_index_base=trace_index_base,
        include_advisories=include_advisories,
    )

    raw_events: list[dict[str, Any]] = []
    for finding in canonical_findings:
        ftype = classify_fault(finding.rule, rule_map)
        for bid in _resolve_beat_ids(finding, spans, prior_frozen=prior_frozen):
            raw_events.append({
                "beat_id": bid,
                "source": finding.source,
                "rule": finding.rule,
                "fault_type": ftype,
                "detail": finding.detail,
            })

    # Collapse per beat to one single dominant cause (surgical routing)
    by_beat: dict[str, list[dict[str, Any]]] = {}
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

    repair_signals: list[dict[str, Any]] = []
    for bid, events in by_beat.items():
        if bid in frozen_beats:
            continue
        dominant = min(events, key=lambda e: FAULT_PRIORITY.get(e["fault_type"], 99))
        ftype = dominant["fault_type"]
        repair_signals.append({
            "beat_id": bid,
            "fault_type": ftype,
            "primary_rule": dominant["rule"],
            "source": dominant["source"],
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

    # Visual Ledger outputs stay strictly non-blocking advisories regardless of include_advisories
    advisories = _extract_ledger_advisories(ledger_report)

    return {
        "episode_id": ir.get("episode_id", ""),
        "brand": guardrails.brand_id,
        "status": status,
        "iteration": iteration,
        "max_iterations": max_iterations,
        "frozen_beats": frozen_beats,
        "repair_signals": repair_signals,
        "advisories": advisories,
    }


def _load_optional_json(path: Path | None) -> dict | list | None:
    if path is None or not path.exists():
        return None
    return json.loads(path.read_text(encoding="utf-8"))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Run dual-track fault-routing Critic over Studio pipeline reports.")
    parser.add_argument("--ir", type=Path, required=True, help="Path to director_ir.json")
    parser.add_argument("--spec-report", type=Path, default=None, help="Optional JSON output from fframes-director from-spec")
    parser.add_argument("--director-report", type=Path, default=None, help="Optional JSON output from fframes-director validate")
    parser.add_argument("--findings", type=Path, default=None, help="Optional JSON list/report of canonical findings")
    parser.add_argument("--studio-qc", type=Path, default=None, help="JSON output from studio_qc.py")
    parser.add_argument("--telemetry-report", type=Path, default=None, help="Optional JSON output from analyze_samples.py --gate-mp4")
    parser.add_argument("--rights-audit", type=Path, default=None, help="JSON output from rights_audit.py")
    parser.add_argument("--voice-qc", type=Path, default=None, help="JSON output from voice_align.py --out-qc")
    parser.add_argument("--ledger-report", type=Path, default=None, help="Optional JSON output from visual_ledger.py check (advisory-only)")
    parser.add_argument("--brand", type=str, default=None, help="Brand ID override (defaults to ir.brand or studio-default)")
    parser.add_argument("--repo-root", type=Path, default=REPO_ROOT, help="Repository root containing brands/")
    parser.add_argument("--include-advisories", action="store_true")
    parser.add_argument("--prev-report", type=Path, default=None, help="Previous critic_report.json for freeze/iteration continuity")
    parser.add_argument("--strip", type=Path, default=None, help="Optional contact sheet strip.png for VLM inspection")
    parser.add_argument("--trace-index-base", type=int, choices=(0, 1), default=1, help="Frame index base in scene_trace.jsonl (default 1)")
    parser.add_argument("--vlm-backend", choices=("none", "cmd"), default="none")
    parser.add_argument("--vlm-cmd", type=str, default=None, help="Command template when --vlm-backend cmd")
    parser.add_argument("--max-iterations", type=int, default=3)
    parser.add_argument("--out", type=Path, default=None, help="Optional path to write critic_report.json")
    args = parser.parse_args(argv)

    ir = json.loads(args.ir.read_text(encoding="utf-8"))
    spec_raw = _load_optional_json(args.spec_report)
    director_raw = _load_optional_json(args.director_report)
    findings_raw = _load_optional_json(args.findings)
    extra_findings = findings_raw.get("findings", []) if isinstance(findings_raw, dict) else (findings_raw or [])
    st_qc = _load_optional_json(args.studio_qc)
    tel_rep = _load_optional_json(args.telemetry_report)
    r_audit = _load_optional_json(args.rights_audit)
    voice_qc = _load_optional_json(args.voice_qc)
    ledger_rep = _load_optional_json(args.ledger_report)
    prev = _load_optional_json(args.prev_report)

    backend: VisionCriticBackend
    if args.vlm_backend == "cmd" and args.vlm_cmd:
        backend = CommandVisionBackend(args.vlm_cmd)
    else:
        backend = NoopVisionBackend()
    vis_findings = backend.inspect_keyframes(ir, args.strip)

    report = evaluate_critic(
        ir=ir,
        findings=extra_findings if isinstance(extra_findings, list) else None,
        spec_report=spec_raw,
        director_report=director_raw,
        voice_qc=voice_qc if isinstance(voice_qc, dict) else None,
        studio_qc=st_qc if isinstance(st_qc, dict) else None,
        telemetry_report=tel_rep if isinstance(tel_rep, dict) else None,
        rights_audit=r_audit if isinstance(r_audit, dict) else None,
        vision_findings=vis_findings,
        ledger_report=ledger_rep if isinstance(ledger_rep, dict) else None,
        prev_report=prev if isinstance(prev, dict) else None,
        max_iterations=args.max_iterations,
        trace_index_base=args.trace_index_base,
        brand=args.brand,
        repo_root=args.repo_root,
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
