#!/usr/bin/env python3
"""Automated Anti-AI-Slop Linter for Geoverum episode crates.

Enforces `brands/geoverum/playbooks/EDITORIAL_CRAFT_AND_ANTI_SLOP.md` mechanically.

Usage:
    python3 brands/geoverum/analysis/lint_anti_slop.py productions/geoverum-ep001-kanada-perisai
"""

from __future__ import annotations

import pathlib
import re
import sys

RULES: list[tuple[str, re.Pattern[str], str]] = [
    (
        "NO_BOXED_PILLS",
        re.compile(r"\brender_telemetry_pill\b|rx=\"(?:8|10|12|14|16|20|999)\"[^>]*stroke="),
        "Boxed rounded pill/card with border stroke detected (AI Slop). Use naked Montserrat typography with soft tinted drop shadow or 3-octave Deep Glow instead.",
    ),
    (
        "NO_FAKE_TELEMETRY_HUD",
        re.compile(r"\brender_drone_hud\b|ALT\s+\{[^}]*\}\s*KM|PITCH\s+\{[^}]*\}"),
        "Persistent fake telemetry HUD bar (ALT/PITCH/status dot) detected (AI Slop). Keep the viewport clean, borderless full-bleed cinema.",
    ),
    (
        "NO_DECORATIVE_MONOSPACE",
        re.compile(r"\bTELEMETRY_MONO\b|IBM Plex Mono"),
        "Monospace font used in episode overlay (avoid monospace as decorative technical costume; use Montserrat ExtraBold/Black for map & hero typography).",
    ),
    (
        "NO_DASHBOARD_SQUARE_GRIDS",
        re.compile(r"\bdensity_cells\b|SKALA KEPADATAN"),
        "Generic dashboard progress/density square bar detected (AI Slop). Visualize density geographically directly on the map instead.",
    ),
    (
        "NO_GEOMETRIC_CLIPART_CURTAINS",
        re.compile(r"\brender_pine_canopy_curtain\b|\btree_band_left\b|\btree_front_left\b"),
        "Flat geometric clipart silhouette over satellite terrain detected. Use organic photographic/geological reveal masks instead.",
    ),
    (
        "NO_FLOATING_PAPER_CARDS",
        re.compile(r"\brender_archival_page_peel\b|fill=\{?colors::ARCHIVAL_PAPER_BG\}?[^>]*width=\"(?:[4-8]\d\d)\""),
        "Small floating paper/decree card overlay pasted over the map detected. Use full-bleed 1080x1920 `render_full_bleed_archival_page_swipe` and naked PT Serif typography directly on the map instead.",
    ),
    (
        "NO_CARTOON_TEXT_OUTLINE",
        re.compile(r"<text[^>]*stroke-width=\"(?:[6-9]|[1-9]\d)"),
        "Thick cartoon text outline (stroke-width >= 6px) detected. Use Tonal-In-Fill typography, calibrated soft tinted double drop shadow, or 3-octave Deep Glow instead.",
    ),
    (
        "NO_PER_FRAME_RIG_EVAL",
        re.compile(r"drone_rig\(\)\.evaluate\(|Drone3dRig::evaluate"),
        "Per-frame Drone3dRig::evaluate call detected (O(N^2) scaling). Precompute BakedCameraPath once via OnceLock and query .pose(frame_1idx) in O(1).",
    ),
    (
        "NO_CENTERED_REVEAL_PREFIX",
        re.compile(r"\breveal_prefix\("),
        "reveal_prefix() detected in episode source (causes horizontal center jitter on centered text). Use <clipPath> reveals via render_map_integrated_label or render_screen_hero instead.",
    ),
]


def lint_directory(target: pathlib.Path) -> int:
    src_dir = target / "src"
    if not src_dir.is_dir():
        print(f"ERROR: {src_dir} does not exist", file=sys.stderr)
        return 2

    violations: list[tuple[pathlib.Path, int, str, str]] = []
    for rs_file in sorted(src_dir.rglob("*.rs")):
        if rs_file.name == "map_data.rs" or (target.name == "kit" and rs_file.name == "tokens.rs"):
            continue
        text = rs_file.read_text(encoding="utf-8")
        for lineno, line in enumerate(text.splitlines(), start=1):
            stripped = line.strip()
            if stripped.startswith("//"):
                continue
            for rule_id, pattern, message in RULES:
                if pattern.search(line):
                    violations.append((rs_file, lineno, rule_id, message))

    if violations:
        print(f"FAIL: {len(violations)} Geoverum Anti-AI-Slop violation(s) found in {target}:\n")
        for path, lineno, rule_id, message in violations:
            print(f"  [{rule_id}] {path}:{lineno}\n      {message}")
        return 1

    print(f"PASS: 0 Geoverum Anti-AI-Slop violations in {target}")
    return 0


def main() -> int:
    if len(sys.argv) < 2:
        print("Usage: lint_anti_slop.py <episode_dir> [<episode_dir> ...]", file=sys.stderr)
        return 2
    rc = 0
    for arg in sys.argv[1:]:
        rc |= lint_directory(pathlib.Path(arg))
    return 1 if rc else 0


if __name__ == "__main__":
    raise SystemExit(main())
