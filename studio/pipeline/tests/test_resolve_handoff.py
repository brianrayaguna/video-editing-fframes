#!/usr/bin/env python3
"""Unit tests for studio/pipeline/resolve_handoff.py."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

PIPELINE_DIR = Path(__file__).resolve().parents[1]
if str(PIPELINE_DIR) not in sys.path:
    sys.path.insert(0, str(PIPELINE_DIR))

from resolve_handoff import (  # noqa: E402
    MediaProbeInfo,
    package_resolve_handoff,
    parse_audio_stems,
    verify_video_probe,
)


def _sample_ir() -> dict:
    return {
        "episode_id": "geoverum-ep999-test",
        "brand": "geoverum",
        "fps": 30,
        "width": 1080,
        "height": 1920,
        "acts": [
            {
                "id": "act1_intro",
                "range": {
                    "start": {"value": 0, "rate": 30},
                    "duration": {"value": 60, "rate": 30},
                },
                "world": "satellite",
                "value_shift": {
                    "story_value": "tension",
                    "start_charge": "positive",
                    "end_charge": "negative",
                    "turning_point_s": 1.0,
                    "information_gap": "Why does the border bend?",
                },
                "transition_out": "white_bar_wipe",
            },
            {
                "id": "act2_payoff",
                "range": {
                    "start": {"value": 60, "rate": 30},
                    "duration": {"value": 60, "rate": 30},
                },
                "world": "parchment_1963",
                "value_shift": {
                    "story_value": "clarity",
                    "start_charge": "negative",
                    "end_charge": "positive",
                    "turning_point_s": 3.0,
                    "information_gap": "Decree 1987 moved the line",
                },
                "transition_out": "none",
            },
        ],
        "beats": [
            {
                "id": "b1",
                "act_id": "act1_intro",
                "range": {
                    "start": {"value": 0, "rate": 30},
                    "duration": {"value": 60, "rate": 30},
                },
                "world": "satellite",
                "camera_regime": "hold_micro_creep",
                "pattern_interrupt_kind": "white_bar_wipe",
                "visual_anticipation_lead_f": -3,
                "audio_prelap_f": -4,
                "focal_labels_max": 2,
                "narration_anchor_word": "border",
                "transition_out": "white_bar_wipe",
                "frozen": False,
            },
            {
                "id": "b2",
                "act_id": "act2_payoff",
                "range": {
                    "start": {"value": 60, "rate": 30},
                    "duration": {"value": 60, "rate": 30},
                },
                "world": "parchment_1963",
                "camera_regime": "slow_drift",
                "pattern_interrupt_kind": "color_world_shift",
                "visual_anticipation_lead_f": -3,
                "audio_prelap_f": -3,
                "focal_labels_max": 2,
                "narration_anchor_word": "decree",
                "transition_out": "none",
                "frozen": True,
            },
        ],
    }


def _fake_prober(
    *,
    fps: float = 30.0,
    codec: str = "prores",
    frame_count: int = 120,
    audio_duration_s: float = 4.0,
    audio_sample_rate: int = 48000,
) -> callable:
    def _probe(path: Path) -> MediaProbeInfo:
        is_audio = path.suffix == ".wav"
        return MediaProbeInfo(
            path=str(path),
            codec_name="pcm_s24le" if is_audio else codec,
            pix_fmt=None if is_audio else "yuv422p10le",
            width=None if is_audio else 1080,
            height=None if is_audio else 1920,
            fps=None if is_audio else fps,
            frame_count=None if is_audio else frame_count,
            duration_s=audio_duration_s if is_audio else (frame_count / fps),
            color_primaries=None if is_audio else "bt709",
            color_transfer=None if is_audio else "bt709",
            color_space=None if is_audio else "bt709",
            audio_sample_rate=audio_sample_rate if is_audio else None,
            audio_channels=2 if is_audio else None,
        )

    return _probe


class ResolveHandoffTests(unittest.TestCase):
    def test_otiod_and_otioz_bundle_disambiguates_collisions_and_clamps_audio(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ir_path = root / "director_ir.json"
            ir_path.write_text(json.dumps(_sample_ir()), encoding="utf-8")

            # Deliberately give V1 and V2 the exact same basename in different directories
            dir_v1 = root / "pass1"
            dir_v2 = root / "pass2"
            dir_v1.mkdir()
            dir_v2.mkdir()
            v1 = dir_v1 / "render.mov"
            v2 = dir_v2 / "render.mov"
            vo = root / "a1_voice.wav"
            v1.write_bytes(b"v1-clean-data")
            v2.write_bytes(b"v2-overlay-data")
            vo.write_bytes(b"audio-data")

            out_dir = root / "handoff"
            report = package_resolve_handoff(
                ir_path=ir_path,
                out_dir=out_dir,
                video_master=v1,
                overlay_alpha=v2,
                audio_stems=[("A1_Voice", vo)],
                split_by="act",
                emit_otioz=True,
                prober=_fake_prober(fps=30.0, codec="prores", frame_count=120, audio_duration_s=3.0),
            )

            self.assertEqual(report["status"], "OK")
            self.assertEqual(report["format"], "otioz")
            bundle = out_dir / "geoverum-ep999-test.otiod"
            self.assertTrue((bundle / "version.txt").is_file())
            self.assertEqual((bundle / "media" / "render.mov").read_bytes(), b"v1-clean-data")
            self.assertEqual((bundle / "media" / "v2_render.mov").read_bytes(), b"v2-overlay-data")

            otio = json.loads((bundle / "content.otio").read_text(encoding="utf-8"))
            tracks = otio["tracks"]["children"]
            self.assertEqual(
                tracks[0]["children"][0]["media_references"]["DEFAULT_MEDIA"]["target_url"],
                "media/render.mov",
            )
            self.assertEqual(
                tracks[1]["children"][0]["media_references"]["DEFAULT_MEDIA"]["target_url"],
                "media/v2_render.mov",
            )
            # 3.0s WAV @ 30fps = 90 frames (clamped instead of overrunning to 120f)
            self.assertEqual(tracks[2]["children"][0]["source_range"]["duration"]["value"], 90.0)

            otioz = out_dir / "geoverum-ep999-test.otioz"
            self.assertTrue(otioz.is_file())
            with zipfile.ZipFile(otioz, "r") as zf:
                names = set(zf.namelist())
                self.assertIn("version.txt", names)
                self.assertIn("content.otio", names)
                self.assertIn("media/render.mov", names)
                self.assertIn("media/v2_render.mov", names)
                for info in zf.infolist():
                    self.assertEqual(info.compress_type, zipfile.ZIP_STORED)

    def test_fps_mismatch_and_short_video_fail_fast(self) -> None:
        ir = _sample_ir()
        bad_fps = _fake_prober(fps=24.0, codec="prores", frame_count=120)(Path("/tmp/bad.mov"))
        errs, _ = verify_video_probe(bad_fps, ir)
        self.assertTrue(any("FPS mismatch" in e for e in errs))

        short_vid = _fake_prober(fps=30.0, codec="prores", frame_count=90)(Path("/tmp/short.mov"))
        errs2, _ = verify_video_probe(short_vid, ir)
        self.assertTrue(any("Duration mismatch" in e for e in errs2))

    def test_parse_audio_stems_validates_format(self) -> None:
        stems = parse_audio_stems(["A1_Voice=/tmp/vo.wav", "A2_Music=/tmp/bgm.wav"])
        self.assertEqual(len(stems), 2)
        self.assertEqual(stems[0][0], "A1_Voice")
        with self.assertRaises(ValueError):
            parse_audio_stems(["missing_equals_sign"])

    def test_emit_transitions_audio_stem_start_and_44100_warning(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ir = _sample_ir()
            ir["acts"][0]["transition_out"] = "cross_dissolve"
            ir_path = root / "director_ir.json"
            ir_path.write_text(json.dumps(ir), encoding="utf-8")

            v1 = root / "master.mov"
            vo = root / "vo.wav"
            v1.write_bytes(b"v1")
            vo.write_bytes(b"vo")

            out_dir = root / "handoff"
            report = package_resolve_handoff(
                ir_path=ir_path,
                out_dir=out_dir,
                video_master=v1,
                audio_stems=[("A1_Voice", vo)],
                audio_stem_starts={"A1_Voice": 15},
                emit_transitions=True,
                split_by="act",
                prober=_fake_prober(
                    fps=30.0,
                    codec="prores",
                    frame_count=120,
                    audio_duration_s=3.0,
                    audio_sample_rate=44100,
                ),
            )
            self.assertTrue(
                any("44100 Hz" in w and "48000 Hz" in w for w in report["warnings"]),
                report["warnings"],
            )
            otio = json.loads(Path(report["otio_file"]).read_text(encoding="utf-8"))
            v1_items = otio["tracks"]["children"][0]["children"]
            self.assertTrue(
                any(item.get("OTIO_SCHEMA") == "Transition.1" for item in v1_items),
                v1_items,
            )
            a1_items = otio["tracks"]["children"][1]["children"]
            self.assertEqual(a1_items[0]["OTIO_SCHEMA"], "Gap.1")
            self.assertEqual(a1_items[0]["source_range"]["duration"]["value"], 15.0)


if __name__ == "__main__":
    unittest.main()
