#!/usr/bin/env python3
"""MoVer + Reels-RSI L2 Spatio-Temporal Craft Verifier for Geoverum episodes.

Checks deterministic frame-by-frame scene telemetry (`scene_trace.jsonl`) and optional rendered
preview frames against unit-tested spatio-temporal craft predicates.
"""

from __future__ import annotations

import argparse
import json
import statistics
import subprocess
import sys
from pathlib import Path

import numpy as np

# Cross-platform 9:16 organic safe bounds (1080x1920)
SAFE_LEFT = 52.0
SAFE_TOP = 240.0
SAFE_BOTTOM = 1465.0
RIGHT_RAIL_Y = 840.0
SAFE_RIGHT_UPPER = 1015.0
SAFE_RIGHT_LOWER = 925.0
SUBTITLE_BAND_Y = (1330.0, 1410.0)


def bbox_intersects(a: list[float], b: list[float], pad: float = -4.0) -> bool:
    return (
        a[0] - pad < b[2]
        and a[2] + pad > b[0]
        and a[1] - pad < b[3]
        and a[3] + pad > b[1]
    )


def verify_trace(records: list[dict]) -> list[dict]:
    findings: list[dict] = []
    if not records:
        return [{"rule": "trace_non_empty", "severity": "high", "detail": "Empty scene trace."}]

    hold_vels: list[float] = []
    hold_vel_seq: list[tuple[int, float]] = []
    mechanics_seen: set[str] = set()
    skating_frames: list[tuple[int, str, float]] = []
    collision_frames: list[tuple[int, str, str]] = []
    safe_zone_issues: list[tuple[int, str, str]] = []
    non_kinetic: list[tuple[int, str]] = []

    for rec in records:
        f = int(rec.get("frame", 0))
        regime = rec.get("camera_regime", "")
        vel = float(rec.get("camera_vel_px", 0.0))
        labels = rec.get("labels", [])
        for m in rec.get("mechanics", []):
            mechanics_seen.add(str(m))

        if regime == "hold_micro_creep":
            hold_vel_seq.append((f, vel))
            if labels:
                hold_vels.append(vel)

        for lbl in labels:
            lid = str(lbl.get("id", "unknown"))
            plane = str(lbl.get("plane", ""))
            sk = float(lbl.get("skating_px", 0.0))
            if sk > 1.5:
                skating_frames.append((f, lid, sk))
            if not bool(lbl.get("kinetic", True)):
                non_kinetic.append((f, lid))

            bbox = lbl.get("bbox", [0.0, 0.0, 0.0, 0.0])
            x0, y0, x1, y1 = [float(v) for v in bbox]
            if regime == "hold_micro_creep" or plane != "map_surface_3d":
                if y0 < SAFE_TOP:
                    safe_zone_issues.append((f, lid, f"top y={y0:.0f} < {SAFE_TOP:.0f}"))
                if y1 > SAFE_BOTTOM:
                    safe_zone_issues.append((f, lid, f"bottom y={y1:.0f} > {SAFE_BOTTOM:.0f}"))
                if x0 < SAFE_LEFT:
                    safe_zone_issues.append((f, lid, f"left x={x0:.0f} < {SAFE_LEFT:.0f}"))
                right_cap = SAFE_RIGHT_LOWER if y1 >= RIGHT_RAIL_Y else SAFE_RIGHT_UPPER
                if x1 > right_cap:
                    safe_zone_issues.append((f, lid, f"right x={x1:.0f} > {right_cap:.0f} (y={y1:.0f})"))

            sub_box = [140.0, SUBTITLE_BAND_Y[0], 940.0, SUBTITLE_BAND_Y[1]]
            if bbox_intersects(bbox, sub_box, pad=-6.0):
                collision_frames.append((f, lid, "subtitle_band"))

        for i in range(len(labels)):
            for j in range(i + 1, len(labels)):
                if bbox_intersects(labels[i]["bbox"], labels[j]["bbox"], pad=-8.0):
                    collision_frames.append((f, str(labels[i]["id"]), str(labels[j]["id"])))

    # Smoothness jerk check during consecutive hold_micro_creep frames
    hold_jerks: list[float] = []
    for i in range(2, len(hold_vel_seq)):
        f0, v0 = hold_vel_seq[i - 2]
        f1, v1 = hold_vel_seq[i - 1]
        f2, v2 = hold_vel_seq[i]
        if f1 == f0 + 1 and f2 == f1 + 1:
            a0 = v1 - v0
            a1 = v2 - v1
            hold_jerks.append(abs(a1 - a0))
    if hold_jerks:
        med_jerk = statistics.median(hold_jerks)
        if med_jerk > 0.35:
            findings.append(
                {
                    "rule": "camera_smooth_jerk_hold",
                    "severity": "high",
                    "detail": f"Median hold_micro_creep camera jerk is {med_jerk:.3f} px/f^2 (> 0.35 px/f^2).",
                }
            )

    if skating_frames:
        ex = skating_frames[0]
        findings.append(
            {
                "rule": "no_label_skating",
                "severity": "high",
                "count": len(skating_frames),
                "detail": f"Label '{ex[1]}' skated {ex[2]:.1f}px from its 3D anchor at frame {ex[0]}.",
            }
        )
    if non_kinetic:
        ex = non_kinetic[0]
        findings.append(
            {
                "rule": "kinetic_entrance_exit",
                "severity": "high",
                "count": len(non_kinetic),
                "detail": f"Label '{ex[1]}' lacks kinetic entrance/exit motion at frame {ex[0]}.",
            }
        )
    if collision_frames:
        ex = collision_frames[0]
        findings.append(
            {
                "rule": "no_bbox_collision",
                "severity": "high",
                "count": len(collision_frames),
                "detail": f"Collision between '{ex[1]}' and '{ex[2]}' at frame {ex[0]}.",
            }
        )
    if hold_vels:
        med_v = statistics.median(hold_vels)
        if med_v > 3.5:
            findings.append(
                {
                    "rule": "camera_calm_during_read",
                    "severity": "high",
                    "detail": f"Median hold_micro_creep velocity is {med_v:.2f} px/f (> 3.5 px/f).",
                }
            )
    if safe_zone_issues:
        ex = safe_zone_issues[0]
        findings.append(
            {
                "rule": "safe_zone_9x16_compliant",
                "severity": "medium",
                "count": len(safe_zone_issues),
                "detail": f"Label '{ex[1]}' outside 9:16 safe zone at frame {ex[0]} ({ex[2]}).",
            }
        )
    if len(mechanics_seen) < 4:
        findings.append(
            {
                "rule": "visual_mechanic_diversity",
                "severity": "high",
                "detail": f"Only {len(mechanics_seen)} visual mechanics used ({sorted(mechanics_seen)}); require >= 4.",
            }
        )
    return findings


def verify_preview_top_band(preview_dir: Path) -> list[dict]:
    findings: list[dict] = []
    imgs = sorted(
        p
        for p in preview_dir.glob("*.png")
        if not any(tag in p.name for tag in ("strip", "safezone", "waveform", "onion"))
    )
    for img in imgs:
        raw = subprocess.check_output(
            [
                "ffmpeg",
                "-v",
                "error",
                "-i",
                str(img),
                "-vf",
                "crop=1080:268:0:0",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgb24",
                "-",
            ]
        )
        arr = np.frombuffer(raw, dtype=np.uint8).reshape((268, 1080, 3)).astype(np.float32)
        luma = 0.299 * arr[:, :, 0] + 0.587 * arr[:, :, 1] + 0.114 * arr[:, :, 2]
        mean_l = float(luma.mean())
        if mean_l < 36.0:
            findings.append(
                {
                    "rule": "top_band_no_dark_void",
                    "severity": "high",
                    "detail": f"{img.name} top 14% band mean luma={mean_l:.1f} (< 36.0) — dark void/cutoff detected.",
                }
            )
    return findings


def run_self_test() -> int:
    """Reels-RSI L2 unit-tested rule memory: every rule must have a must-pass and must-fail case."""
    good_trace = [
        {
            "frame": 50,
            "beat": "hook",
            "camera_regime": "hold_micro_creep",
            "camera_vel_px": 0.45,
            "mechanics": ["diagonal_split_hook", "map_surface_3d", "archival_page_peel", "airliner_3d"],
            "labels": [
                {
                    "id": "bali",
                    "plane": "anchored_callout",
                    "anchor": [520.0, 920.0],
                    "pos": [520.0, 860.0],
                    "bbox": [430.0, 810.0, 610.0, 880.0],
                    "skating_px": 0.0,
                    "kinetic": True,
                }
            ],
        },
        {
            "frame": 51,
            "beat": "hook",
            "camera_regime": "hold_micro_creep",
            "camera_vel_px": 0.47,
            "mechanics": ["diagonal_split_hook", "map_surface_3d", "archival_page_peel", "airliner_3d"],
            "labels": [],
        },
        {
            "frame": 52,
            "beat": "hook",
            "camera_regime": "hold_micro_creep",
            "camera_vel_px": 0.49,
            "mechanics": ["diagonal_split_hook", "map_surface_3d", "archival_page_peel", "airliner_3d"],
            "labels": [],
        },
    ]
    assert verify_trace(good_trace) == [], f"must-pass failed: {verify_trace(good_trace)}"

    # 1. must-fail: label skating
    bad_skate = json.loads(json.dumps(good_trace))
    bad_skate[0]["labels"][0]["skating_px"] = 28.0
    assert any(f["rule"] == "no_label_skating" for f in verify_trace(bad_skate))

    # 2. must-fail: bbox collision with subtitle band
    bad_col = json.loads(json.dumps(good_trace))
    bad_col[0]["labels"][0]["bbox"] = [400.0, 1340.0, 600.0, 1390.0]
    assert any(f["rule"] == "no_bbox_collision" for f in verify_trace(bad_col))

    # 3. must-fail: floaty fast camera during hold_micro_creep
    bad_cam = json.loads(json.dumps(good_trace))
    bad_cam[0]["camera_vel_px"] = 9.2
    assert any(f["rule"] == "camera_calm_during_read" for f in verify_trace(bad_cam))

    # 4. must-fail: lower-right rail safe zone violation
    bad_sz = json.loads(json.dumps(good_trace))
    bad_sz[0]["labels"][0]["bbox"] = [820.0, 920.0, 1020.0, 990.0]
    assert any(f["rule"] == "safe_zone_9x16_compliant" for f in verify_trace(bad_sz))

    # 5. must-fail: monotonous visual mechanics (<4)
    bad_div = json.loads(json.dumps(good_trace))
    for r in bad_div:
        r["mechanics"] = ["map_surface_3d"]
    assert any(f["rule"] == "visual_mechanic_diversity" for f in verify_trace(bad_div))

    # 6. must-fail: bare non-kinetic label
    bad_kin = json.loads(json.dumps(good_trace))
    bad_kin[0]["labels"][0]["kinetic"] = False
    assert any(f["rule"] == "kinetic_entrance_exit" for f in verify_trace(bad_kin))

    # 7. must-fail: jerky hold camera acceleration oscillation
    bad_jerk = json.loads(json.dumps(good_trace))
    bad_jerk[0]["camera_vel_px"] = 0.2
    bad_jerk[1]["camera_vel_px"] = 2.8
    bad_jerk[2]["camera_vel_px"] = 0.1
    assert any(f["rule"] == "camera_smooth_jerk_hold" for f in verify_trace(bad_jerk))

    print("SELF-TEST PASS: all 7 MoVer / Reels-RSI L2 rules verified on must-pass & must-fail suites.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Verify Geoverum episode spatio-temporal craft telemetry.")
    parser.add_argument("--trace", type=Path, help="Path to scene_trace.jsonl")
    parser.add_argument("--preview-dir", type=Path, help="Optional preview directory containing qc_*.png frames")
    parser.add_argument("--self-test", action="store_true", help="Run built-in must-pass / must-fail rule suite")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()

    findings: list[dict] = []
    if args.trace:
        records = [json.loads(line) for line in args.trace.read_text(encoding="utf-8").splitlines() if line.strip()]
        findings.extend(verify_trace(records))
    if args.preview_dir:
        findings.extend(verify_preview_top_band(args.preview_dir))

    if findings:
        print(json.dumps({"status": "FAIL", "findings": findings}, indent=2))
        return 1
    print(json.dumps({"status": "PASS", "findings": []}, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
