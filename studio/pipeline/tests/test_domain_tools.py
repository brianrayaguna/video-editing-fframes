#!/usr/bin/env python3
"""Tests for the neutral Studio Domain Tools (cartography & telemetry) CLI seam."""

from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[3]


class CartographyDomainToolsTests(unittest.TestCase):
    def test_cartography_tools_live_in_studio_and_pass_offline_self_test(self) -> None:
        fetch_script = REPO_ROOT / "studio" / "tools" / "cartography" / "fetch_hd_map.py"
        map_baker_dir = REPO_ROOT / "studio" / "tools" / "cartography" / "map_baker"

        self.assertTrue(fetch_script.is_file(), f"Missing {fetch_script}")
        self.assertTrue((map_baker_dir / "Cargo.toml").is_file())
        self.assertTrue((map_baker_dir / "Cargo.lock").is_file())
        self.assertTrue((map_baker_dir / ".cargo" / "config.toml").is_file())
        self.assertTrue((map_baker_dir / ".gitignore").is_file())
        self.assertTrue((map_baker_dir / "src" / "main.rs").is_file())
        self.assertTrue((map_baker_dir / "README.md").is_file())
        self.assertFalse((REPO_ROOT / "brands" / "geoverum" / "tools").exists())

        proc = subprocess.run(
            [sys.executable, str(fetch_script), "--self-test"],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("SELF-TEST PASS", proc.stdout)

        fetch_src = fetch_script.read_text(encoding="utf-8")
        self.assertIn(
            'USER_AGENT = "FFramesStudioCartography/2.0 (+https://github.com/brianrayaguna/video-editing-fframes)"',
            fetch_src,
        )
        self.assertIn('prefix="fframes_tiles_"', fetch_src)
        self.assertNotIn("geoverum", fetch_src.lower())

        cargo_toml = (map_baker_dir / "Cargo.toml").read_text(encoding="utf-8")
        self.assertIn('name = "fframes-map-baker"', cargo_toml)
        self.assertNotIn("geoverum", cargo_toml.lower())

        main_rs = (map_baker_dir / "src" / "main.rs").read_text(encoding="utf-8")
        self.assertIn("fframes-map-baker", main_rs)
        self.assertNotIn("geoverum", main_rs.lower())

        readme_md = (map_baker_dir / "README.md").read_text(encoding="utf-8")
        self.assertIn("fframes-map-baker", readme_md)
        self.assertIn("studio/tools/cartography/map_baker", readme_md)
        self.assertNotIn("geoverum", readme_md.lower())

        expected_styles = {
            "editorial_dark.json": "Editorial Dark",
            "editorial_night.json": "Editorial Night",
            "editorial_paper.json": "Editorial Paper",
        }
        for filename, expected_name in expected_styles.items():
            style = json.loads((map_baker_dir / "styles" / filename).read_text(encoding="utf-8"))
            self.assertEqual(style["name"], expected_name)

        root_cargo = (REPO_ROOT / "Cargo.toml").read_text(encoding="utf-8")
        self.assertIn('exclude = ["productions", "studio/tools/cartography/map_baker"]', root_cargo)
        self.assertNotIn("brands/geoverum/tools/map_baker", root_cargo)


class TelemetryDomainToolTests(unittest.TestCase):
    def test_telemetry_analyzer_lives_in_studio_is_brand_neutral_and_passes_self_test(self) -> None:
        script = REPO_ROOT / "studio" / "tools" / "telemetry" / "analyze_samples.py"
        self.assertTrue(script.is_file(), f"Missing {script}")
        self.assertFalse((REPO_ROOT / "brands" / "geoverum" / "analysis").exists())

        src = script.read_text(encoding="utf-8")
        self.assertNotIn("geoverum", src.lower())
        self.assertNotIn("parents[3]", src)

        proc = subprocess.run(
            [sys.executable, str(script), "--self-test"],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("SELF-TEST PASS", proc.stdout)

    def test_telemetry_repo_root_discovery_and_declarative_guardrails(self) -> None:
        script = REPO_ROOT / "studio" / "tools" / "telemetry" / "analyze_samples.py"
        spec = importlib.util.spec_from_file_location("studio_analyze_samples", script)
        self.assertIsNotNone(spec)
        assert spec is not None and spec.loader is not None
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)

        self.assertEqual(mod.REPO_ROOT, REPO_ROOT)

        with tempfile.TemporaryDirectory() as td:
            fake_root = Path(td) / "workspace"
            (fake_root / "studio" / "pipeline").mkdir(parents=True)
            nested = fake_root / "studio" / "tools" / "telemetry" / "deep"
            nested.mkdir(parents=True)
            self.assertEqual(mod.discover_repo_root(nested), fake_root.resolve())

        ideal_vis = {
            "luma_mean_avg": 90.0,
            "sat_mean_avg": 0.55,
            "vignette_falloff_pct": 14.0,
            "pattern_interrupt_median_s": 2.0,
            "cam_jerk_hold_median": 0.03,
        }
        ideal_aud = {
            "integrated_lufs": -18.0,
            "true_peak_dbfs": -1.6,
            "ducking_lowmid_delta_db": -18.0,
            "av_sync_best_lag_frames": -3,
        }

        neutral_res = mod.evaluate_gate(ideal_vis, ideal_aud, guardrails=None)
        self.assertEqual(neutral_res["status"], "PASS", neutral_res)

        guardrails = {
            "hold_jerk_max_px_per_f2": 0.05,
            "pattern_interrupt_range_s": [1.4, 2.6],
            "luma_mean_range": [70.0, 120.0],
            "sat_mean_range": [0.45, 0.70],
            "vignette_falloff_range_pct": [10.0, 20.0],
            "lufs_target": -18.0,
            "true_peak_ceiling_dbfs": -1.5,
            "ducking_lowmid_target_db": -18.0,
            "stem_ducking_range_db": [-24.0, -4.0],
            "av_prelap_frames": -3.0,
            "stereo_phase_correlation_hard_min": -0.2,
            "stereo_phase_correlation_target_min": 0.2,
            "stereo_balance_max_abs_db": 2.5,
        }

        pass_res = mod.evaluate_gate(ideal_vis, ideal_aud, guardrails=guardrails)
        self.assertEqual(pass_res["status"], "PASS", pass_res)

        warn_res = mod.evaluate_gate(
            {**ideal_vis, "vignette_falloff_pct": 5.0},
            ideal_aud,
            guardrails=guardrails,
        )
        self.assertEqual(warn_res["status"], "WARN", warn_res)
        self.assertTrue(any(a["metric"] == "vignette_falloff_pct" for a in warn_res["advisories"]))

        fail_res = mod.evaluate_gate(
            {**ideal_vis, "cam_jerk_hold_median": 0.10},
            ideal_aud,
            guardrails=guardrails,
        )
        self.assertEqual(fail_res["status"], "FAIL", fail_res)
        self.assertTrue(any(f["metric"] == "cam_jerk_hold_median" for f in fail_res["hard_failures"]))

        no_audio_ok = mod.evaluate_gate(ideal_vis, None, guardrails=guardrails, allow_no_audio=True)
        self.assertEqual(no_audio_ok["status"], "PASS", no_audio_ok)

        # Registered Brand guardrails flow directly into evaluate_gate (social -14 LUFS & Netflix -27 LUFS / -2.0 dBTP)
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            for slug, profile in (("social_ch", "social_youtube"), ("netflix_ch", "netflix")):
                bdir = root / "brands" / slug
                bdir.mkdir(parents=True)
                (bdir / "brand.json").write_text(
                    json.dumps({
                        "schema_version": 1,
                        "brand_id": slug,
                        "display_name": slug.title(),
                        "format": {"aspect_ratio": "9:16", "width": 1080, "height": 1920, "fps": 30},
                        "audio": {"loudness_profile": profile, "audio_prelap_f": -3.0},
                        "pacing": {"wpm_range": [140.0, 200.0]},
                        "editorial": {"voice": "Clear.", "anti_slop_rules": []},
                    }),
                    encoding="utf-8",
                )

            social_ok = mod.evaluate_gate(
                ideal_vis,
                {**ideal_aud, "integrated_lufs": -14.0, "true_peak_dbfs": -1.2},
                brand="social_ch",
                repo_root=root,
            )
            self.assertEqual(social_ok["status"], "PASS", social_ok)
            self.assertEqual(social_ok["brand"], "social_ch")

            social_too_quiet = mod.evaluate_gate(
                ideal_vis,
                {**ideal_aud, "integrated_lufs": -18.0, "true_peak_dbfs": -1.2},
                brand="social_ch",
                repo_root=root,
            )
            self.assertEqual(social_too_quiet["status"], "FAIL", social_too_quiet)
            self.assertTrue(
                any(f["rule"] == "integrated_lufs" and f["metric"] == "integrated_lufs" and f.get("detail") for f in social_too_quiet["hard_failures"])
            )

            netflix_hot_peak = mod.evaluate_gate(
                ideal_vis,
                {**ideal_aud, "integrated_lufs": -27.0, "true_peak_dbfs": -1.4},
                brand="netflix_ch",
                repo_root=root,
            )
            self.assertEqual(netflix_hot_peak["status"], "FAIL", netflix_hot_peak)
            self.assertTrue(any(f["rule"] == "true_peak_dbfs" for f in netflix_hot_peak["hard_failures"]))

    def test_telemetry_summarize_corpus_cli_emits_schema_valid_brand_corridor_and_brief(self) -> None:
        import json
        import tempfile

        script = REPO_ROOT / "studio" / "tools" / "telemetry" / "analyze_samples.py"
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            manifest_path = root / "corpus_manifest.json"
            samples = {}
            for idx in range(5):
                samples[f"ep00{idx + 1}"] = {
                    "slug": f"ep00{idx + 1}",
                    "width": 1920,
                    "height": 1080,
                    "fps": 30,
                    "duration_s": 55.0 + idx * 5.0,
                    "provenance": {"transcript_aligned": "unavailable", "stem_separated": "unavailable", "ocr_masked": "unavailable"},
                    "visual_summary": {
                        "pattern_interrupt_median_s": 2.4 + 0.1 * idx,
                        "interrupts_per_min": 22.0 + idx,
                        "median_shot_len_s": 2.5 + 0.1 * idx,
                        "shot_len_iqr_s": 0.8,
                        "hard_cuts_count": 20 + idx,
                        "gradual_transitions_count": 3,
                        "calm_hold_pct": 52.0,
                        "slow_drift_pct": 35.0,
                        "fast_swoosh_pct": 13.0,
                        "cam_speed_px_per_frame_median": 1.9,
                        "cam_jerk_hold_median": 0.11,
                        "top_palette_hex": [{"hex": "#1B2A4A", "hits": 30}],
                    },
                    "hook_summary": {"first_interrupt_s": 1.3},
                    "audio_summary": {
                        "integrated_lufs": -18.5 + 0.2 * idx,
                        "loudness_range_lu": 5.0,
                        "true_peak_dbfs": -1.4,
                        "stereo_phase_correlation_median": 0.90,
                        "ducking_lowmid_delta_db": -6.5,
                        "transients_per_sec": 0.75,
                        "av_sync_best_lag_frames": -3,
                    },
                    "speech_summary": None,
                }
            manifest_path.write_text(json.dumps({"brand": "doc-channel", "samples": samples}), encoding="utf-8")

            proc = subprocess.run(
                [sys.executable, str(script), "--summarize-corpus", str(manifest_path)],
                cwd=str(REPO_ROOT),
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, f"stderr:\n{proc.stderr}\nstdout:\n{proc.stdout}")

            summary = json.loads((root / "calibration_summary.json").read_text(encoding="utf-8"))
            brief = (root / "calibration_brief.md").read_text(encoding="utf-8")

            self.assertEqual(summary["sample_count"], 5)
            self.assertEqual(summary["confidence"], "high")
            self.assertEqual(summary["format_consensus"]["aspect_ratio"], "16:9")
            self.assertEqual(summary["visual_diversity"]["diversity_assessment"], "uniform_warning")
            self.assertEqual(summary["brand_json_corridor_suggestion"]["audio"]["loudness_profile"], "custom")
            self.assertIsNotNone(summary["brand_json_corridor_suggestion"]["audio"]["custom_loudness"])
            self.assertTrue(any("transcript" in w.lower() for w in summary["warnings"]))
            self.assertTrue(any("color diversity" in w.lower() for w in summary["warnings"]))
            self.assertIn("Layer 3 — Semantic & Editorial Review Worksheet", brief)
            self.assertIn("Cross-Video Oklab Visual Diversity", brief)


class JustfileDomainToolRecipesTests(unittest.TestCase):
    def test_justfile_references_only_studio_domain_tools_locations(self) -> None:
        justfile = (REPO_ROOT / "justfile").read_text(encoding="utf-8")
        self.assertNotIn("brands/geoverum/analysis", justfile)
        self.assertNotIn("brands/geoverum/tools", justfile)
        self.assertIn("python3 studio/tools/telemetry/analyze_samples.py --self-test", justfile)
        self.assertIn("python3 studio/tools/cartography/fetch_hd_map.py --self-test", justfile)
        self.assertIn("studio/tools/cartography/map_baker/Cargo.toml", justfile)
        self.assertIn("fetch-map *ARGS:", justfile)
        self.assertIn("analyze-reference *ARGS:", justfile)


if __name__ == "__main__":
    unittest.main()
