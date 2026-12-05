#!/usr/bin/env python3
"""Unit and integration tests for the brand-neutral studio pipeline (stdlib unittest)."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[3]
TOKENS_DIR = REPO_ROOT / "brands" / "geoverum" / "tokens"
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
        qc = voice_align.evaluate_voice_qc(cues, uniform, TOKENS_DIR)
        self.assertEqual(qc["status"], "FAIL")
        self.assertTrue(any(f["rule"] == "uniform_word_timing_interpolation" for f in qc["findings"]))

    def test_voice_align_enforces_wpm_phrase_len_punctuation_and_breath_pauses(self) -> None:
        from studio.pipeline import voice_align

        # Valid natural narration passes
        good_words = self._make_natural_words(count=36, wpm=192.0, add_breath=True)
        good_cues = voice_align.slice_words_into_cues(good_words)
        good_qc = voice_align.evaluate_voice_qc(good_cues, good_words, TOKENS_DIR)
        self.assertEqual(good_qc["status"], "PASS", good_qc)

        # Too slow (< 179 WPM) fails narration_wpm_range
        slow_words = self._make_natural_words(count=24, wpm=120.0, add_breath=True)
        slow_qc = voice_align.evaluate_voice_qc(voice_align.slice_words_into_cues(slow_words), slow_words, TOKENS_DIR)
        self.assertTrue(any(f["rule"] == "narration_wpm_range" for f in slow_qc["findings"]), slow_qc)

        # Trailing period on cue fails no_trailing_period; '?' and '...' pass
        period_words = self._make_natural_words(count=18, wpm=192.0, add_breath=True)
        period_words[2]["text"] = "map."
        period_cues = voice_align.slice_words_into_cues(period_words, strip_trailing_period=False)
        period_qc = voice_align.evaluate_voice_qc(period_cues, period_words, TOKENS_DIR)
        self.assertTrue(any(f["rule"] == "no_trailing_period" for f in period_qc["findings"]), period_qc)

        q_words = self._make_natural_words(count=18, wpm=192.0, add_breath=True)
        q_words[2]["text"] = "why?"
        q_words[5]["text"] = "not..."
        q_cues = voice_align.slice_words_into_cues(q_words, strip_trailing_period=False)
        q_qc = voice_align.evaluate_voice_qc(q_cues, q_words, TOKENS_DIR)
        self.assertFalse(any(f["rule"] == "no_trailing_period" for f in q_qc["findings"]), q_qc)

        # Continuous speech > 12s without >= 0.25s pause fails tts_breath_plateau
        plateau_words = self._make_natural_words(count=48, wpm=192.0, add_breath=False)
        plateau_qc = voice_align.evaluate_voice_qc(voice_align.slice_words_into_cues(plateau_words), plateau_words, TOKENS_DIR)
        self.assertTrue(any(f["rule"] == "tts_breath_plateau" for f in plateau_qc["findings"]), plateau_qc)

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
            craft_findings=[{"rule": "top_band_no_dark_void", "severity": "high", "frame": 10, "detail": "dark top"}],
            lint_findings=[],
            ground_truth_qc=None,
            voice_qc=None,
        )
        self.assertEqual(r_ret["repair_signals"][0]["fault_type"], "F_retrieval")
        self.assertEqual(r_ret["repair_signals"][0]["beat_id"], "b1")

        # F_script (mckee_value_shift / voice WPM / tts_breath_plateau)
        r_scr = critic_loop.evaluate_critic(
            ir,
            craft_findings=[],
            lint_findings=[],
            ground_truth_qc=None,
            voice_qc={"status": "FAIL", "findings": [{"rule": "tts_breath_plateau", "detail": "14s plateau"}]},
        )
        self.assertEqual(r_scr["repair_signals"][0]["fault_type"], "F_script")

        # F_layout (bbox collision + lint violation -> single dominant cause per beat)
        r_lay = critic_loop.evaluate_critic(
            ir,
            craft_findings=[{"rule": "no_bbox_collision", "severity": "high", "frame": 75, "detail": "overlap"}],
            lint_findings=[{"rule": "NO_BOXED_PILLS", "path": "src/lib.rs", "line": 42, "message": "pill"}],
            ground_truth_qc=None,
            voice_qc=None,
        )
        self.assertTrue(any(s["beat_id"] == "b2" and s["fault_type"] == "F_layout" for s in r_lay["repair_signals"]))

        # F_timing (camera_smooth_jerk_hold / av_sync_best_lag_frames / pattern_interrupt_cadence)
        r_tim = critic_loop.evaluate_critic(
            ir,
            craft_findings=[{"rule": "camera_smooth_jerk_hold", "severity": "high", "frame": 80, "detail": "0.12"}],
            lint_findings=[],
            ground_truth_qc={
                "status": "FAIL",
                "hard_failures": [{"metric": "av_sync_best_lag_frames", "actual": 9.0, "expected": "<=6f", "severity": "hard"}],
                "advisories": [],
            },
            voice_qc=None,
        )
        self.assertTrue(any(s["beat_id"] == "b2" and s["fault_type"] == "F_timing" for s in r_tim["repair_signals"]))

    def test_critic_freezes_passing_beats_and_preserves_freeze_across_iterations(self) -> None:
        from studio.pipeline import critic_loop

        ir = self._sample_ir()
        rep1 = critic_loop.evaluate_critic(
            ir,
            craft_findings=[{"rule": "safe_zone_9x16_compliant", "severity": "medium", "frame": 85, "detail": "right rail"}],
            lint_findings=[],
            ground_truth_qc=None,
            voice_qc=None,
        )
        self.assertEqual(rep1["status"], "REPAIR_REQUIRED")
        self.assertEqual(rep1["iteration"], 1)
        self.assertIn("b1", rep1["frozen_beats"])
        self.assertNotIn("b2", rep1["frozen_beats"])
        self.assertEqual([s["beat_id"] for s in rep1["repair_signals"]], ["b2"])

        # Iteration 2: b1 stays frozen and receives zero repair signals; b2 now passes -> PASS
        rep2 = critic_loop.evaluate_critic(
            ir,
            craft_findings=[],
            lint_findings=[],
            ground_truth_qc={"status": "PASS", "hard_failures": [], "advisories": []},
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
            craft_findings=[{"rule": "no_label_skating", "severity": "high", "frame": 90, "detail": "skated 10px"}],
            lint_findings=[],
            ground_truth_qc=None,
            voice_qc=None,
            prev_report=prev,
            max_iterations=3,
        )
        self.assertEqual(rep["status"], "MAX_ITERATIONS_EXCEEDED")
        self.assertEqual(rep["iteration"], 3)


class OrchestratorTests(unittest.TestCase):
    def test_build_dag_plan_parallel_stages_and_trace_env_not_cli_flag(self) -> None:
        import tempfile
        from studio.pipeline import orchestrator

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            spec = tmp_path / "episode_spec.json"
            words = tmp_path / "words.json"
            mp4 = tmp_path / "draft.mp4"
            out = tmp_path / "out"
            plan = orchestrator.build_dag_plan(
                target_dir=REPO_ROOT / "brands" / "geoverum" / "kit",
                spec_path=spec,
                out_dir=out,
                mode="example",
                example_name="visual_audit",
                words_json=words,
                mp4_path=mp4,
                allow_no_audio=True,
            )
            self.assertEqual(len(plan), 5)
            s1_names = {n["name"] for n in plan[0]}
            self.assertEqual(s1_names, {"validate_spec", "voice_align"})
            self.assertEqual([n["name"] for n in plan[1]], ["director_validate"])
            self.assertEqual([n["name"] for n in plan[2]], ["render_trace_and_strip"])
            # Stage 3 must pass FFRAMES_TRACE_OUT via env, NEVER --trace CLI flag
            s3 = plan[2][0]
            self.assertNotIn("--trace", s3["cmd"])
            self.assertIn("FFRAMES_TRACE_OUT", s3["env"])
            self.assertIn("GEOVERUM_AUDIT_TRACE", s3["env"])
            s4_names = {n["name"] for n in plan[3]}
            self.assertEqual(s4_names, {"lint_anti_slop", "verify_craft", "ground_truth_mp4"})
            self.assertEqual([n["name"] for n in plan[4]], ["critic_loop"])

    def test_orchestrator_dry_run_writes_pipeline_summary(self) -> None:
        import json
        import tempfile
        from studio.pipeline import orchestrator

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            spec = tmp_path / "episode_spec.json"
            spec.write_text("{}", encoding="utf-8")
            out = tmp_path / "out"
            summary = orchestrator.run_pipeline(
                target_dir=REPO_ROOT / "brands" / "geoverum" / "kit",
                spec_path=spec,
                out_dir=out,
                mode="example",
                example_name="visual_audit",
                dry_run=True,
            )
            self.assertEqual(summary["status"], "DRY_RUN")
            summary_file = out / "pipeline_summary.json"
            self.assertTrue(summary_file.exists())
            loaded = json.loads(summary_file.read_text(encoding="utf-8"))
            self.assertEqual(loaded["status"], "DRY_RUN")
            self.assertEqual(len(loaded["stages"]), 5)

    def test_visual_audit_fixtures_roundtrip_spec_ir_and_captions(self) -> None:
        import json
        import subprocess
        import tempfile
        from studio.pipeline import voice_align

        sys.path.insert(0, str(REPO_ROOT / "brands" / "geoverum" / "analysis"))
        import validate_spec

        fixtures = Path(__file__).resolve().parent / "fixtures"
        spec = json.loads((fixtures / "visual_audit_spec.json").read_text(encoding="utf-8"))
        self.assertEqual(validate_spec.validate_spec_dict(spec), [])
        ir = validate_spec.spec_to_director_ir(spec)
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
            self.assertEqual(res["total_frames"], 300)

        words = voice_align.normalize_word_timestamps(
            json.loads((fixtures / "visual_audit_words.json").read_text(encoding="utf-8"))
        )
        expected_cap = json.loads((fixtures / "visual_audit_captions.json").read_text(encoding="utf-8"))
        self.assertEqual(voice_align.build_fframes_captions_document(words), expected_cap)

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
            craft_findings=[{"rule": "no_bbox_collision", "severity": "high", "frame": 60, "detail": "edge"}],
            lint_findings=[],
            ground_truth_qc=None,
            voice_qc=None,
            trace_index_base=1,
        )
        self.assertEqual([s["beat_id"] for s in rep["repair_signals"]], ["b1"])
        self.assertIn("b2", rep["frozen_beats"])
        self.assertNotIn("b1", rep["frozen_beats"])

        # __global__ fault must NOT freeze all beats
        rep_glob = critic_loop.evaluate_critic(
            ir,
            craft_findings=[],
            lint_findings=[],
            ground_truth_qc=None,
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

    def test_orchestrator_fails_on_crashed_stage_and_lints_example_dir_not_kit_src(self) -> None:
        import tempfile
        from studio.pipeline import orchestrator

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            spec = tmp_path / "episode_spec.json"
            out = tmp_path / "out"
            plan = orchestrator.build_dag_plan(
                target_dir=REPO_ROOT / "brands" / "geoverum" / "kit",
                spec_path=spec,
                out_dir=out,
                mode="example",
                example_name="visual_audit",
            )
            lint_node = next(n for n in plan[3] if n["name"] == "lint_anti_slop")
            self.assertIn("examples/visual_audit", " ".join(lint_node["cmd"]))

            # Crashing allow_nonzero node (exit 2 / missing JSON) must be ok=False
            bad_node = {
                "name": "verify_craft",
                "cmd": [sys.executable, "-c", "import sys; sys.exit(2)"],
                "env": {},
                "capture_json": str(out / "craft_report.json"),
                "allow_nonzero": True,
                "expect_json": str(out / "craft_report.json"),
            }
            out.mkdir(parents=True, exist_ok=True)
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

    def test_critic_and_orchestrator_wire_v3_rules_preview_dir_and_transcript(self) -> None:
        import tempfile
        from studio.pipeline import critic_loop, orchestrator

        self.assertEqual(critic_loop.classify_fault("local_text_contrast"), "F_layout")
        self.assertEqual(critic_loop.classify_fault("stereo_phase_correlation_median"), "F_timing")
        self.assertEqual(critic_loop.classify_fault("camera_always_moving"), "F_timing")

        with tempfile.TemporaryDirectory() as td:
            td_path = Path(td)
            prev_dir = td_path / "preview"
            prev_dir.mkdir()
            plan = orchestrator.build_dag_plan(
                target_dir=td_path,
                spec_path=td_path / "spec.json",
                out_dir=td_path / "out",
                words_json=td_path / "words.json",
                mp4_path=td_path / "final.mp4",
                preview_dir=prev_dir,
            )
            stage4 = {n["name"]: n["cmd"] for n in plan[3]}
            self.assertIn("--preview-dir", stage4["verify_craft"])
            self.assertIn(str(prev_dir), stage4["verify_craft"])
            self.assertIn("--transcript", stage4["ground_truth_mp4"])
            self.assertIn(str(td_path / "out" / "captions.json"), stage4["ground_truth_mp4"])


if __name__ == "__main__":
    unittest.main()
