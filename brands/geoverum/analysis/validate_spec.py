#!/usr/bin/env python3
"""Zero-dependency Geoverum episode_spec.json v1/v2 validator and DirectorTimeline IR compiler."""

from __future__ import annotations

import argparse
import copy
import json
import re
import statistics
import sys
from pathlib import Path

BRAND_DIR = Path(__file__).resolve().parent.parent
DEFAULT_TOKENS_DIR = BRAND_DIR / "tokens"
DEFAULT_SCHEMA_PATH = BRAND_DIR / "schemas" / "episode_spec.schema.json"


def _load_tokens(tokens_dir: Path) -> tuple[int, tuple[float, float]]:
    motion = json.loads((tokens_dir / "motion.tokens.json").read_text(encoding="utf-8"))
    camera = json.loads((tokens_dir / "camera.tokens.json").read_text(encoding="utf-8"))
    max_focal = int(motion["geoverum"]["motion"]["typography_hierarchy"]["max_focal_labels_per_beat"]["$value"])
    p10_p90 = camera["geoverum"]["camera"]["pattern_interrupt_cadence"]["p10_p90_interval_s"]["$value"]
    return max_focal, (float(p10_p90[0]), float(p10_p90[1]))


def _load_schema_enums(schema_path: Path) -> dict[str, set[str]]:
    schema = json.loads(schema_path.read_text(encoding="utf-8"))
    props = schema["properties"]
    uniq_props = props["uniqueness_signature"]["properties"]
    psy_props = props["psychology_architecture"]["properties"]
    scene_props = props["scenes"]["items"]["properties"]
    beat_props = props["beats"]["items"]["properties"]
    return {
        "schema_version": set(props["schema_version"]["enum"]),
        "narrative_archetype": set(uniq_props["narrative_archetype"]["enum"]),
        "biome_grade": set(uniq_props["biome_grade"]["enum"]),
        "subtitle_band": set(uniq_props["subtitle_band"]["enum"]),
        "hero_type_mood": set(uniq_props["hero_type_mood"]["enum"]),
        "creative_operators": set(psy_props["creative_operators"]["items"]["enum"]),
        "world": set(scene_props["world"]["enum"]),
        "transition_out": set(scene_props["transition_out"]["enum"]),
        "charge": set(scene_props["value_shift"]["properties"]["start_charge"]["enum"]),
        "camera_regime": set(beat_props["camera_regime"]["enum"]),
        "pattern_interrupt_kind": set(beat_props["pattern_interrupt_kind"]["enum"]),
        "episode_id_pattern": props["episode_id"]["pattern"],
    }


def _uniqueness_tuple(spec: dict) -> tuple[str, str, tuple[str, ...]] | None:
    sig = spec.get("uniqueness_signature")
    if not isinstance(sig, dict):
        return None
    arch = sig.get("narrative_archetype")
    biome = sig.get("biome_grade")
    mechs = sig.get("signature_mechanics")
    if not isinstance(arch, str) or not isinstance(biome, str) or not isinstance(mechs, list):
        return None
    return (arch, biome, tuple(sorted(str(m) for m in mechs)))


def validate_spec_dict(
    spec: dict,
    tokens_dir: Path = DEFAULT_TOKENS_DIR,
    sibling_specs: list[dict] | None = None,
    schema_path: Path = DEFAULT_SCHEMA_PATH,
) -> list[dict]:
    findings: list[dict] = []
    max_focal, (pi_p10, pi_p90) = _load_tokens(tokens_dir)
    enums = _load_schema_enums(schema_path)

    for req_key in ("episode_id", "title", "brand", "canvas", "scenes"):
        if req_key not in spec:
            findings.append({
                "rule": "schema_required_field",
                "severity": "high",
                "detail": f"Missing required top-level field '{req_key}'.",
            })
    if findings:
        return findings

    schema_ver = str(spec.get("schema_version", "2.0"))
    if schema_ver not in enums["schema_version"]:
        findings.append({
            "rule": "schema_version_invalid",
            "severity": "high",
            "detail": f"Invalid schema_version '{schema_ver}'; expected one of {sorted(enums['schema_version'])}.",
        })

    ep_id = str(spec.get("episode_id", ""))
    if not re.match(enums["episode_id_pattern"], ep_id):
        findings.append({
            "rule": "episode_id_format",
            "severity": "high",
            "detail": f"episode_id '{ep_id}' does not match '{enums['episode_id_pattern']}'.",
        })

    if spec.get("brand") != "geoverum":
        findings.append({
            "rule": "brand_const",
            "severity": "high",
            "detail": f"Expected brand 'geoverum', got '{spec.get('brand')}'.",
        })

    canvas = spec.get("canvas", {})
    if not isinstance(canvas, dict) or any(int(canvas.get(k, 0)) <= 0 for k in ("width", "height", "fps")):
        findings.append({
            "rule": "canvas_invalid",
            "severity": "high",
            "detail": "canvas must define positive integer width, height, and fps.",
        })

    if schema_ver == "2.0":
        for block in ("uniqueness_signature", "psychology_architecture"):
            if not isinstance(spec.get(block), dict):
                findings.append({
                    "rule": "require_v2_blocks",
                    "severity": "high",
                    "detail": f"schema_version 2.0 requires '{block}'.",
                })

    sig = spec.get("uniqueness_signature")
    if isinstance(sig, dict):
        if schema_ver == "2.0":
            for req_sub in (
                "narrative_archetype",
                "biome_grade",
                "subtitle_band",
                "hero_type_mood",
                "signature_mechanics",
                "human_scale_analogies",
                "climax_payoff",
            ):
                val = sig.get(req_sub)
                if val is None or (isinstance(val, (str, list)) and len(val) == 0):
                    findings.append({
                        "rule": "require_v2_subfield",
                        "severity": "high",
                        "detail": f"uniqueness_signature.{req_sub} is required and must be non-empty under schema_version 2.0.",
                    })
        for field in ("narrative_archetype", "biome_grade", "subtitle_band", "hero_type_mood"):
            val = sig.get(field)
            if val is not None and val not in enums[field]:
                findings.append({
                    "rule": f"invalid_{field}",
                    "severity": "high",
                    "detail": f"Invalid {field} '{val}'.",
                })
        mechs = sig.get("signature_mechanics")
        if isinstance(mechs, list) and not (2 <= len(mechs) <= 4):
            findings.append({
                "rule": "signature_mechanics_count",
                "severity": "medium",
                "detail": f"signature_mechanics must contain 2-4 items (got {len(mechs)}).",
            })

    psy = spec.get("psychology_architecture")
    if isinstance(psy, dict):
        if schema_ver == "2.0":
            for req_sub in (
                "curiosity_gap_hook_0_4s",
                "open_loops",
                "pattern_interrupt_target_s",
                "creative_operators",
            ):
                val = psy.get(req_sub)
                if val is None or (isinstance(val, (str, list)) and len(val) == 0):
                    findings.append({
                        "rule": "require_v2_subfield",
                        "severity": "high",
                        "detail": f"psychology_architecture.{req_sub} is required and must be non-empty under schema_version 2.0.",
                    })
            loops = psy.get("open_loops")
            if isinstance(loops, list) and not (2 <= len(loops) <= 4):
                findings.append({
                    "rule": "open_loops_count",
                    "severity": "medium",
                    "detail": f"psychology_architecture.open_loops must contain 2-4 items (got {len(loops)}).",
                })
        ops = psy.get("creative_operators", [])
        if isinstance(ops, list):
            for op in ops:
                if op not in enums["creative_operators"]:
                    findings.append({
                        "rule": "invalid_creative_operator",
                        "severity": "high",
                        "detail": f"Invalid creative_operator '{op}'.",
                    })
        target_s = psy.get("pattern_interrupt_target_s")
        if target_s is not None and not (1.2 <= float(target_s) <= 3.0):
            findings.append({
                "rule": "pattern_interrupt_target_bounds",
                "severity": "high",
                "detail": f"pattern_interrupt_target_s={target_s} outside [1.2, 3.0].",
            })

    scenes = spec.get("scenes", [])
    if not isinstance(scenes, list) or not scenes:
        findings.append({
            "rule": "scenes_non_empty",
            "severity": "high",
            "detail": "scenes must be a non-empty array.",
        })
        return findings

    fps = int(canvas.get("fps", 30)) if isinstance(canvas, dict) and int(canvas.get("fps", 0)) > 0 else 30
    scene_ids: set[str] = set()
    prev_end = 0.0
    prev_end_f = 0
    for idx, sc in enumerate(scenes):
        sid = str(sc.get("id", f"scene_{idx}"))
        scene_ids.add(sid)
        if sc.get("world") not in enums["world"]:
            findings.append({
                "rule": "invalid_world",
                "severity": "high",
                "scene_id": sid,
                "detail": f"Scene '{sid}' has invalid world '{sc.get('world')}'.",
            })
        t_out = sc.get("transition_out")
        if t_out is not None and t_out not in enums["transition_out"]:
            findings.append({
                "rule": "invalid_transition_out",
                "severity": "high",
                "scene_id": sid,
                "detail": f"Scene '{sid}' has invalid transition_out '{t_out}'.",
            })
        start_s = float(sc.get("start_s", 0.0))
        end_s = float(sc.get("end_s", 0.0))
        start_f = int(round(start_s * fps))
        end_f = int(round(end_s * fps))
        if end_s <= start_s or end_f <= start_f:
            findings.append({
                "rule": "scene_positive_duration",
                "severity": "high",
                "scene_id": sid,
                "detail": f"Scene '{sid}' end_s ({end_s}) must exceed start_s ({start_s}).",
            })
        if idx == 0 and start_f != 0:
            findings.append({
                "rule": "scene_contiguity",
                "severity": "high",
                "scene_id": sid,
                "detail": f"First scene '{sid}' must start at 0.0s (got {start_s}s / frame {start_f}).",
            })
        elif idx > 0 and start_f != prev_end_f:
            findings.append({
                "rule": "scene_contiguity",
                "severity": "high",
                "scene_id": sid,
                "detail": f"Scene '{sid}' starts at frame {start_f} ({start_s}s) instead of previous end frame {prev_end_f} ({prev_end}s).",
            })
        prev_end = max(prev_end, end_s)
        prev_end_f = max(prev_end_f, end_f)

        vs = sc.get("value_shift")
        if schema_ver == "2.0" and not isinstance(vs, dict):
            findings.append({
                "rule": "mckee_value_shift",
                "severity": "high",
                "scene_id": sid,
                "detail": f"Scene '{sid}' is missing value_shift under schema_version 2.0.",
            })
        elif isinstance(vs, dict):
            sc0 = vs.get("start_charge")
            sc1 = vs.get("end_charge")
            if sc0 not in enums["charge"] or sc1 not in enums["charge"]:
                findings.append({
                    "rule": "mckee_value_shift",
                    "severity": "high",
                    "scene_id": sid,
                    "detail": f"Scene '{sid}' has invalid story charge ({sc0} -> {sc1}).",
                })
            elif sc0 == sc1:
                findings.append({
                    "rule": "mckee_value_shift",
                    "severity": "high",
                    "scene_id": sid,
                    "detail": f"Scene '{sid}' is a McKee nonevent ({sc0} -> {sc1}).",
                })

    beats = spec.get("beats", [])
    if isinstance(beats, list) and beats:
        sorted_beats = sorted(beats, key=lambda b: (float(b.get("start_s", 0.0)), float(b.get("end_s", 0.0))))
        interrupt_times: list[float] = []
        last_int_s = 0.0
        for b in sorted_beats:
            bid = str(b.get("id", "unknown_beat"))
            if b.get("scene_id") not in scene_ids:
                findings.append({
                    "rule": "beat_unknown_scene",
                    "severity": "high",
                    "beat_id": bid,
                    "detail": f"Beat '{bid}' references unknown scene_id '{b.get('scene_id')}'.",
                })
            if b.get("camera_regime") not in enums["camera_regime"]:
                findings.append({
                    "rule": "beat_invalid_camera_regime",
                    "severity": "high",
                    "beat_id": bid,
                    "detail": f"Beat '{bid}' has invalid camera_regime '{b.get('camera_regime')}'.",
                })
            pi_kind = str(b.get("pattern_interrupt_kind", "none"))
            if pi_kind not in enums["pattern_interrupt_kind"]:
                findings.append({
                    "rule": "beat_invalid_pattern_interrupt",
                    "severity": "high",
                    "beat_id": bid,
                    "detail": f"Beat '{bid}' has invalid pattern_interrupt_kind '{pi_kind}'.",
                })
            flabels = b.get("focal_labels", [])
            if isinstance(flabels, list) and len(flabels) > max_focal:
                findings.append({
                    "rule": "max_focal_labels_per_beat",
                    "severity": "high",
                    "beat_id": bid,
                    "detail": f"Beat '{bid}' defines {len(flabels)} focal labels (> {max_focal}).",
                })

            b_start = float(b.get("start_s", 0.0))
            b_end = float(b.get("end_s", 0.0))
            if b_end <= b_start:
                findings.append({
                    "rule": "beat_positive_duration",
                    "severity": "high",
                    "beat_id": bid,
                    "detail": f"Beat '{bid}' end_s ({b_end}) must exceed start_s ({b_start}).",
                })
            if b.get("world") not in enums["world"]:
                findings.append({
                    "rule": "invalid_world",
                    "severity": "high",
                    "beat_id": bid,
                    "detail": f"Beat '{bid}' has invalid world '{b.get('world')}'.",
                })
            b_tout = b.get("transition_out")
            if b_tout is not None and b_tout not in enums["transition_out"]:
                findings.append({
                    "rule": "invalid_transition_out",
                    "severity": "high",
                    "beat_id": bid,
                    "detail": f"Beat '{bid}' has invalid transition_out '{b_tout}'.",
                })
            lead_f = int(b.get("anticipation_lead_f", -3))
            if not (-8 <= lead_f <= 0):
                findings.append({
                    "rule": "beat_invalid_visual_lead",
                    "severity": "high",
                    "beat_id": bid,
                    "detail": f"Beat '{bid}' anticipation_lead_f={lead_f} outside [-8, 0].",
                })
            prelap_f = int(b.get("audio_prelap_f", -3))
            if not (-12 <= prelap_f <= 0):
                findings.append({
                    "rule": "beat_invalid_prelap",
                    "severity": "high",
                    "beat_id": bid,
                    "detail": f"Beat '{bid}' audio_prelap_f={prelap_f} outside [-12, 0].",
                })
            if pi_kind != "none":
                gap = b_start - last_int_s
                if gap > 3.0 + 1e-6:
                    findings.append({
                        "rule": "pattern_interrupt_cadence",
                        "severity": "high",
                        "beat_id": bid,
                        "detail": f"Pattern-interrupt drought of {gap:.2f}s (> 3.0s) before beat '{bid}'.",
                    })
                if b_start > 0.0:
                    interrupt_times.append(gap)
                last_int_s = b_start

        tail_gap = prev_end - last_int_s
        if tail_gap > 3.0 + 1e-6:
            findings.append({
                "rule": "pattern_interrupt_cadence",
                "severity": "high",
                "beat_id": str(sorted_beats[-1].get("id", "")),
                "detail": f"Trailing pattern-interrupt drought of {tail_gap:.2f}s (> 3.0s).",
            })
        elif tail_gap > 0.0:
            interrupt_times.append(tail_gap)

        if interrupt_times:
            med_pi = statistics.median(interrupt_times)
            if not (pi_p10 <= med_pi <= pi_p90):
                findings.append({
                    "rule": "pattern_interrupt_cadence",
                    "severity": "medium",
                    "detail": f"Median pattern-interrupt interval {med_pi:.2f}s outside token P10-P90 [{pi_p10:.2f}, {pi_p90:.2f}]s.",
                })

    cur_sig = _uniqueness_tuple(spec)
    if cur_sig is not None and sibling_specs:
        for sib in sibling_specs:
            if sib.get("episode_id") == ep_id:
                continue
            if _uniqueness_tuple(sib) == cur_sig:
                findings.append({
                    "rule": "cross_episode_uniqueness",
                    "severity": "high",
                    "detail": f"Duplicates (narrative_archetype, biome_grade, signature_mechanics) of sibling '{sib.get('episode_id')}'.",
                })
                break

    return findings


def spec_to_director_ir(spec: dict) -> dict:
    canvas = spec["canvas"]
    fps = int(canvas["fps"])

    def _rt(sec: float) -> dict:
        return {"value": int(round(float(sec) * fps)), "rate": fps}

    def _range(start_s: float, end_s: float) -> dict:
        s_val = int(round(float(start_s) * fps))
        e_val = int(round(float(end_s) * fps))
        return {
            "start": {"value": s_val, "rate": fps},
            "duration": {"value": max(0, e_val - s_val), "rate": fps},
        }

    acts = []
    for sc in spec.get("scenes", []):
        vs = sc.get("value_shift") or {
            "story_value": "unspecified",
            "start_charge": "negative",
            "end_charge": "positive",
            "turning_point_s": float(sc["start_s"]),
            "information_gap": "",
        }
        acts.append({
            "id": str(sc["id"]),
            "range": _range(sc["start_s"], sc["end_s"]),
            "world": str(sc["world"]),
            "value_shift": {
                "story_value": str(vs["story_value"]),
                "start_charge": str(vs["start_charge"]),
                "end_charge": str(vs["end_charge"]),
                "turning_point_s": float(vs["turning_point_s"]),
                "information_gap": str(vs.get("information_gap", "")),
            },
            "transition_out": str(sc.get("transition_out", "none")),
        })

    raw_beats = spec.get("beats") or []
    beats = []
    if raw_beats:
        for b in raw_beats:
            flabels = b.get("focal_labels", [])
            beats.append({
                "id": str(b["id"]),
                "act_id": str(b["scene_id"]),
                "range": _range(b["start_s"], b["end_s"]),
                "world": str(b["world"]),
                "camera_regime": str(b["camera_regime"]),
                "pattern_interrupt_kind": str(b["pattern_interrupt_kind"]),
                "visual_anticipation_lead_f": int(b.get("anticipation_lead_f", -3)),
                "audio_prelap_f": int(b.get("audio_prelap_f", -3)),
                "focal_labels_max": len(flabels) if isinstance(flabels, list) else int(flabels),
                "narration_anchor_word": b.get("narration_keyword"),
                "transition_out": str(b.get("transition_out", "none")),
                "frozen": bool(b.get("frozen", False)),
            })
    else:
        for sc in spec.get("scenes", []):
            beats.append({
                "id": f"beat_{sc['id']}",
                "act_id": str(sc["id"]),
                "range": _range(sc["start_s"], sc["end_s"]),
                "world": str(sc["world"]),
                "camera_regime": "hold_micro_creep",
                "pattern_interrupt_kind": "color_world_shift",
                "visual_anticipation_lead_f": -3,
                "audio_prelap_f": -3,
                "focal_labels_max": 2,
                "narration_anchor_word": None,
                "transition_out": str(sc.get("transition_out", "none")),
                "frozen": False,
            })

    return {
        "episode_id": str(spec["episode_id"]),
        "brand": str(spec["brand"]),
        "fps": fps,
        "width": int(canvas["width"]),
        "height": int(canvas["height"]),
        "acts": acts,
        "beats": beats,
    }


def _sample_v2_spec() -> dict:
    return {
        "schema_version": "2.0",
        "episode_id": "geoverum-ep001-atlantic-jet-stream",
        "title": "Why Atlantic Flights Bend North",
        "brand": "geoverum",
        "canvas": {"width": 1080, "height": 1920, "fps": 30},
        "uniqueness_signature": {
            "narrative_archetype": "hidden_system_invisible_rule",
            "biome_grade": "temperate_daylight_europe",
            "subtitle_band": "default_71pct",
            "hero_type_mood": "neogrotesk_inter",
            "signature_mechanics": ["3d_airliner_pullout", "3d_globe", "tonal_infill"],
            "human_scale_analogies": ["200 mph invisible river in the sky"],
            "climax_payoff": "3D globe great-circle straight-line reveal",
        },
        "psychology_architecture": {
            "curiosity_gap_hook_0_4s": "Planes curve north instead of flying straight on a flat map",
            "open_loops": [
                "Why bend thousands of km north?",
                "How does a 3D sphere change the shortest path?",
            ],
            "pattern_interrupt_target_s": 2.0,
            "creative_operators": ["projection_flip", "dimensional_cutaway"],
        },
        "scenes": [
            {
                "id": "act1_hook",
                "world": "satellite",
                "start_s": 0.0,
                "end_s": 2.0,
                "value_shift": {
                    "story_value": "confusion_to_mystery",
                    "start_charge": "positive",
                    "end_charge": "negative",
                    "turning_point_s": 1.4,
                    "information_gap": "Flat map route looks wasted",
                },
                "transition_out": "camera_swoosh",
            },
            {
                "id": "act2_globe",
                "world": "globe_3d",
                "start_s": 2.0,
                "end_s": 4.0,
                "value_shift": {
                    "story_value": "illusion_to_insight",
                    "start_charge": "negative",
                    "end_charge": "positive",
                    "turning_point_s": 3.2,
                    "information_gap": "Great circle on sphere is actually straight",
                },
                "transition_out": "none",
            },
        ],
        "beats": [
            {
                "id": "b1_pullout",
                "scene_id": "act1_hook",
                "start_s": 0.0,
                "end_s": 2.0,
                "world": "satellite",
                "camera_regime": "hold_micro_creep",
                "pattern_interrupt_kind": "camera_swoosh",
                "anticipation_lead_f": -3,
                "audio_prelap_f": -3,
                "focal_labels": ["Atlantic Ocean"],
                "narration_keyword": "planes",
                "transition_out": "camera_swoosh",
            },
            {
                "id": "b2_geodesic",
                "scene_id": "act2_globe",
                "start_s": 2.0,
                "end_s": 4.0,
                "world": "globe_3d",
                "camera_regime": "orbital",
                "pattern_interrupt_kind": "color_world_shift",
                "anticipation_lead_f": -3,
                "audio_prelap_f": -4,
                "focal_labels": ["Great Circle", "Earth"],
                "narration_keyword": "globe",
                "transition_out": "none",
            },
        ],
    }


def run_self_test() -> int:
    good = _sample_v2_spec()
    assert validate_spec_dict(good) == [], f"valid spec failed: {validate_spec_dict(good)}"
    ir = spec_to_director_ir(good)
    assert ir["episode_id"] == good["episode_id"]
    assert ir["fps"] == 30
    assert len(ir["acts"]) == 2
    assert len(ir["beats"]) == 2
    assert ir["acts"][1]["range"]["start"] == {"value": 60, "rate": 30}

    no_v2 = copy.deepcopy(good)
    del no_v2["uniqueness_signature"]
    assert any(f["rule"] == "require_v2_blocks" for f in validate_spec_dict(no_v2))

    nonevent = copy.deepcopy(good)
    nonevent["scenes"][0]["value_shift"]["end_charge"] = "positive"
    assert any(f["rule"] == "mckee_value_shift" for f in validate_spec_dict(nonevent))

    overload = copy.deepcopy(good)
    overload["beats"][0]["focal_labels"] = ["a", "b", "c", "d"]
    assert any(f["rule"] == "max_focal_labels_per_beat" for f in validate_spec_dict(overload))

    drought = copy.deepcopy(good)
    drought["scenes"][0]["end_s"] = 4.0
    drought["scenes"][1]["start_s"] = 4.0
    drought["scenes"][1]["end_s"] = 6.0
    drought["beats"][0]["end_s"] = 4.0
    drought["beats"][0]["pattern_interrupt_kind"] = "none"
    drought["beats"][1]["start_s"] = 4.0
    drought["beats"][1]["end_s"] = 6.0
    assert any(f["rule"] == "pattern_interrupt_cadence" for f in validate_spec_dict(drought))

    dup_sibling = copy.deepcopy(good)
    dup_sibling["episode_id"] = "geoverum-ep002-duplicate-style"
    assert any(
        f["rule"] == "cross_episode_uniqueness"
        for f in validate_spec_dict(good, sibling_specs=[dup_sibling])
    )

    # Empty v2 sub-blocks must fail required subfield checks
    empty_v2 = copy.deepcopy(good)
    empty_v2["uniqueness_signature"] = {}
    empty_v2["psychology_architecture"] = {}
    empty_res = validate_spec_dict(empty_v2)
    assert any(f["rule"] == "require_v2_subfield" for f in empty_res), empty_res

    # scenes[0].start_s != 0 and subtle 1-frame gap (0.04s -> 1f @ 30fps) must fail
    bad_start = copy.deepcopy(good)
    bad_start["scenes"][0]["start_s"] = 0.5
    assert any(f["rule"] == "scene_contiguity" for f in validate_spec_dict(bad_start))

    sub_gap = copy.deepcopy(good)
    sub_gap["scenes"][1]["start_s"] = 2.04
    assert any(f["rule"] == "scene_contiguity" for f in validate_spec_dict(sub_gap))

    # Beat bounds & invalid prelap must fail
    bad_beat = copy.deepcopy(good)
    bad_beat["beats"][0]["audio_prelap_f"] = 2
    bad_beat["beats"][0]["world"] = "nonexistent_world"
    bad_beat_res = validate_spec_dict(bad_beat)
    assert any(f["rule"] == "beat_invalid_prelap" for f in bad_beat_res), bad_beat_res
    assert any(f["rule"] == "invalid_world" for f in bad_beat_res), bad_beat_res

    print("SELF-TEST PASS: all 9 validate_spec rules & IR compilation verified.")
    return 0


def _load_siblings(siblings_dir: Path | None, self_path: Path) -> list[dict]:
    if siblings_dir is None or not siblings_dir.is_dir():
        return []
    out = []
    resolved_self = self_path.resolve()
    for p in sorted(siblings_dir.glob("geoverum-*/docs/episode_spec.json")):
        if p.resolve() == resolved_self:
            continue
        try:
            out.append(json.loads(p.read_text(encoding="utf-8")))
        except (OSError, json.JSONDecodeError):
            continue
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate Geoverum episode_spec.json and compile DirectorTimeline IR.")
    parser.add_argument("spec", nargs="?", type=Path, help="Path to episode_spec.json")
    parser.add_argument("--siblings-dir", type=Path, default=None, help="Directory containing sibling productions/geoverum-* folders")
    parser.add_argument("--tokens-dir", type=Path, default=DEFAULT_TOKENS_DIR)
    parser.add_argument("--emit-ir", type=Path, default=None, help="Optional path to write compiled director_ir.json")
    parser.add_argument("--json", action="store_true", help="Emit JSON output")
    parser.add_argument("--self-test", action="store_true", help="Run built-in unit self-test suite")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()
    if args.spec is None:
        parser.error("Provide <episode_spec.json> or --self-test")

    spec = json.loads(args.spec.read_text(encoding="utf-8"))
    siblings = _load_siblings(args.siblings_dir, args.spec)
    findings = validate_spec_dict(spec, tokens_dir=args.tokens_dir, sibling_specs=siblings)

    if not findings and args.emit_ir is not None:
        ir = spec_to_director_ir(spec)
        args.emit_ir.parent.mkdir(parents=True, exist_ok=True)
        args.emit_ir.write_text(json.dumps(ir, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    payload = {"status": "FAIL" if findings else "PASS", "findings": findings}
    if args.json or findings:
        print(json.dumps(payload, indent=2, ensure_ascii=False))
    else:
        print(f"PASS: {args.spec} (0 findings)")
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
