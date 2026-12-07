#!/usr/bin/env python3
"""Unit and integration tests for the brand-neutral studio pipeline (stdlib unittest)."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))


class VoiceAlignTests(unittest.TestCase):
    def _make_natural_words(self, count: int = 32, wpm: float = 192.0, add_breath: bool = True) -> list[dict]:
        """Generate natural variable-duration words (~192 WPM) with organic pauses."""
        base_dur = 60.0 / wpm
        pattern = [0.72, 1.18, 0.88, 1.32, 0.90]
        words: list[dict] = []
        t = 0.0
        for i in range(count):
            dur = round(base_dur * pattern[i % len(pattern)] * 0.86, 4)
            gap = 0.32 if (add_breath and i > 0 and i % 12 == 0) else 0.04
            start = round(t + gap, 4)
            end = round(start + dur, 4)
            words.append({"text": f"word{i}", "start": start, "end": end})
            t = end
        return words

    def test_voice_align_rejects_uniform_interpolation(self) -> None:
        from studio.pipeline import voice_align

        uniform = [
            {"text": f"w{i}", "start": round(i * 0.300, 4), "end": round((i + 1) * 0.300, 4)}
            for i in range(10)
        ]
        self.assertTrue(voice_align.detect_uniform_interpolation(uniform))
        cues = voice_align.slice_words_into_cues(uniform)
        qc = voice_align.evaluate_voice_qc(cues, uniform)
        self.assertEqual(qc["status"], "FAIL")
        self.assertTrue(any(f["rule"] == "uniform_word_timing_interpolation" for f in qc["findings"]))

    def test_voice_align_enforces_wpm_phrase_len_punctuation_and_breath_pauses(self) -> None:
        from studio.pipeline import voice_align

        # Valid natural narration passes
        good_words = self._make_natural_words(count=36, wpm=175.0, add_breath=True)
        good_cues = voice_align.slice_words_into_cues(good_words)
        good_qc = voice_align.evaluate_voice_qc(good_cues, good_words)
        self.assertEqual(good_qc["status"], "PASS", good_qc)

        # Too slow (< 130 WPM neutral floor) fails narration_wpm_range
        slow_words = self._make_natural_words(count=24, wpm=105.0, add_breath=True)
        slow_qc = voice_align.evaluate_voice_qc(voice_align.slice_words_into_cues(slow_words), slow_words)
        self.assertTrue(any(f["rule"] == "narration_wpm_range" for f in slow_qc["findings"]), slow_qc)

        # Trailing period on cue fails no_trailing_period; '?' and '...' pass
        period_words = self._make_natural_words(count=18, wpm=175.0, add_breath=True)
        period_words[2]["text"] = "map."
        period_cues = voice_align.slice_words_into_cues(period_words, strip_trailing_period=False)
        period_qc = voice_align.evaluate_voice_qc(period_cues, period_words)
        self.assertTrue(any(f["rule"] == "no_trailing_period" for f in period_qc["findings"]), period_qc)

        q_words = self._make_natural_words(count=18, wpm=175.0, add_breath=True)
        q_words[2]["text"] = "why?"
        q_words[5]["text"] = "not..."
        q_cues = voice_align.slice_words_into_cues(q_words, strip_trailing_period=False)
        q_qc = voice_align.evaluate_voice_qc(q_cues, q_words)
        self.assertFalse(any(f["rule"] == "no_trailing_period" for f in q_qc["findings"]), q_qc)

        # Continuous speech > 12s without natural breath pauses fails tts_breath_plateau
        plateau_words = self._make_natural_words(count=48, wpm=175.0, add_breath=False)
        plateau_qc = voice_align.evaluate_voice_qc(voice_align.slice_words_into_cues(plateau_words), plateau_words)
        self.assertTrue(any(f["rule"] == "tts_breath_plateau" for f in plateau_qc["findings"]), plateau_qc)

        # Brisk 1.3x narration (>= 165 WPM) compresses natural 0.25s breaths to ~0.18-0.20s and must pass
        brisk_words: list[dict] = []
        t = 0.0
        pattern = [0.75, 1.15, 0.88, 1.28, 0.92]
        for i in range(52):
            dur = round((60.0 / 180.0) * pattern[i % len(pattern)] * 0.85, 4)
            gap = 0.19 if (i > 0 and i % 16 == 0) else 0.04
            start = round(t + gap, 4)
            end = round(start + dur, 4)
            brisk_words.append({"text": f"kata{i}", "start": start, "end": end})
            t = end
        brisk_qc = voice_align.evaluate_voice_qc(voice_align.slice_words_into_cues(brisk_words), brisk_words)
        self.assertEqual(brisk_qc["status"], "PASS", brisk_qc)

    def test_voice_align_outputs_strict_fframes_captions_schema(self) -> None:
        from studio.pipeline import voice_align

        words = self._make_natural_words(count=15, wpm=192.0, add_breath=True)
        doc = voice_align.build_fframes_captions_document(words)
        self.assertEqual(set(doc.keys()), {"cues"})
        allowed_cue_keys = {"start", "end", "words", "text", "id", "speaker", "metadata"}
        allowed_word_keys = {"text", "start", "end", "id", "space_before", "metadata"}
        prev_cue_start = -1.0
        for cue in doc["cues"]:
            self.assertTrue(set(cue.keys()).issubset(allowed_cue_keys), cue.keys())
            self.assertIn("words", cue)
            self.assertNotIn("text", cue)
            self.assertGreater(cue["end"], cue["start"])
            self.assertGreaterEqual(cue["start"], prev_cue_start)
            prev_cue_start = cue["start"]
            prev_word_end = cue["start"]
            for w in cue["words"]:
                self.assertTrue(set(w.keys()).issubset(allowed_word_keys), w.keys())
                self.assertGreaterEqual(w["start"], prev_word_end - 1e-9)
                self.assertGreater(w["end"], w["start"])
                self.assertLessEqual(w["end"], cue["end"] + 1e-9)
                prev_word_end = w["end"]

    def test_voice_align_keyword_anchors_apply_leads_and_saturate_zero(self) -> None:
        from studio.pipeline import voice_align

        words = [
            {"text": "Why", "start": round(1 / 30.0, 4), "end": round(5 / 30.0, 4)},
            {"text": "planes", "start": round(100 / 30.0, 4), "end": round(112 / 30.0, 4)},
        ]
        anchors = voice_align.build_keyword_anchors(
            words,
            keywords=["why", "planes"],
            fps=30,
            visual_lead_f=-3,
            audio_prelap_f=-3.5,
        )
        by_kw = {a["keyword"]: a for a in anchors}
        self.assertEqual(by_kw["planes"]["word_frame"], 100)
        self.assertEqual(by_kw["planes"]["visual_lead_frame"], 97)
        self.assertEqual(by_kw["planes"]["audio_prelap_frame"], 96)
        self.assertEqual(by_kw["why"]["word_frame"], 1)
        self.assertEqual(by_kw["why"]["visual_lead_frame"], 0)
        self.assertEqual(by_kw["why"]["audio_prelap_frame"], 0)

    def test_voice_align_reads_declarative_brand_guardrails_and_sparse_cli_overrides_without_tokens(self) -> None:
        import json
        import subprocess
        import tempfile
        from studio.pipeline import voice_align

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            brand_dir = root / "brands" / "brisk_channel"
            brand_dir.mkdir(parents=True)
            (brand_dir / "brand.json").write_text(
                json.dumps({
                    "schema_version": 1,
                    "brand_id": "brisk_channel",
                    "display_name": "Brisk Channel",
                    "format": {"aspect_ratio": "9:16", "width": 1080, "height": 1920, "fps": 30},
                    "audio": {
                        "loudness_profile": "social_youtube",
                        "visual_lead_f": -5,
                        "audio_prelap_f": -6.0,
                    },
                    "pacing": {"wpm_range": [180.0, 220.0]},
                    "editorial": {"voice": "Crisp.", "anti_slop_rules": []},
                }),
                encoding="utf-8",
            )

            # 160 WPM passes studio-default [130, 215] (even with no brands/ dir),
            # fails brisk_channel [180, 220], and passes again with sparse wpm_min override.
            words_160 = self._make_natural_words(count=24, wpm=160.0, add_breath=True)
            words_160[4]["text"] = "strait"
            cues_160 = voice_align.slice_words_into_cues(words_160)

            empty_root = root / "empty_repo"
            empty_root.mkdir()
            qc_default = voice_align.evaluate_voice_qc(cues_160, words_160, brand="studio-default", repo_root=empty_root)
            self.assertEqual(qc_default["status"], "PASS", qc_default)

            qc_brand = voice_align.evaluate_voice_qc(cues_160, words_160, brand="brisk_channel", repo_root=root)
            self.assertEqual(qc_brand["status"], "FAIL", qc_brand)
            self.assertTrue(any(f["rule"] == "narration_wpm_range" for f in qc_brand["findings"]), qc_brand)

            qc_override = voice_align.evaluate_voice_qc(
                cues_160, words_160, brand="brisk_channel", repo_root=root, wpm_min=150.0, wpm_max=220.0
            )
            self.assertEqual(qc_override["status"], "PASS", qc_override)

            # CLI reads visual_lead_f=-5 and audio_prelap_f=-6.0 from brand.json and supports sparse overrides
            words_file = root / "words.json"
            words_file.write_text(json.dumps({"words": words_160}), encoding="utf-8")
            anchors_brand = root / "anchors_brand.json"
            proc_brand = subprocess.run(
                [
                    sys.executable,
                    str(REPO_ROOT / "studio/pipeline/voice_align.py"),
                    "--words-json", str(words_file),
                    "--brand", "brisk_channel",
                    "--repo-root", str(root),
                    "--keywords", "strait",
                    "--wpm-min", "140",
                    "--wpm-max", "220",
                    "--out-anchors", str(anchors_brand),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc_brand.returncode, 0, proc_brand.stdout + proc_brand.stderr)
            a0 = json.loads(anchors_brand.read_text(encoding="utf-8"))["anchors"][0]
            self.assertEqual(a0["visual_lead_frame"], max(0, a0["word_frame"] - 5))
            self.assertEqual(a0["audio_prelap_frame"], max(0, a0["word_frame"] - 6))

            # Sparse CLI overrides for visual_lead_f and audio_prelap_f
            anchors_override = root / "anchors_override.json"
            proc_ov = subprocess.run(
                [
                    sys.executable,
                    str(REPO_ROOT / "studio/pipeline/voice_align.py"),
                    "--words-json", str(words_file),
                    "--brand", "brisk_channel",
                    "--repo-root", str(root),
                    "--keywords", "strait",
                    "--wpm-min", "140",
                    "--visual-lead-f", "-2",
                    "--audio-prelap-f", "-1.0",
                    "--out-anchors", str(anchors_override),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc_ov.returncode, 0, proc_ov.stdout + proc_ov.stderr)
            a_ov = json.loads(anchors_override.read_text(encoding="utf-8"))["anchors"][0]
            self.assertEqual(a_ov["visual_lead_frame"], max(0, a_ov["word_frame"] - 2))
            self.assertEqual(a_ov["audio_prelap_frame"], max(0, a_ov["word_frame"] - 1))

            # Removed --tokens CLI flag must fail argparse with exit code 2
            proc_legacy = subprocess.run(
                [
                    sys.executable,
                    str(REPO_ROOT / "studio/pipeline/voice_align.py"),
                    "--words-json", str(words_file),
                    "--tokens", str(root),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc_legacy.returncode, 2, proc_legacy.stdout + proc_legacy.stderr)


class CriticLoopTests(unittest.TestCase):
    def _sample_ir(self) -> dict:
        return {
            "episode_id": "geoverum-ep001-test",
            "brand": "geoverum",
            "fps": 30,
            "width": 1080,
            "height": 1920,
            "acts": [
                {"id": "act1", "range": {"start": {"value": 0, "rate": 30}, "duration": {"value": 60, "rate": 30}}},
                {"id": "act2", "range": {"start": {"value": 60, "rate": 30}, "duration": {"value": 60, "rate": 30}}},
            ],
            "beats": [
                {
                    "id": "b1",
                    "act_id": "act1",
                    "range": {"start": {"value": 0, "rate": 30}, "duration": {"value": 60, "rate": 30}},
                    "frozen": False,
                },
                {
                    "id": "b2",
                    "act_id": "act2",
                    "range": {"start": {"value": 60, "rate": 30}, "duration": {"value": 60, "rate": 30}},
                    "frozen": False,
                },
            ],
        }

    def test_critic_routes_each_fault_class_deterministically(self) -> None:
        from studio.pipeline import critic_loop

        ir = self._sample_ir()
        # F_retrieval
        r_ret = critic_loop.evaluate_critic(
            ir,
            findings=[critic_loop.Finding(source="trace", rule="missing_asset", severity="high", detail="missing map tile", frame=10)],
        )
        self.assertEqual(r_ret["repair_signals"][0]["fault_type"], "F_retrieval")
        self.assertEqual(r_ret["repair_signals"][0]["beat_id"], "b1")

        # F_script (voice WPM / tts_breath_plateau)
        r_scr = critic_loop.evaluate_critic(
            ir,
            voice_qc={"status": "FAIL", "findings": [{"rule": "tts_breath_plateau", "detail": "14s plateau"}]},
        )
        self.assertEqual(r_scr["repair_signals"][0]["fault_type"], "F_script")

        # F_layout vs F_timing on same beat -> single dominant cause per beat (F_layout > F_timing)
        r_lay = critic_loop.evaluate_critic(
            ir,
            findings=[
                critic_loop.Finding(source="trace", rule="camera_smooth_jerk_hold", severity="high", detail="jerk", frame=75),
                critic_loop.Finding(source="trace", rule="no_bbox_collision", severity="high", detail="overlap", frame=75),
            ],
        )
        b2_sigs = [s for s in r_lay["repair_signals"] if s["beat_id"] == "b2"]
        self.assertEqual(len(b2_sigs), 1)
        self.assertEqual(b2_sigs[0]["fault_type"], "F_layout")
        self.assertEqual(b2_sigs[0]["total_findings_for_beat"], 2)

        # F_timing via studio_qc hard failure
        r_tim = critic_loop.evaluate_critic(
            ir,
            studio_qc={
                "status": "FAIL",
                "hard_failures": [{"rule": "PSE_LUMINANCE_FLASH_VIOLATION", "frame": 80, "detail": "5 flashes/s"}],
                "advisories": [],
            },
        )
        self.assertTrue(any(s["beat_id"] == "b2" and s["fault_type"] == "F_timing" for s in r_tim["repair_signals"]))

    def test_critic_freezes_passing_beats_and_preserves_freeze_across_iterations(self) -> None:
        from studio.pipeline import critic_loop

        ir = self._sample_ir()
        rep1 = critic_loop.evaluate_critic(
            ir,
            findings=[{"source": "trace", "rule": "local_text_contrast", "severity": "medium", "frame": 85, "detail": "low contrast"}],
        )
        self.assertEqual(rep1["status"], "REPAIR_REQUIRED")
        self.assertEqual(rep1["iteration"], 1)
        self.assertIn("b1", rep1["frozen_beats"])
        self.assertNotIn("b2", rep1["frozen_beats"])
        self.assertEqual([s["beat_id"] for s in rep1["repair_signals"]], ["b2"])

        # Iteration 2: b1 stays frozen and receives zero repair signals; b2 now passes -> PASS
        rep2 = critic_loop.evaluate_critic(
            ir,
            studio_qc={"status": "PASS", "hard_failures": [], "advisories": []},
            voice_qc={"status": "PASS", "findings": []},
            prev_report=rep1,
        )
        self.assertEqual(rep2["status"], "PASS")
        self.assertEqual(rep2["iteration"], 2)
        self.assertEqual(set(rep2["frozen_beats"]), {"b1", "b2"})
        self.assertEqual(rep2["repair_signals"], [])

    def test_critic_halts_at_max_iterations_3(self) -> None:
        from studio.pipeline import critic_loop

        ir = self._sample_ir()
        prev = {"status": "REPAIR_REQUIRED", "iteration": 3, "frozen_beats": ["b1"], "repair_signals": []}
        rep = critic_loop.evaluate_critic(
            ir,
            findings=[{"source": "trace", "rule": "no_label_skating", "severity": "high", "frame": 90, "detail": "skated 10px"}],
            prev_report=prev,
            max_iterations=3,
        )
        self.assertEqual(rep["status"], "MAX_ITERATIONS_EXCEEDED")
        self.assertEqual(rep["iteration"], 3)

    def test_critic_normalizes_findings_uses_brand_guardrails_and_isolates_visual_ledger_advisories(self) -> None:
        import json
        import subprocess
        import tempfile
        from studio.pipeline import critic_loop

        ir = self._sample_ir()
        ledger_report = {
            "status": "ADVISORY",
            "episode_id": "geoverum-ep001-test",
            "brand_id": "acme",
            "window_evaluated": 2,
            "rationale": None,
            "advisories": [
                {
                    "code": "LEDGER_BACK_TO_BACK_PALETTE",
                    "severity": "advisory",
                    "overlapping_episodes": ["acme-ep000"],
                    "message": "Dominant color echoes previous episode.",
                },
                {
                    "code": "LEDGER_FACET_SATURATION",
                    "severity": "advisory",
                    "overlapping_episodes": ["acme-ep000", "acme-ep001"],
                    "message": "Facet visual_treatment saturated.",
                },
            ],
            "comparisons": [],
        }

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            brand_dir = root / "brands" / "acme"
            brand_dir.mkdir(parents=True)
            (brand_dir / "brand.json").write_text(
                json.dumps({
                    "schema_version": 1,
                    "brand_id": "acme",
                    "display_name": "Acme",
                    "format": {"aspect_ratio": "9:16", "width": 1080, "height": 1920, "fps": 30},
                    "audio": {"loudness_profile": "social_youtube"},
                    "pacing": {"wpm_range": [140.0, 200.0]},
                    "editorial": {"voice": "Clear.", "anti_slop_rules": []},
                }),
                encoding="utf-8",
            )

            # Visual Ledger advisories NEVER flip PASS, mutate frozen_beats, or emit F_* signals—even with include_advisories=True
            rep_pass = critic_loop.evaluate_critic(
                ir,
                brand="acme",
                repo_root=root,
                ledger_report=ledger_report,
                include_advisories=True,
            )
            self.assertEqual(rep_pass["status"], "PASS", rep_pass)
            self.assertEqual(rep_pass["repair_signals"], [])
            self.assertEqual(set(rep_pass["frozen_beats"]), {"b1", "b2"})
            self.assertEqual(len(rep_pass["advisories"]), 2)
            self.assertTrue(all(a["source"] == "visual_ledger" for a in rep_pass["advisories"]))
            self.assertEqual({a["code"] for a in rep_pass["advisories"]}, {"LEDGER_BACK_TO_BACK_PALETTE", "LEDGER_FACET_SATURATION"})

            # Telemetry gate reports (both canonical 'rule' and legacy 'metric'-only payloads) route cleanly through Critic
            tel_report = {
                "status": "FAIL",
                "hard_failures": [
                    {"metric": "missing_audio_stream", "actual": None, "expected": "audio stream present", "severity": "hard", "beat_id": "b1"},
                    {"rule": "cam_jerk_hold_median", "metric": "cam_jerk_hold_median", "actual": 0.12, "expected": "<= 0.05", "detail": "jerk 0.12", "severity": "hard", "beat_id": "b1"},
                ],
                "advisories": [
                    {"metric": "vignette_falloff_pct", "actual": 4.0, "expected": "[10.0, 20.0]", "severity": "warn", "beat_id": "b2"},
                ],
            }
            rep_tel = critic_loop.evaluate_critic(
                ir,
                brand="acme",
                repo_root=root,
                telemetry_report=tel_report,
                ledger_report=ledger_report,
            )
            self.assertEqual(rep_tel["status"], "REPAIR_REQUIRED")
            self.assertEqual(rep_tel["repair_signals"][0]["fault_type"], "F_retrieval")
            self.assertEqual(rep_tel["repair_signals"][0]["primary_rule"], "missing_audio_stream")
            self.assertEqual(rep_tel["repair_signals"][0]["source"], "telemetry")
            self.assertEqual(rep_tel["frozen_beats"], ["b2"])
            self.assertEqual(len(rep_tel["advisories"]), 2)

            # With include_advisories=True, telemetry visual advisories route to F_layout
            rep_tel_adv = critic_loop.evaluate_critic(
                ir,
                brand="acme",
                repo_root=root,
                telemetry_report={"status": "WARN", "hard_failures": [], "advisories": tel_report["advisories"]},
                include_advisories=True,
            )
            self.assertEqual(rep_tel_adv["repair_signals"][0]["fault_type"], "F_layout")
            self.assertEqual(rep_tel_adv["repair_signals"][0]["primary_rule"], "vignette_falloff_pct")

            # Director validate errors normalize cleanly into Finding envelopes
            normalized = critic_loop.normalize_findings(
                director_report={
                    "status": "FAIL",
                    "errors": [
                        {"BeatOutsideAct": {"beat_id": "b2", "act_id": "act2"}},
                    ],
                },
                studio_qc={"hard_failures": [{"rule": "BRAND_FORMAT_FPS_MISMATCH", "detail": "24 vs 30"}]},
            )
            self.assertEqual(len(normalized), 2)
            self.assertTrue(all(isinstance(f, critic_loop.Finding) for f in normalized))
            self.assertEqual(normalized[0].source, "director")
            self.assertEqual(normalized[0].beat_id, "b2")
            self.assertEqual(normalized[1].source, "studio_qc")
            self.assertEqual(normalized[1].rule, "BRAND_FORMAT_FPS_MISMATCH")

            # CLI --ledger-report exits 0 on PASS with advisories; legacy flags rejected with exit 2
            ir_file = root / "director_ir.json"
            ir_file.write_text(json.dumps(ir), encoding="utf-8")
            ledger_file = root / "ledger_report.json"
            ledger_file.write_text(json.dumps(ledger_report), encoding="utf-8")

            proc_ok = subprocess.run(
                [
                    sys.executable,
                    str(REPO_ROOT / "studio/pipeline/critic_loop.py"),
                    "--ir", str(ir_file),
                    "--brand", "acme",
                    "--repo-root", str(root),
                    "--ledger-report", str(ledger_file),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc_ok.returncode, 0, proc_ok.stdout + proc_ok.stderr)
            cli_rep = json.loads(proc_ok.stdout)
            self.assertEqual(cli_rep["status"], "PASS")
            self.assertEqual(len(cli_rep["advisories"]), 2)

            for dead_flag in ("--craft-report", "--lint-report", "--ground-truth"):
                proc_dead = subprocess.run(
                    [
                        sys.executable,
                        str(REPO_ROOT / "studio/pipeline/critic_loop.py"),
                        "--ir", str(ir_file),
                        dead_flag, str(ledger_file),
                    ],
                    capture_output=True,
                    text=True,
                    check=False,
                )
                self.assertEqual(proc_dead.returncode, 2, f"Expected exit 2 for removed flag {dead_flag}")


class OrchestratorTests(unittest.TestCase):
    def _write_brand(self, root: Path, brand_id: str, *, ledger_enabled: bool = True) -> Path:
        import json

        brand_dir = root / "brands" / brand_id
        brand_dir.mkdir(parents=True, exist_ok=True)
        (brand_dir / "brand.json").write_text(
            json.dumps({
                "schema_version": 1,
                "brand_id": brand_id,
                "display_name": brand_id.title(),
                "format": {"aspect_ratio": "9:16", "width": 1080, "height": 1920, "fps": 30},
                "audio": {"loudness_profile": "social_youtube"},
                "pacing": {"wpm_range": [140.0, 205.0]},
                "editorial": {"voice": "Crisp.", "anti_slop_rules": []},
                "variety": {"ledger_enabled": ledger_enabled, "ledger_file": "visual_ledger.jsonl"},
            }),
            encoding="utf-8",
        )
        return brand_dir

    def test_build_dag_plan_uniform_declarative_stages_and_visual_ledger_stage0(self) -> None:
        import tempfile
        from studio.pipeline import orchestrator

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            brand_dir = self._write_brand(tmp_path, "acme", ledger_enabled=True)
            # Even if rogue legacy directories/scripts exist, the uniform DAG MUST ignore them completely
            (brand_dir / "tokens").mkdir(parents=True)
            (brand_dir / "analysis").mkdir(parents=True)
            for script in ("validate_spec.py", "lint_anti_slop.py", "verify_craft.py", "analyze_samples.py"):
                (brand_dir / "analysis" / script).write_text("# rogue legacy stub\n", encoding="utf-8")

            spec = tmp_path / "episode_blueprint.json"
            words = tmp_path / "words.json"
            mp4 = tmp_path / "draft.mp4"
            rights = tmp_path / "rights_manifest.json"
            out = tmp_path / "out"
            plan = orchestrator.build_dag_plan(
                target_dir=REPO_ROOT / "studio" / "fframes-studio-kit",
                spec_path=spec,
                out_dir=out,
                mode="example",
                example_name="visual_audit",
                words_json=words,
                mp4_path=mp4,
                rights_manifest=rights,
                allow_no_audio=True,
                brand="acme",
                repo_root=tmp_path,
            )
            # Stage 0 (ledger) + Stage 1 (compile || voice_align) + Stage 2 (validate)
            # + Stage 3 (render) + Stage 4 (studio_qc || rights_audit) + Stage 5 (critic)
            self.assertEqual(len(plan), 6)
            self.assertEqual([n["name"] for n in plan[0]], ["visual_ledger_check"])
            self.assertTrue(plan[0][0].get("non_blocking"))
            self.assertIn("visual_ledger.py", " ".join(plan[0][0]["cmd"]))
            self.assertIn("--repo-root", plan[0][0]["cmd"])

            s1 = {n["name"]: n for n in plan[1]}
            self.assertEqual(set(s1.keys()), {"compile_blueprint", "voice_align"})
            self.assertNotIn("--tokens", s1["voice_align"]["cmd"])
            self.assertIn("--brand", s1["voice_align"]["cmd"])
            self.assertIn("--repo-root", s1["voice_align"]["cmd"])

            self.assertEqual([n["name"] for n in plan[2]], ["director_validate"])
            self.assertEqual([n["name"] for n in plan[3]], ["render_trace_and_strip"])
            # Stage 3 must pass FFRAMES_TRACE_OUT via env, NEVER --trace CLI flag
            s3 = plan[3][0]
            self.assertNotIn("--trace", s3["cmd"])
            self.assertIn("FFRAMES_TRACE_OUT", s3["env"])

            s4 = {n["name"]: n for n in plan[4]}
            self.assertEqual(set(s4.keys()), {"studio_qc", "rights_audit"})
            self.assertIn("--brand", s4["studio_qc"]["cmd"])
            self.assertIn("acme", s4["studio_qc"]["cmd"])
            self.assertIn("--repo-root", s4["studio_qc"]["cmd"])
            self.assertNotIn("--audio-profile", s4["studio_qc"]["cmd"])

            self.assertEqual([n["name"] for n in plan[5]], ["critic_loop"])
            critic_cmd = plan[5][0]["cmd"]
            self.assertIn("--ledger-report", critic_cmd)
            self.assertIn("--director-report", critic_cmd)
            self.assertIn("--brand", critic_cmd)
            self.assertIn("--repo-root", critic_cmd)
            for dead_flag in ("--craft-report", "--lint-report", "--ground-truth"):
                self.assertNotIn(dead_flag, critic_cmd)

            all_cmds = " ".join(" ".join(n["cmd"]) for stage in plan for n in stage)
            for forbidden in ("validate_spec.py", "lint_anti_slop.py", "verify_craft.py", "analyze_samples.py"):
                self.assertNotIn(forbidden, all_cmds)

            # Brand with ledger disabled & unbranded studio-default (empty root) omit Stage 0 & --ledger-report
            self._write_brand(tmp_path, "minimal_chan", ledger_enabled=False)
            minimal_plan = orchestrator.build_dag_plan(
                target_dir=tmp_path / "ep",
                spec_path=spec,
                out_dir=out,
                mp4_path=mp4,
                brand="minimal_chan",
                repo_root=tmp_path,
            )
            self.assertEqual(len(minimal_plan), 5)
            self.assertEqual([n["name"] for n in minimal_plan[0]], ["compile_blueprint"])
            self.assertNotIn("--ledger-report", minimal_plan[-1][0]["cmd"])

            empty_root = tmp_path / "empty_repo"
            empty_root.mkdir()
            neutral_plan = orchestrator.build_dag_plan(
                target_dir=tmp_path / "ep",
                spec_path=spec,
                out_dir=out,
                mp4_path=mp4,
                brand="studio-default",
                repo_root=empty_root,
            )
            self.assertEqual(len(neutral_plan), 5)
            self.assertEqual([n["name"] for n in neutral_plan[0]], ["compile_blueprint"])
            self.assertNotIn("--ledger-report", neutral_plan[-1][0]["cmd"])

    def test_orchestrator_dry_run_writes_pipeline_summary(self) -> None:
        import json
        import tempfile
        from studio.pipeline import orchestrator

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            self._write_brand(tmp_path, "acme", ledger_enabled=True)
            spec = tmp_path / "episode_blueprint.json"
            spec.write_text("{}", encoding="utf-8")
            out = tmp_path / "out"
            summary = orchestrator.run_pipeline(
                target_dir=REPO_ROOT / "studio" / "fframes-studio-kit",
                spec_path=spec,
                out_dir=out,
                mode="example",
                example_name="visual_audit",
                dry_run=True,
                brand="acme",
                repo_root=tmp_path,
                mp4_path=tmp_path / "draft.mp4",
            )
            self.assertEqual(summary["status"], "DRY_RUN")
            summary_file = out / "pipeline_summary.json"
            self.assertTrue(summary_file.exists())
            loaded = json.loads(summary_file.read_text(encoding="utf-8"))
            self.assertEqual(loaded["status"], "DRY_RUN")
            self.assertEqual(len(loaded["stages"]), 6)
            self.assertEqual(loaded["stages"][0][0]["name"], "visual_ledger_check")

            empty_root = tmp_path / "empty_root"
            empty_root.mkdir()
            neutral_out = tmp_path / "out_neutral"
            neutral_summary = orchestrator.run_pipeline(
                target_dir=REPO_ROOT / "studio" / "fframes-studio-kit",
                spec_path=spec,
                out_dir=neutral_out,
                mode="example",
                example_name="visual_audit",
                dry_run=True,
                brand="studio-default",
                repo_root=empty_root,
                mp4_path=tmp_path / "draft.mp4",
            )
            self.assertEqual(neutral_summary["status"], "DRY_RUN")
            self.assertEqual(len(neutral_summary["stages"]), 5)

    def test_visual_audit_fixtures_roundtrip_captions_and_director_ir(self) -> None:
        import json
        import subprocess
        import tempfile
        from studio.pipeline import voice_align

        fixtures = Path(__file__).resolve().parent / "fixtures"
        words = voice_align.normalize_word_timestamps(
            json.loads((fixtures / "visual_audit_words.json").read_text(encoding="utf-8"))
        )
        expected_cap = json.loads((fixtures / "visual_audit_captions.json").read_text(encoding="utf-8"))
        self.assertEqual(voice_align.build_fframes_captions_document(words), expected_cap)

        ir = {
            "episode_id": "studio-ep000-sample",
            "brand": "studio-default",
            "fps": 30,
            "width": 1080,
            "height": 1920,
            "acts": [
                {
                    "id": "a1",
                    "range": {"start": {"value": 0, "rate": 30}, "duration": {"value": 60, "rate": 30}},
                    "world": "analytical",
                    "value_shift": {
                        "story_value": "ignorance_to_insight",
                        "start_charge": "negative",
                        "end_charge": "positive",
                        "turning_point_s": 1.5,
                        "information_gap": "Why do routes curve north?",
                    },
                    "transition_out": "camera_swoosh",
                },
                {
                    "id": "a2",
                    "range": {"start": {"value": 60, "rate": 30}, "duration": {"value": 60, "rate": 30}},
                    "world": "globe_3d",
                    "value_shift": {
                        "story_value": "illusion_to_truth",
                        "start_charge": "positive",
                        "end_charge": "negative",
                        "turning_point_s": 3.2,
                        "information_gap": "Flat maps distort shortest paths.",
                    },
                    "transition_out": "none",
                },
            ],
            "beats": [
                {
                    "id": "b1",
                    "act_id": "a1",
                    "range": {"start": {"value": 0, "rate": 30}, "duration": {"value": 60, "rate": 30}},
                    "world": "analytical",
                    "camera_regime": "hold_micro_creep",
                    "pattern_interrupt_kind": "camera_swoosh",
                    "visual_anticipation_lead_f": -3,
                    "audio_prelap_f": -3,
                    "focal_labels_max": 2,
                    "transition_out": "camera_swoosh",
                    "frozen": False,
                },
                {
                    "id": "b2",
                    "act_id": "a2",
                    "range": {"start": {"value": 60, "rate": 30}, "duration": {"value": 60, "rate": 30}},
                    "world": "globe_3d",
                    "camera_regime": "slow_drift",
                    "pattern_interrupt_kind": "world_shift",
                    "visual_anticipation_lead_f": -3,
                    "audio_prelap_f": -3,
                    "focal_labels_max": 2,
                    "transition_out": "none",
                    "frozen": False,
                },
            ],
        }
        with tempfile.NamedTemporaryFile(suffix=".json", mode="w", encoding="utf-8") as tf:
            json.dump(ir, tf)
            tf.flush()
            proc = subprocess.run(
                ["cargo", "run", "--quiet", "-p", "fframes-director", "--", "validate", tf.name],
                cwd=str(REPO_ROOT),
                capture_output=True,
                text=True,
                check=True,
            )
            res = json.loads(proc.stdout)
            self.assertEqual(res["status"], "PASS")
            self.assertEqual(res["total_frames"], 120)

    def test_voice_align_handles_standalone_period_and_sub_millisecond_words(self) -> None:
        from studio.pipeline import voice_align

        raw = [
            {"text": "Hello", "start": 0.0, "end": 0.25},
            {"text": "Tiny", "start": 1.00004, "end": 1.000045},
            {"text": ".", "start": 1.5, "end": 1.6},
        ]
        norm = voice_align.normalize_word_timestamps(raw)
        for w in norm:
            self.assertGreater(w["end"], w["start"], w)
        doc = voice_align.build_fframes_captions_document(norm)
        for cue in doc["cues"]:
            for w in cue["words"]:
                self.assertTrue(w["text"].strip(), f"blank word text emitted: {w}")
                self.assertGreater(w["end"], w["start"], w)

    def test_critic_1_indexed_boundary_and_global_fault_unlock_and_vlm_temp_file(self) -> None:
        from studio.pipeline import critic_loop

        ir = CriticLoopTests()._sample_ir()
        # 1-indexed frame 60 belongs to b1 [0..60), NOT b2 [60..120)
        rep = critic_loop.evaluate_critic(
            ir,
            findings=[{"source": "trace", "rule": "no_bbox_collision", "severity": "high", "frame": 60, "detail": "edge"}],
            trace_index_base=1,
        )
        self.assertEqual([s["beat_id"] for s in rep["repair_signals"]], ["b1"])
        self.assertIn("b2", rep["frozen_beats"])
        self.assertNotIn("b1", rep["frozen_beats"])

        # __global__ fault must NOT freeze all beats
        rep_glob = critic_loop.evaluate_critic(
            ir,
            voice_qc={"status": "FAIL", "findings": [{"rule": "narration_wpm_range", "detail": "too slow"}]},
        )
        self.assertEqual(rep_glob["status"], "REPAIR_REQUIRED")
        self.assertEqual(rep_glob["frozen_beats"], [])

        # CommandVisionBackend passes IR via temp file ({ir_file}) instead of broken inline JSON shlex
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            strip = Path(tmp) / "strip.png"
            strip.write_bytes(b"png")
            backend = critic_loop.CommandVisionBackend(
                f"{sys.executable} -c \"import json,sys; d=json.load(open(sys.argv[1])); print(json.dumps([{{'rule':'vlm_aesthetic_defect','beat_id':d['beats'][0]['id'],'detail':'ok'}}]))\" {{ir_file}}"
            )
            found = backend.inspect_keyframes(ir, strip)
            self.assertEqual(found[0]["beat_id"], "b1")

    def test_orchestrator_fails_on_crashed_stage_and_rejects_legacy_tokens_dir(self) -> None:
        import tempfile
        from studio.pipeline import orchestrator

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            out = tmp_path / "out"
            out.mkdir(parents=True, exist_ok=True)

            # tokens_dir argument was removed in the uniform declarative pipeline
            with self.assertRaises(TypeError):
                orchestrator.build_dag_plan(
                    target_dir=tmp_path / "ep",
                    spec_path=tmp_path / "episode_blueprint.json",
                    out_dir=out,
                    tokens_dir=tmp_path / "tokens",  # type: ignore[call-arg]
                )

            # Crashing allow_nonzero node (exit 2 / missing JSON) must be ok=False
            bad_node = {
                "name": "studio_qc",
                "cmd": [sys.executable, "-c", "import sys; sys.exit(2)"],
                "env": {},
                "capture_json": None,
                "allow_nonzero": True,
                "expect_json": str(out / "studio_qc.json"),
            }
            res = orchestrator._run_node(bad_node)
            self.assertFalse(res["ok"], res)

    def test_parse_subtitle_with_cues_deduplicates_youtube_rolling_vtt_and_parses_srt(self) -> None:
        import tempfile
        from studio.pipeline import voice_align

        with tempfile.TemporaryDirectory() as td:
            vtt = Path(td) / "rolling.en.vtt"
            vtt.write_text(
                "WEBVTT\n\n"
                "00:00:00.500 --> 00:00:01.400\nLine one here\nLine two here\n\n"
                "00:00:01.400 --> 00:00:01.410\nLine two here\n\n"
                "00:00:01.410 --> 00:00:02.400\nLine two here\nLine three ends\n",
                encoding="utf-8",
            )
            parsed = voice_align.parse_subtitle_with_cues(vtt)
            texts = [w["text"] for w in parsed["words"]]
            self.assertEqual(texts, ["Line", "one", "here", "Line", "two", "here", "Line", "three", "ends"])
            self.assertEqual(len(parsed["clause_onsets_s"]), 2)

            srt = Path(td) / "sample.srt"
            srt.write_text(
                "1\n00:00:00,200 --> 00:00:01,000\nHello world\n\n"
                "2\n00:00:01,500 --> 00:00:02,200\nSecond phrase\n",
                encoding="utf-8",
            )
            parsed_srt = voice_align.parse_subtitle_with_cues(srt)
            self.assertEqual([w["text"] for w in parsed_srt["words"]], ["Hello", "world", "Second", "phrase"])
            self.assertEqual(parsed_srt["timing_granularity"], "cue")

    def test_critic_rule_classification_and_orchestrator_audio_profile_override(self) -> None:
        import tempfile
        from studio.pipeline import critic_loop, orchestrator

        self.assertEqual(critic_loop.classify_fault("local_text_contrast"), "F_layout")
        self.assertEqual(critic_loop.classify_fault("BRAND_FORMAT_RESOLUTION_MISMATCH"), "F_layout")
        self.assertEqual(critic_loop.classify_fault("BRAND_FORMAT_FPS_MISMATCH"), "F_timing")
        self.assertEqual(critic_loop.classify_fault("stereo_phase_correlation_median"), "F_timing")
        self.assertEqual(critic_loop.classify_fault("camera_always_moving"), "F_timing")

        with tempfile.TemporaryDirectory() as td:
            td_path = Path(td)
            self._write_brand(td_path, "acme", ledger_enabled=False)
            plan = orchestrator.build_dag_plan(
                target_dir=td_path,
                spec_path=td_path / "episode_blueprint.json",
                out_dir=td_path / "out",
                words_json=td_path / "words.json",
                mp4_path=td_path / "final.mp4",
                brand="acme",
                audio_profile="ebu_r128",
                repo_root=td_path,
            )
            stage4 = {n["name"]: n["cmd"] for n in plan[3]}
            self.assertIn("studio_qc", stage4)
            self.assertIn("--brand", stage4["studio_qc"])
            self.assertIn("--audio-profile", stage4["studio_qc"])
            self.assertIn("ebu_r128", stage4["studio_qc"])

    def test_stage0_visual_ledger_handoff_to_stage5_critic_stays_non_blocking(self) -> None:
        import json
        import tempfile
        from studio.pipeline import orchestrator

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            brand_dir = self._write_brand(root, "acme", ledger_enabled=True)
            (brand_dir / "visual_ledger.jsonl").write_text(
                json.dumps({
                    "episode_id": "acme-ep001",
                    "released_at": "2026-12-01",
                    "dominant_hex": "#1B2430",
                    "accent_hex": "#E07A3F",
                    "palette_family": "midnight-slate-amber",
                    "visual_treatment": "3d-relief-bathymetry",
                    "hook_mechanic": "zoom-reveal",
                    "pacing_archetype": "brisk-explainer",
                    "structural_motif": "map-journey",
                }) + "\n",
                encoding="utf-8",
            )
            blueprint = root / "episode_blueprint.json"
            blueprint.write_text(
                json.dumps({
                    "episode_id": "acme-ep002",
                    "brand": "acme",
                    "visual_signature": {
                        "dominant_hex": "#1D2632",
                        "accent_hex": "#E27C41",
                        "palette_family": "midnight-slate-amber",
                        "visual_treatment": "3d-relief-bathymetry",
                        "hook_mechanic": "zoom-reveal",
                        "pacing_archetype": "brisk-explainer",
                        "structural_motif": "map-journey",
                    },
                }),
                encoding="utf-8",
            )
            out = root / "out"
            out.mkdir()
            ir_path = out / "director_ir.json"
            ir_path.write_text(json.dumps(CriticLoopTests()._sample_ir()), encoding="utf-8")

            plan = orchestrator.build_dag_plan(
                target_dir=root / "ep",
                spec_path=blueprint,
                out_dir=out,
                brand="acme",
                repo_root=root,
            )
            # Execute Stage 0 (visual_ledger_check) and Stage 5 (critic_loop) directly via _run_node
            res_stage0 = orchestrator._run_node(plan[0][0])
            self.assertTrue(res_stage0["ok"], res_stage0)
            self.assertEqual(res_stage0["returncode"], 0)
            ledger_out = json.loads((out / "visual_ledger_report.json").read_text(encoding="utf-8"))
            self.assertEqual(ledger_out["status"], "ADVISORY")
            self.assertGreaterEqual(len(ledger_out["advisories"]), 1)

            res_stage5 = orchestrator._run_node(plan[-1][0])
            self.assertTrue(res_stage5["ok"], res_stage5)
            self.assertEqual(res_stage5["returncode"], 0)
            critic_out = json.loads((out / "critic_report.json").read_text(encoding="utf-8"))
            self.assertEqual(critic_out["status"], "PASS")
            self.assertEqual(critic_out["repair_signals"], [])
            self.assertEqual(set(critic_out["frozen_beats"]), {"b1", "b2"})
            self.assertGreaterEqual(len(critic_out["advisories"]), 1)
            self.assertTrue(all(a["source"] == "visual_ledger" for a in critic_out["advisories"]))

    def test_orchestrator_and_critic_inherit_document_brand_and_fail_fast_on_format_mismatch(self) -> None:
        import json
        import tempfile
        from studio.pipeline import critic_loop, orchestrator

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            brand_dir = root / "brands" / "acme"
            brand_dir.mkdir(parents=True)
            (brand_dir / "brand.json").write_text(
                json.dumps({
                    "schema_version": 1,
                    "brand_id": "acme",
                    "display_name": "Acme",
                    "format": {"aspect_ratio": "9:16", "width": 1080, "height": 1920, "fps": 30},
                    "audio": {"loudness_profile": "social_youtube"},
                    "pacing": {"wpm_range": [140.0, 200.0], "subtitle_mode": "broadcast_standard"},
                    "editorial": {"voice": "Clear.", "anti_slop_rules": []},
                    "variety": {"ledger_enabled": True, "ledger_file": "visual_ledger.jsonl"},
                }),
                encoding="utf-8",
            )
            (brand_dir / "visual_ledger.jsonl").write_text("", encoding="utf-8")

            # Critic inherits ir['brand'] when brand=None
            ir = CriticLoopTests()._sample_ir()
            ir["brand"] = "acme"
            rep = critic_loop.evaluate_critic(
                ir,
                brand=None,
                repo_root=root,
                findings=[{"source": "custom", "rule": "missing_asset", "severity": "high", "beat_id": "b1", "detail": "missing"}],
            )
            self.assertEqual(rep["brand"], "acme")
            self.assertEqual(rep["repair_signals"][0]["fault_type"], "F_retrieval")

            # voice_align CLI honors Brand pacing.subtitle_mode='broadcast_standard' automatically
            from studio.pipeline import voice_align
            words_path = root / "words.json"
            words_path.write_text(
                json.dumps([
                    {"text": "Alpha", "start": 0.0, "end": 0.32},
                    {"text": "bravo", "start": 0.35, "end": 0.68},
                    {"text": "charlie", "start": 0.72, "end": 1.15},
                    {"text": "delta", "start": 1.45, "end": 1.82},
                    {"text": "echo", "start": 1.86, "end": 2.30},
                    {"text": "foxtrot", "start": 2.35, "end": 2.85},
                ]),
                encoding="utf-8",
            )
            voice_qc_path = root / "voice_qc.json"
            voice_align.main([
                "--words-json", str(words_path),
                "--brand", "acme",
                "--repo-root", str(root),
                "--out-qc", str(voice_qc_path),
            ])
            voice_qc = json.loads(voice_qc_path.read_text(encoding="utf-8"))
            self.assertIn("broadcast_qc", voice_qc)

            # Orchestrator inherits blueprint['brand'] when brand=None (enables Stage 0 visual_ledger_check)
            spec = root / "episode_blueprint.json"
            spec.write_text(
                json.dumps({"episode_id": "acme-ep003", "brand": "acme", "width": 1920, "height": 1080, "fps": 60}),
                encoding="utf-8",
            )
            dry_out = root / "out_dry"
            dry_summary = orchestrator.run_pipeline(
                target_dir=root / "ep",
                spec_path=spec,
                out_dir=dry_out,
                brand=None,
                dry_run=True,
                repo_root=root,
            )
            self.assertEqual(dry_summary["brand"], "acme")
            self.assertEqual(dry_summary["stages"][0][0]["name"], "visual_ledger_check")

            # Live run fails fast pre-render on resolution/FPS mismatch before executing Stage 1
            live_out = root / "out_live"
            live_summary = orchestrator.run_pipeline(
                target_dir=root / "ep",
                spec_path=spec,
                out_dir=live_out,
                brand=None,
                dry_run=False,
                repo_root=root,
            )
            self.assertEqual(live_summary["status"], "FAIL")
            self.assertEqual(live_summary["brand"], "acme")
            self.assertEqual(live_summary["stages"], [])
            self.assertEqual(
                {e["rule"] for e in live_summary["format_errors"]},
                {"BRAND_FORMAT_RESOLUTION_MISMATCH", "BRAND_FORMAT_FPS_MISMATCH"},
            )


if __name__ == "__main__":
    unittest.main()
