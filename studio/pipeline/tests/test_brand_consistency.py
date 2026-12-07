#!/usr/bin/env python3
"""Cross-contract anti-contradiction tests and unit tests for asset_gate, telemetry_gate, and directing SSOT."""

from __future__ import annotations

import json
import re
import struct
import sys
import tempfile
import unittest
import zlib
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline import asset_gate, brand, orchestrator, telemetry_gate, visual_ledger, voice_align


def _make_minimal_png(path: Path, *, width: int = 8, height: int = 8, color_type: int = 6) -> None:
    """Write a valid minimal PNG with chosen color_type (2=RGB, 6=RGBA) using stdlib only."""
    def chunk(ctype: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(ctype + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + ctype + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, color_type, 0, 0, 0)
    bpp = 4 if color_type == 6 else 3
    raw_scanlines = b"".join(b"\x00" + (b"\x00" * (width * bpp)) for _ in range(height))
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw_scanlines)) + chunk(b"IEND", b"")
    path.write_bytes(png)


class GeoverumConsistencyTests(unittest.TestCase):
    """Guarantees zero drift between brand.json, DIRECTING.md, README.md, kit/, and assets/fonts/MANIFEST.json."""

    def test_geoverum_fonts_exist_in_manifest_with_required_styles(self) -> None:
        manifest = json.loads((REPO_ROOT / "assets/fonts/MANIFEST.json").read_text(encoding="utf-8"))
        by_family: dict[str, set[str]] = {}
        for entry in manifest["fonts"]:
            styles = {str(f["style"]) for f in entry["files"]}
            by_family.setdefault(entry["family"], set()).update(styles)

        theme_rs = (REPO_ROOT / "brands/geoverum/kit/src/theme.rs").read_text(encoding="utf-8")
        font_consts = dict(re.findall(r'pub const (\w+_FONT): &str = "([^"]+)";', theme_rs))
        self.assertGreaterEqual(len(font_consts), 4, f"Expected font constants in theme.rs, got {font_consts}")

        for const_name, family in font_consts.items():
            self.assertIn(family, by_family, f"{const_name}={family!r} missing from assets/fonts/MANIFEST.json")
            if "ANNOTATION" in const_name or "ITALIC" in const_name:
                self.assertIn("italic", by_family[family], f"{const_name}={family!r} lacks italic style in MANIFEST.json")

    def test_geoverum_kit_stroke_cap_matches_brand_json_and_zero_text_violations(self) -> None:
        g = brand.load_brand("geoverum", repo_root=REPO_ROOT)
        max_stroke = g.directing.max_stroke_px
        self.assertIsNotNone(max_stroke)
        assert max_stroke is not None

        theme_rs = (REPO_ROOT / "brands/geoverum/kit/src/theme.rs").read_text(encoding="utf-8")
        m = re.search(r"pub const MAX_STROKE_PX: f32 = ([0-9.]+);", theme_rs)
        self.assertIsNotNone(m, "MAX_STROKE_PX constant missing from theme.rs")
        assert m is not None
        self.assertAlmostEqual(float(m.group(1)), max_stroke, places=3)

        # Ensure no hardcoded text stroke-width literal in kit exceeds MAX_STROKE_PX
        for rs_file in (REPO_ROOT / "brands/geoverum/kit/src").glob("*.rs"):
            src = rs_file.read_text(encoding="utf-8")
            for text_block in re.findall(r"<text\b[^>]*>", src, flags=re.DOTALL):
                for sw_match in re.findall(r'stroke-width="([0-9.]+)"', text_block):
                    self.assertLessEqual(
                        float(sw_match),
                        max_stroke,
                        f"{rs_file.name} has <text stroke-width=\"{sw_match}\"> > {max_stroke}",
                    )

    def test_geoverum_docs_match_brand_json_and_adr_0002(self) -> None:
        g = brand.load_brand("geoverum", repo_root=REPO_ROOT)
        directing = (REPO_ROOT / "brands/geoverum/DIRECTING.md").read_text(encoding="utf-8")
        readme = (REPO_ROOT / "brands/geoverum/README.md").read_text(encoding="utf-8")

        # ADR-0002: DIRECTING.md must never embed fragile Rust symbol paths
        self.assertNotIn("geoverum_kit::", directing)
        self.assertIn(f"{int(g.wpm_range[0])}–{int(g.wpm_range[1])} WPM", directing)
        self.assertIn(f"{int(g.wpm_range[0])}–{int(g.wpm_range[1])} WPM", readme)

        assert g.directing.subtitle_words_range is not None
        lo_w, hi_w = g.directing.subtitle_words_range
        self.assertIn(f"{lo_w}–{hi_w} words", directing)
        self.assertIn(f"{lo_w}–{hi_w} words", readme)

        # Every canonical Visual Ledger token in brand.json must be documented in DIRECTING.md
        for facet, tokens in g.variety.tracked_facet_vocab.items():
            for tok in tokens:
                self.assertIn(tok, directing, f"Canonical {facet} token '{tok}' missing from DIRECTING.md")

        # Deleted PowerPoint/slop widgets must not linger in README.md
        for removed in (
            "blueprint_grid_stage",
            "cutout_specimen_card",
            "parchment_scroll_card",
            "mercury_thermometer_callout",
            "language_callout_badge",
        ):
            self.assertNotIn(removed, readme, f"Stale deleted widget '{removed}' still listed in README.md")


class AssetGateTests(unittest.TestCase):
    def test_rejects_bbox_rectangle_geojson_and_non_alpha_prop(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            ep_dir = Path(td)
            media = ep_dir / "media"
            media.mkdir()

            # 4-corner axis-aligned rectangle placeholder (like boxy Alberta)
            bad_geo = media / "alberta_box.geojson"
            bad_geo.write_text(
                json.dumps({
                    "type": "Feature",
                    "geometry": {
                        "type": "Polygon",
                        "coordinates": [[
                            [-120.0, 49.0],
                            [-110.0, 49.0],
                            [-110.0, 60.0],
                            [-120.0, 60.0],
                            [-120.0, 49.0],
                        ]],
                    },
                    "properties": {"name": "Alberta"},
                }),
                encoding="utf-8",
            )
            bad_png = media / "fan_opaque.png"
            _make_minimal_png(bad_png, color_type=2)  # RGB without alpha

            bp = {
                "brand": "geoverum",
                "asset_manifest": [
                    {"id": "alberta", "kind": "geojson", "path": "media/alberta_box.geojson", "license": "public"},
                    {"id": "fan", "kind": "prop", "path": "media/fan_opaque.png", "license": "generated"},
                    {"id": "missing", "kind": "prop", "path": "media/nope.png", "license": "generated"},
                ],
            }
            rep = asset_gate.evaluate_asset_manifest(bp, target_dir=ep_dir, brand="geoverum", repo_root=REPO_ROOT)
            self.assertEqual(rep["status"], "FAIL", rep)
            rules = {f["rule"] for f in rep["findings"]}
            self.assertEqual(rules, {"ASSET_GEOJSON_BBOX_RECT", "ASSET_PROP_MISSING_ALPHA", "ASSET_MANIFEST_MISSING_FILE"})

    def test_accepts_real_geojson_polygon_and_rgba_prop(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            ep_dir = Path(td)
            media = ep_dir / "media"
            media.mkdir()

            real_geo = media / "caspian.geojson"
            real_geo.write_text(
                json.dumps({
                    "type": "Polygon",
                    "coordinates": [[
                        [49.5, 45.2],
                        [51.1, 46.8],
                        [53.4, 44.1],
                        [53.9, 39.8],
                        [52.3, 37.1],
                        [49.1, 37.5],
                        [48.2, 41.3],
                        [49.5, 45.2],
                    ]],
                }),
                encoding="utf-8",
            )
            good_png = media / "padlock.png"
            _make_minimal_png(good_png, color_type=6)  # RGBA

            bp = {
                "brand": "geoverum",
                "asset_manifest": [
                    {"id": "caspian", "kind": "geojson", "path": "media/caspian.geojson", "license": "Natural Earth"},
                    {"id": "padlock", "kind": "prop", "path": "media/padlock.png", "license": "generated"},
                ],
            }
            rep = asset_gate.evaluate_asset_manifest(bp, target_dir=ep_dir, brand="geoverum", repo_root=REPO_ROOT)
            self.assertEqual(rep["status"], "PASS", rep)
            self.assertEqual(rep["assets_checked"], 2)


class TelemetryAndDirectingIntegrationTests(unittest.TestCase):
    def test_geoverum_telemetry_gate_rejects_flat_slideshow_and_passes_kinetic_video(self) -> None:
        bad_vis = {
            "cam_jerk_hold_median": 0.02,
            "motion_mad_mean": 5.69,
            "motion_mad_median": 1.64,
            "low_motion_pct": 55.6,
            "max_static_run_s": 9.0,
            "hard_cuts_count": 0,
        }
        r_bad = telemetry_gate.evaluate_telemetry_gate(
            bad_vis, None, allow_no_audio=True, brand="geoverum", repo_root=REPO_ROOT
        )
        self.assertEqual(r_bad["status"], "FAIL", r_bad)
        failed_metrics = {f["metric"] for f in r_bad["hard_failures"]}
        self.assertTrue({"motion_mad_mean", "motion_mad_median", "low_motion_pct", "max_static_run_s"} <= failed_metrics)

        good_vis = {
            "cam_jerk_hold_median": 0.02,
            "motion_mad_mean": 11.76,
            "motion_mad_median": 8.99,
            "low_motion_pct": 6.7,
            "max_static_run_s": 1.25,
            "hard_cuts_count": 2,
        }
        r_good = telemetry_gate.evaluate_telemetry_gate(
            good_vis, None, allow_no_audio=True, brand="geoverum", repo_root=REPO_ROOT
        )
        self.assertEqual(r_good["status"], "PASS", r_good)

    def test_voice_align_honors_geoverum_subtitle_words_range(self) -> None:
        words = [
            {"text": "So", "start": 0.0, "end": 0.25},
            {"text": "London", "start": 0.65, "end": 0.95},
            {"text": "stays", "start": 1.0, "end": 1.25},
            {"text": "warm", "start": 1.3, "end": 1.6},
        ]
        # 1-word cue is valid under Geoverum's [1, 4] contract
        cues = [
            {"start": 0.0, "end": 0.25, "words": [words[0]]},
            {"start": 0.65, "end": 1.6, "words": words[1:]},
        ]
        qc = voice_align.evaluate_voice_qc(cues, words, brand="geoverum", repo_root=REPO_ROOT, wpm_min=60, wpm_max=300)
        self.assertEqual(qc["status"], "PASS", qc)

    def test_visual_ledger_flags_non_canonical_geoverum_facet_token(self) -> None:
        bp = {
            "episode_id": "geoverum-ep001-test",
            "brand": "geoverum",
            "visual_signature": {
                "dominant_hex": "#083848",
                "accent_hex": "#FFEE00",
                "palette_family": "midnight_teal",
                "visual_treatment": "satellite_atlas",
                "hook_mechanic": "invented_random_synonym",
                "pacing_archetype": "front_loaded_wave",
                "structural_motif": "continuous_atlas_glide",
            },
        }
        g = brand.load_brand("geoverum", repo_root=REPO_ROOT)
        rep = visual_ledger.check_variety(bp, g, repo_root=REPO_ROOT)
        self.assertEqual(rep["status"], "ADVISORY", rep)
        self.assertTrue(any(a["code"] == "LEDGER_UNKNOWN_FACET_TOKEN" for a in rep["advisories"]), rep)

    def test_orchestrator_wires_asset_gate_and_telemetry_gate_for_geoverum(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            plan = orchestrator.build_dag_plan(
                target_dir=p / "ep",
                spec_path=p / "episode_blueprint.json",
                out_dir=p / "out",
                mp4_path=p / "final.mp4",
                brand="geoverum",
                repo_root=REPO_ROOT,
            )
            stage_names = [[n["name"] for n in st] for st in plan]
            self.assertIn("asset_gate", stage_names[1], stage_names)
            self.assertIn("telemetry_gate", stage_names[4], stage_names)
            critic_cmd = plan[5][0]["cmd"]
            self.assertIn("--telemetry-report", critic_cmd)


if __name__ == "__main__":
    unittest.main()
