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


if __name__ == "__main__":
    unittest.main()
