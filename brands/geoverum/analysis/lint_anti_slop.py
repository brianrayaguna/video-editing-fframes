#!/usr/bin/env python3
"""Automated Anti-AI-Slop Linter for Geoverum episode crates.

Enforces `brands/geoverum/playbooks/EDITORIAL_CRAFT_AND_ANTI_SLOP.md` mechanically using a
string-safe Rust comment stripper and multiline SVG tag scanner.

Usage:
    python3 brands/geoverum/analysis/lint_anti_slop.py productions/<episode> [--json]
    python3 brands/geoverum/analysis/lint_anti_slop.py --self-test
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import sys

SYMBOL_RULES: list[tuple[str, re.Pattern[str], str]] = [
    (
        "NO_BOXED_PILLS",
        re.compile(r"\brender_telemetry_pill\b"),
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
        re.compile(r"\brender_archival_page_peel\b"),
        "Small floating paper/decree card overlay pasted over the map detected. Use full-bleed 1080x1920 `render_full_bleed_archival_page_swipe` and naked PT Serif typography directly on the map instead.",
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

TAG_RULES: list[tuple[str, re.Pattern[str], str]] = [
    (
        "NO_BOXED_PILLS",
        re.compile(r"<rect\b[^>]*\brx=\"(?:8|10|12|14|16|20|999)\"[^>]*\bstroke=|<rect\b[^>]*\bstroke=[^>]*\brx=\"(?:8|10|12|14|16|20|999)\""),
        "Boxed rounded pill/card with border stroke detected (AI Slop). Use naked Montserrat typography with soft tinted drop shadow or 3-octave Deep Glow instead.",
    ),
    (
        "NO_FLOATING_PAPER_CARDS",
        re.compile(r"<rect\b[^>]*fill=\{?colors::ARCHIVAL_PAPER_BG\}?[^>]*width=\"(?:[4-8]\d\d)\"|<rect\b[^>]*width=\"(?:[4-8]\d\d)\"[^>]*fill=\{?colors::ARCHIVAL_PAPER_BG\}?"),
        "Small floating paper/decree card overlay pasted over the map detected. Use full-bleed 1080x1920 `render_full_bleed_archival_page_swipe` and naked PT Serif typography directly on the map instead.",
    ),
    (
        "NO_CARTOON_TEXT_OUTLINE",
        re.compile(r"<text\b[^>]*\bstroke-width=\"(?:[6-9]|[1-9]\d)(?:\.\d+)?\""),
        "Thick cartoon text outline (stroke-width >= 6px) detected. Use Tonal-In-Fill typography, calibrated soft tinted double drop shadow, or 3-octave Deep Glow instead.",
    ),
    (
        "NO_DARK_SMUDGE_BACKING",
        re.compile(
            r"<ellipse\b[^>]*\bfill=\"(?:#[0-2][0-9a-fA-F][0-2][0-9a-fA-F][0-2][0-9a-fA-F]|black)\"[^>]*\bfilter=\"url\(#geo-glow"
            r"|<ellipse\b[^>]*\bfilter=\"url\(#geo-glow[^>]*\bfill=\"(?:#[0-2][0-9a-fA-F][0-2][0-9a-fA-F][0-2][0-9a-fA-F]|black)\""
        ),
        "Dark blurred oval smudge backing behind titles detected. Deepen the underlying map grade and use clean naked typography with calibrated drop shadow instead.",
    ),
    (
        "NO_ARCHIVAL_TITLE_DIVIDER",
        re.compile(
            r"<line\b[^>]*\bstroke=(?:\"(?:#f0e2c2|#f5e8cc|#e8d8b8)\"|\{?colors::ARCHIVAL_CREAM\}?)"
        ),
        "Decorative cream horizontal divider rule on archival title detected. Omit decorative rules and let clean typographic hierarchy carry the frame.",
    ),
]

_SPATIAL_TARGET_RE = re.compile(
    r"\b(?:x|y|dx|dy|pos|pos_x|pos_y|tx|ty|cx|cy|translate|translate_x|translate_y|scale|offset|offset_x|offset_y|pan|zoom)\b",
    re.IGNORECASE,
)
_NON_SPATIAL_ALLOW_RE = re.compile(
    r"\b(?:rot|rot_deg|rotation|angle|progress|opacity|alpha|hue|ticker|phase|spin)\b",
    re.IGNORECASE,
)
_LINEAR_EASING_RE = re.compile(r"\bEasing::Linear\b")
_TIMELINE_CTX_RE = re.compile(r"\btimeline!\s*\(|\bKeyFrame\b|\banimate\s*\(")


def strip_rust_comments(src: str) -> str:
    """Strip Rust `//` and nested `/* ... */` comments outside string/char literals while preserving line numbers."""
    out: list[str] = []
    n = len(src)
    i = 0
    while i < n:
        ch = src[i]

        # Raw string literal: r"..." or r#"..."# (and br#"..."#)
        if (ch == "r" or (ch == "b" and i + 1 < n and src[i + 1] == "r")) and (
            i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_")
        ):
            j = i + (2 if ch == "b" else 1)
            hashes = 0
            while j < n and src[j] == "#":
                hashes += 1
                j += 1
            if j < n and src[j] == '"':
                out.append(src[i : j + 1])
                i = j + 1
                end_seq = '"' + ("#" * hashes)
                end_idx = src.find(end_seq, i)
                if end_idx == -1:
                    out.append(src[i:])
                    break
                out.append(src[i : end_idx + len(end_seq)])
                i = end_idx + len(end_seq)
                continue

        # Normal string literal "..."
        if ch == '"':
            out.append(ch)
            i += 1
            while i < n:
                c = src[i]
                out.append(c)
                if c == "\\" and i + 1 < n:
                    out.append(src[i + 1])
                    i += 2
                    continue
                i += 1
                if c == '"':
                    break
            continue

        # Char literal ('x' or '\n') — avoid eating Rust lifetimes like &'a str
        if ch == "'":
            if i + 2 < n and src[i + 1] != "\\" and src[i + 2] == "'":
                out.append(src[i : i + 3])
                i += 3
                continue
            if i + 3 < n and src[i + 1] == "\\" and src[i + 3] == "'":
                out.append(src[i : i + 4])
                i += 4
                continue

        # Line comment //
        if ch == "/" and i + 1 < n and src[i + 1] == "/":
            i += 2
            while i < n and src[i] != "\n":
                i += 1
            continue

        # Nested block comment /* ... */
        if ch == "/" and i + 1 < n and src[i + 1] == "*":
            depth = 1
            i += 2
            while i < n and depth > 0:
                if src[i] == "/" and i + 1 < n and src[i + 1] == "*":
                    depth += 1
                    i += 2
                elif src[i] == "*" and i + 1 < n and src[i + 1] == "/":
                    depth -= 1
                    i += 2
                else:
                    if src[i] == "\n":
                        out.append("\n")
                    i += 1
            continue

        out.append(ch)
        i += 1

    return "".join(out)


def extract_svg_tags(src: str) -> list[tuple[int, str]]:
    """Extract lowercase SVG `<tag ...>` elements across multiple lines with their starting line number."""
    tags: list[tuple[int, str]] = []
    n = len(src)
    i = 0
    lineno = 1

    while i < n:
        ch = src[i]
        if ch == "\n":
            lineno += 1
            i += 1
            continue

        # SVG tags start with `<` followed by a lowercase ASCII letter (excludes Rust generics like Vec<T>)
        if ch == "<" and i + 1 < n and "a" <= src[i + 1] <= "z":
            start_line = lineno
            j = i + 1
            while j < n and (src[j].isalnum() or src[j] in ("-", "_")):
                j += 1
            if j < n and src[j] in (" ", "\t", "\n", "\r", "/", ">"):
                brace_depth = 0
                in_quote = False
                k = j
                tag_lines = 0
                found_end = False
                while k < n:
                    c = src[k]
                    if c == "\n":
                        tag_lines += 1
                    if in_quote:
                        if c == "\\" and k + 1 < n:
                            if src[k + 1] == "\n":
                                tag_lines += 1
                            k += 2
                            continue
                        if c == '"':
                            in_quote = False
                    else:
                        if c == '"':
                            in_quote = True
                        elif c == "{":
                            brace_depth += 1
                        elif c == "}":
                            brace_depth = max(0, brace_depth - 1)
                        elif c == ">" and brace_depth == 0:
                            found_end = True
                            k += 1
                            break
                        elif c == ";" and brace_depth == 0:
                            break
                    k += 1
                if found_end:
                    normalized = re.sub(r"\s+", " ", src[i:k]).strip()
                    tags.append((start_line, normalized))
                    lineno += tag_lines
                    i = k
                    continue
        i += 1

    return tags


def _check_linear_spatial_easing(cleaned: str, rs_file: pathlib.Path) -> list[tuple[pathlib.Path, int, str, str]]:
    findings: list[tuple[pathlib.Path, int, str, str]] = []
    for m in _LINEAR_EASING_RE.finditer(cleaned):
        pos = m.start()
        stmt_start = max(
            cleaned.rfind(";", 0, pos),
            cleaned.rfind("{", 0, pos),
            cleaned.rfind("}", 0, pos),
        ) + 1
        semi_end = cleaned.find(";", pos)
        brace_end = cleaned.find("}", pos)
        candidates = [c for c in (semi_end, brace_end) if c != -1]
        stmt_end = min(candidates) if candidates else len(cleaned)
        stmt = cleaned[stmt_start:stmt_end]
        if not _TIMELINE_CTX_RE.search(stmt):
            continue
        if _NON_SPATIAL_ALLOW_RE.search(stmt):
            continue
        if _SPATIAL_TARGET_RE.search(stmt):
            lineno = cleaned.count("\n", 0, pos) + 1
            findings.append((
                rs_file,
                lineno,
                "NO_LINEAR_SPATIAL_EASING",
                "Easing::Linear applied to spatial translate/scale/x/y motion (robotic AI slop). Use ease-out/in-out or critically-damped springs for spatial moves.",
            ))
    return findings


def lint_source_text(text: str, rs_file: pathlib.Path) -> list[tuple[pathlib.Path, int, str, str]]:
    cleaned = strip_rust_comments(text)
    violations: list[tuple[pathlib.Path, int, str, str]] = []
    seen: set[tuple[int, str]] = set()

    for lineno, line in enumerate(cleaned.splitlines(), start=1):
        for rule_id, pattern, message in SYMBOL_RULES:
            if pattern.search(line):
                key = (lineno, rule_id)
                if key not in seen:
                    seen.add(key)
                    violations.append((rs_file, lineno, rule_id, message))

    for start_line, tag in extract_svg_tags(cleaned):
        for rule_id, pattern, message in TAG_RULES:
            if pattern.search(tag):
                key = (start_line, rule_id)
                if key not in seen:
                    seen.add(key)
                    violations.append((rs_file, start_line, rule_id, message))

    for item in _check_linear_spatial_easing(cleaned, rs_file):
        key = (item[1], item[2])
        if key not in seen:
            seen.add(key)
            violations.append(item)

    violations.sort(key=lambda v: (v[1], v[2]))
    return violations


def run_self_test() -> int:
    dummy = pathlib.Path("episode/src/lib.rs")

    # 1. Multiline <text ... stroke-width="8">
    ml_text = (
        'fn f() {\n'
        '    svgr!(\n'
        '        <text\n'
        '            x="540"\n'
        '            stroke-width="8">\n'
        '            {"Hi"}\n'
        '        </text>\n'
        '    )\n'
        '}\n'
    )
    v1 = lint_source_text(ml_text, dummy)
    assert any(r == "NO_CARTOON_TEXT_OUTLINE" and ln == 3 for _, ln, r, _ in v1), f"got {v1}"

    # 2. Multiline <rect rx="12" ... stroke="#00ffff" />
    ml_pill = (
        'svgr!(\n'
        '    <rect\n'
        '        rx="12"\n'
        '        fill="#07131a"\n'
        '        stroke="#00ffff" />\n'
        ')\n'
    )
    v2 = lint_source_text(ml_pill, dummy)
    assert any(r == "NO_BOXED_PILLS" and ln == 2 for _, ln, r, _ in v2), f"got {v2}"

    # 3. URL containing // inside xmlns="..." must NOT corrupt following tag (Review Focus #3)
    url_src = (
        'svgr!(\n'
        '    <svg xmlns="http://www.w3.org/2000/svg" width="1080" height="1920">\n'
        '        <text\n'
        '            x="540"\n'
        '            stroke-width="8">{"X"}</text>\n'
        '    </svg>\n'
        ')\n'
    )
    v3 = lint_source_text(url_src, dummy)
    assert any(r == "NO_CARTOON_TEXT_OUTLINE" and ln == 3 for _, ln, r, _ in v3), f"got {v3}"

    # 4. Comments must NOT trigger violations (including nested block comments & Rust lifetimes)
    commented = (
        '// <text stroke-width="10">{"X"}</text>\n'
        '/* outer /* render_drone_hud() */ still comment */\n'
        "fn render<'a>(s: &'a str) -> &'a str { s }\n"
    )
    assert lint_source_text(commented, dummy) == [], f"false positive on comments: {lint_source_text(commented, dummy)}"

    # 5. NO_LINEAR_SPATIAL_EASING flags spatial timeline! but allows rotation/progress
    bad_lin = 'let x = frame.animate(timeline!(0.0 => 100.0, Easing::Linear));\n'
    good_lin = 'let rot_deg = frame.animate(timeline!(0.0 => 360.0, Easing::Linear));\n'
    v5_bad = lint_source_text(bad_lin, dummy)
    v5_good = lint_source_text(good_lin, dummy)
    assert any(r == "NO_LINEAR_SPATIAL_EASING" for _, _, r, _ in v5_bad), f"missed linear spatial: {v5_bad}"
    assert v5_good == [], f"false positive on rot_deg linear: {v5_good}"

    # 6. Preceding unrelated alpha/opacity variable must NOT suppress NO_LINEAR_SPATIAL_EASING
    masked_lin = 'let alpha = 1.0;\nlet x = frame.animate(timeline!(0.0 => 100.0, Easing::Linear));\n'
    v6 = lint_source_text(masked_lin, dummy)
    assert any(r == "NO_LINEAR_SPATIAL_EASING" for _, _, r, _ in v6), f"alpha masked linear spatial: {v6}"

    # 7. Dark smudge oval backing & archival cream title divider rules
    smudge_src = (
        'svgr!(\n'
        '    <ellipse cx="540" cy="480" rx="340" ry="120" fill="#18120c" filter="url(#geo-glow-wide)" />\n'
        '    <line x1="260" y1="540" x2="820" y2="540" stroke="#f0e2c2" stroke-width="2" />\n'
        ')\n'
    )
    v7 = lint_source_text(smudge_src, dummy)
    assert any(r == "NO_DARK_SMUDGE_BACKING" and ln == 2 for _, ln, r, _ in v7), f"missed smudge: {v7}"
    assert any(r == "NO_ARCHIVAL_TITLE_DIVIDER" and ln == 3 for _, ln, r, _ in v7), f"missed divider: {v7}"

    # Bright ambient glow ellipse & non-archival diagram lines must remain clean
    clean_halo = (
        'svgr!(\n'
        '    <ellipse cx="540" cy="480" rx="220" ry="90" fill="#00d4ff" filter="url(#geo-glow-wide)" />\n'
        '    <line x1="200" y1="600" x2="800" y2="600" stroke="#ffffff" stroke-width="2" />\n'
        ')\n'
    )
    assert lint_source_text(clean_halo, dummy) == [], f"false positive on clean halo/line: {lint_source_text(clean_halo, dummy)}"

    print("SELF-TEST PASS: all multiline, comment-safe, archival, and spatial-easing lint rules verified.")
    return 0


def collect_directory_violations(target: pathlib.Path) -> tuple[int, list[tuple[pathlib.Path, int, str, str]]]:
    if target.is_file() and target.suffix == ".rs":
        rs_files = [target]
    elif (target / "src").is_dir():
        rs_files = sorted((target / "src").rglob("*.rs"))
    elif target.is_dir():
        rs_files = sorted(target.rglob("*.rs"))
        if not rs_files:
            print(f"ERROR: no .rs files found in {target}", file=sys.stderr)
            return 2, []
    else:
        print(f"ERROR: {target} does not exist", file=sys.stderr)
        return 2, []

    violations: list[tuple[pathlib.Path, int, str, str]] = []
    for rs_file in rs_files:
        if rs_file.name == "map_data.rs" or (target.name == "kit" and rs_file.name == "tokens.rs"):
            continue
        text = rs_file.read_text(encoding="utf-8")
        violations.extend(lint_source_text(text, rs_file))
    return (1 if violations else 0), violations


def lint_directory(target: pathlib.Path, json_out: bool = False) -> int:
    rc, violations = collect_directory_violations(target)
    if rc == 2:
        return 2

    if json_out:
        payload = {
            "target": str(target),
            "status": "FAIL" if violations else "PASS",
            "violations": [
                {"rule": rule_id, "path": str(path), "line": lineno, "message": message}
                for path, lineno, rule_id, message in violations
            ],
        }
        print(json.dumps(payload, indent=2))
        return 1 if violations else 0

    if violations:
        print(f"FAIL: {len(violations)} Geoverum Anti-AI-Slop violation(s) found in {target}:\n")
        for path, lineno, rule_id, message in violations:
            print(f"  [{rule_id}] {path}:{lineno}\n      {message}")
        return 1

    print(f"PASS: 0 Geoverum Anti-AI-Slop violations in {target}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Geoverum Anti-AI-Slop static linter.")
    parser.add_argument("targets", nargs="*", type=pathlib.Path, help="Episode crate directories to lint")
    parser.add_argument("--json", action="store_true", help="Emit JSON output")
    parser.add_argument("--self-test", action="store_true", help="Run built-in unit self-test suite")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()
    if not args.targets:
        parser.error("Provide at least one <episode_dir> or --self-test")

    if args.json and len(args.targets) > 1:
        all_v = []
        rc = 0
        for t in args.targets:
            trc, tv = collect_directory_violations(t)
            rc |= trc
            all_v.extend(
                {"rule": r, "path": str(p), "line": ln, "message": msg}
                for p, ln, r, msg in tv
            )
        print(json.dumps({"status": "FAIL" if all_v else "PASS", "violations": all_v}, indent=2))
        return 1 if rc else 0

    rc = 0
    for target in args.targets:
        rc |= lint_directory(target, json_out=args.json)
    return 1 if rc else 0


if __name__ == "__main__":
    raise SystemExit(main())
