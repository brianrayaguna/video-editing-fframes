#!/usr/bin/env python3
"""Unit and integration tests for brand_profile, broadcast voice_align, studio_qc, rights_audit, critic & orchestrator."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))


class BrandProfileAndVoiceBroadcastTests(unittest.TestCase):
    def test_brand_profile_resolves_studio_default_and_geoverum(self) -> None:
        from studio.pipeline.brand_profile import load_brand_profile

        default_prof = load_brand_profile("studio-default", repo_root=REPO_ROOT)
        self.assertEqual(default_prof.brand_id, "studio-default")
        self.assertIsNone(default_prof.analysis_dir)
        self.assertEqual(default_prof.loudness_profile, "social_youtube")

        geo_prof = load_brand_profile("geoverum", repo_root=REPO_ROOT)
        self.assertEqual(geo_prof.brand_id, "geoverum")
        self.assertIsNotNone(geo_prof.tokens_dir)
        self.assertTrue((geo_prof.tokens_dir / "motion.tokens.json").exists())
        self.assertEqual(geo_prof.loudness_profile, "geoverum")

    def test_broadcast_subtitle_qc_cps_lines_gap_sdh_and_shot_snap(self) -> None:
        from studio.pipeline import voice_align

        bad_cues = [
            {
                "start": 0.0,
                "end": 0.5,
                "text": "This line is way too long to read within half a second flat",
            },
            {
                "start": 0.51,  # < 2 frames gap at 30 fps (0.066s)
                "end": 3.0,
                "text": "Line one\nLine two\nLine three",
            },
        ]
        qc = voice_align.evaluate_broadcast_subtitle_qc(bad_cues, fps=30, max_cps=20.0)
        rules = {f["rule"] for f in qc["findings"]}
        self.assertIn("subtitle_reading_speed_cps", rules)
        self.assertIn("subtitle_max_lines", rules)
        self.assertIn("subtitle_max_chars_per_line", rules)
        self.assertIn("subtitle_min_frame_gap", rules)

        sdh_cues = [
            {"start": 0.0, "end": 2.0, "text": "[thunder rumbles]\nWe cross the strait"},
            {"start": 2.2, "end": 4.2, "text": "(engine roars)\nHold the heading"},
        ]
        sdh_qc = voice_align.evaluate_broadcast_subtitle_qc(sdh_cues, fps=30, max_cps=20.0, preserve_sdh=True)
        self.assertEqual(sdh_qc["status"], "PASS", sdh_qc)

        # Shot change at frame 60 (2.0s): cue starting at frame 56 (4f before cut -> <=7f red zone) snaps forward to cut 60
        cues_to_snap = [
            {"start": round(56 / 30.0, 4), "end": round(90 / 30.0, 4), "text": "Snap forward"},
        ]
        snapped = voice_align.snap_cues_to_shot_changes(cues_to_snap, cut_frames=[60], fps=30)
        self.assertEqual(int(round(snapped[0]["start"] * 30)), 60)
        self.assertGreater(snapped[0]["end"], snapped[0]["start"])

    def test_voice_align_flags_one_word_cue_and_matches_multiword_keywords(self) -> None:
        from studio.pipeline import voice_align

        words = [
            {"text": "Across", "start": 0.0, "end": 0.22},
            {"text": "the", "start": 0.25, "end": 0.42},
            {"text": "Red", "start": 0.48, "end": 0.72},
            {"text": "Sea", "start": 0.75, "end": 1.05},
            {"text": "shipping", "start": 1.35, "end": 1.72},
            {"text": "corridor", "start": 1.75, "end": 2.05},
        ]
        one_word_cues = [{"start": 0.0, "end": 0.22, "words": [words[0]]}]
        qc = voice_align.evaluate_voice_qc(one_word_cues, words, brand="studio-default")
        self.assertTrue(any(f["rule"] == "phrase_word_count" for f in qc["findings"]), qc)

        anchors = voice_align.build_keyword_anchors(words, keywords=["red sea"], fps=30, visual_lead_f=-3, audio_prelap_f=-3.5)
        self.assertEqual(len(anchors), 1)
        self.assertEqual(anchors[0]["word_frame"], int(round(0.48 * 30)))


class StudioQcTests(unittest.TestCase):
    def test_studio_qc_clean_clip_strobe_pse_hazard_perceptual_and_scopes(self) -> None:
        import subprocess
        from studio.pipeline import studio_qc

        with tempfile.TemporaryDirectory() as td:
            td_path = Path(td)
            clean_mp4 = td_path / "clean.mp4"
            # Generate 2s 30fps BT.709 clip with moving gradient + -14 LUFS-ish 48kHz audio
            subprocess.run(
                [
                    "ffmpeg", "-y", "-v", "error",
                    "-f", "lavfi", "-i", "testsrc2=size=320x180:rate=30:duration=2.0",
                    "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=2.0,volume=-11dB",
                    "-vf", "setparams=colorspace=bt709:color_primaries=bt709:color_trc=bt709:range=tv",
                    "-c:v", "libx264", "-pix_fmt", "yuv420p", "-g", "60",
                    "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv",
                    "-c:a", "aac", "-b:a", "192k", "-ar", "48000",
                    str(clean_mp4),
                ],
                check=True,
            )

            scopes_dir = td_path / "scopes"
            report = studio_qc.run_studio_qc(
                clean_mp4,
                audio_profile="social_youtube",
                reference_mp4=clean_mp4,
                render_scopes_dir=scopes_dir,
            )
            self.assertEqual(report["pse"]["violations"], [], report["pse"])
            self.assertTrue(report["container_color"]["color_ok"], report["container_color"])
            self.assertTrue(report["container_color"]["cfr_ok"], report["container_color"])
            self.assertEqual(report["container_color"]["audio_sample_rate"], 48000)
            self.assertGreaterEqual(report["perceptual"]["ssim"], 0.999)
            self.assertIsInstance(report["perceptual"]["vmaf_available"], bool)
            self.assertTrue((scopes_dir / "scopes.png").exists())
            self.assertGreater((scopes_dir / "scopes.png").stat().st_size, 1024)

            # Generate 2s 30fps 10Hz full-screen strobe hazard (black/white alternating every 1-2 frames)
            strobe_mp4 = td_path / "strobe.mp4"
            subprocess.run(
                [
                    "ffmpeg", "-y", "-v", "error",
                    "-f", "lavfi", "-i", "color=c=white:s=160x90:r=30:d=2.0,geq=lum='if(mod(N,2),255,0)':cb=128:cr=128",
                    "-c:v", "libx264", "-pix_fmt", "yuv420p",
                    str(strobe_mp4),
                ],
                check=True,
            )
            pse = studio_qc.check_pse_flashes(strobe_mp4, fps=30.0)
            self.assertTrue(
                any(v["rule"] == "PSE_LUMINANCE_FLASH_VIOLATION" for v in pse["violations"]),
                pse,
            )


class RightsAuditTests(unittest.TestCase):
    def test_rights_audit_passes_cleared_manifest_and_blocks_uncleared_assets(self) -> None:
        from studio.pipeline import rights_audit

        with tempfile.TemporaryDirectory() as td:
            td_path = Path(td)
            valid_manifest = td_path / "rights_valid.json"
            valid_manifest.write_text(
                json.dumps({
                    "episode_id": "studio-ep001-demo",
                    "chain_of_title_owner": "Studio Producer",
                    "pii_and_trademark_cleared": True,
                    "fonts": [{"family": "PT Serif", "license": "SIL OFL 1.1"}],
                    "music": [
                        {
                            "title": "Pulse Theme",
                            "provider": "Epidemic Sound",
                            "sync_cleared": True,
                            "master_cleared": True,
                            "content_id_status": "cleared",
                        }
                    ],
                    "archival_media": [
                        {
                            "asset": "1960_atlas.jpg",
                            "license_type": "public_domain",
                            "attribution": "Library of Congress (Public Domain)",
                        }
                    ],
                    "cartographic_datasets": [
                        {"dataset_id": "natural-earth-10m-vector", "credit_on_screen": "Map data: Natural Earth"}
                    ],
                    "fact_checks": [
                        {
                            "claim": "Strait of Gibraltar narrows to 14 km",
                            "source_url": "https://www.britannica.com/place/Strait-of-Gibraltar",
                            "verified": True,
                            "geopolitical_borders_verified": True,
                        }
                    ],
                }),
                encoding="utf-8",
            )
            ok_rep = rights_audit.audit_rights_manifest(valid_manifest, repo_root=REPO_ROOT)
            self.assertEqual(ok_rep["status"], "PASS", ok_rep)

            bad_manifest = td_path / "rights_bad.json"
            bad_manifest.write_text(
                json.dumps({
                    "episode_id": "studio-ep002-bad",
                    "chain_of_title_owner": "",
                    "pii_and_trademark_cleared": False,
                    "fonts": [{"family": "UnlicensedCommercialSans", "license": "commercial"}],
                    "music": [
                        {
                            "title": "Copyright Song",
                            "provider": "Unknown",
                            "sync_cleared": False,
                            "master_cleared": False,
                            "content_id_status": "uncleared",
                        }
                    ],
                    "archival_media": [{"asset": "clip.mp4", "license_type": "creative_commons", "attribution": ""}],
                    "cartographic_datasets": [{"dataset_id": "natural-earth-10m-vector", "credit_on_screen": ""}],
                    "fact_checks": [{"claim": "Unverified stat", "source_url": "", "verified": False}],
                }),
                encoding="utf-8",
            )
            bad_rep = rights_audit.audit_rights_manifest(bad_manifest, repo_root=REPO_ROOT)
            self.assertEqual(bad_rep["status"], "FAIL", bad_rep)
            rules = {f["rule"] for f in bad_rep["hard_failures"]}
            self.assertIn("FONT_LICENSE_UNVERIFIED", rules)
            self.assertIn("MUSIC_CLEARANCE_MISSING", rules)
            self.assertIn("FACT_CHECK_UNVERIFIED", rules)
            self.assertIn("PII_TRADEMARK_UNCLEARED", rules)


class CriticAndOrchestratorIntegrationTests(unittest.TestCase):
    def test_orchestrator_studio_default_dag_is_brand_neutral_and_wires_new_gates(self) -> None:
        from studio.pipeline import orchestrator

        with tempfile.TemporaryDirectory() as td:
            td_path = Path(td)
            plan = orchestrator.build_dag_plan(
                target_dir=td_path / "ep",
                spec_path=td_path / "blueprint.json",
                out_dir=td_path / "out",
                brand="studio-default",
                mp4_path=td_path / "out.mp4",
                rights_manifest=td_path / "rights.json",
                prev_report=td_path / "prev_critic.json",
                vlm_backend="cmd",
                vlm_cmd="echo []",
                run_studio_qc=True,
                run_resolve_handoff=True,
            )
            all_nodes = [n for stage in plan for n in stage]
            names = {n["name"] for n in all_nodes}
            self.assertIn("director_validate", names)
            self.assertIn("studio_qc", names)
            self.assertIn("rights_audit", names)
            self.assertIn("resolve_handoff", names)
            self.assertNotIn("lint_anti_slop", names)

            for node in all_nodes:
                cmd_str = " ".join(node["cmd"])
                self.assertNotIn("brands/geoverum", cmd_str, f"brand leak in {node['name']}: {cmd_str}")

            critic_node = next(n for n in all_nodes if n["name"] == "critic_loop")
            self.assertIn("--prev-report", critic_node["cmd"])
            self.assertIn("--vlm-backend", critic_node["cmd"])
            self.assertIn("--studio-qc", critic_node["cmd"])
            self.assertIn("--rights-audit", critic_node["cmd"])

    def test_critic_routes_act_faults_to_all_non_frozen_beats_and_ingests_studio_qc_and_rights(self) -> None:
        from studio.pipeline import critic_loop

        ir = {
            "episode_id": "studio-ep001",
            "fps": 30,
            "beats": [
                {"id": "b1", "act_id": "act1", "range": {"start": {"value": 0, "rate": 30}, "duration": {"value": 30, "rate": 30}}, "frozen": False},
                {"id": "b2", "act_id": "act2", "range": {"start": {"value": 30, "rate": 30}, "duration": {"value": 30, "rate": 30}}, "frozen": False},
                {"id": "b3", "act_id": "act2", "range": {"start": {"value": 60, "rate": 30}, "duration": {"value": 30, "rate": 30}}, "frozen": False},
            ],
        }
        report = critic_loop.evaluate_critic(
            ir=ir,
            craft_findings=[{"rule": "camera_calm_during_read", "beat_id": "act2", "detail": "Act2 fast"}],
            lint_findings=[],
            ground_truth_qc=None,
            voice_qc=None,
            studio_qc={"hard_failures": [{"rule": "PSE_LUMINANCE_FLASH_VIOLATION", "frame": 5, "detail": "Strobe"}]},
            rights_audit={"hard_failures": [{"rule": "MUSIC_CLEARANCE_MISSING", "detail": "Unclear track"}]},
            brand="studio-default",
            trace_index_base=0,
        )
        by_beat = {s["beat_id"]: s for s in report["repair_signals"]}
        self.assertIn("b2", by_beat)
        self.assertIn("b3", by_beat)
        self.assertEqual(by_beat["b1"]["fault_type"], "F_timing")
        self.assertEqual(by_beat["__global__"]["fault_type"], "F_retrieval")

    def test_review_fixes_eof_freeze_brng_broadcast_vtt_rights_and_prior_frozen(self) -> None:
        import subprocess
        from studio.pipeline import critic_loop, rights_audit, studio_qc, voice_align

        with tempfile.TemporaryDirectory() as td:
            td_path = Path(td)
            # 1. EOF freeze + out-of-range BRNG clipping detection in studio_qc
            freeze_mp4 = td_path / "eof_freeze.mp4"
            subprocess.run(
                [
                    "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                    "-f", "lavfi", "-i", "color=c=0x4080c0:s=160x90:d=3.0:r=30",
                    "-vf", "format=yuv420p,setparams=colorspace=bt709:color_primaries=bt709:color_trc=bt709:range=tv",
                    "-c:v", "libx264", "-pix_fmt", "yuv420p", str(freeze_mp4),
                ],
                check=True,
            )
            defects = studio_qc.check_visual_defects(freeze_mp4, min_freeze_s=2.0)
            self.assertTrue(len(defects["freeze_intervals"]) >= 1, defects)
            self.assertTrue(defects["freeze_intervals"][0].get("to_eof"))

            clip_mp4 = td_path / "clipped_brng.mp4"
            subprocess.run(
                [
                    "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                    "-f", "lavfi", "-i", "color=c=white:s=160x90:d=0.5:r=30",
                    "-vf", "format=yuv420p,geq=lum=255:cb=128:cr=128",
                    "-c:v", "libx264", "-pix_fmt", "yuv420p", "-color_range", "pc", str(clip_mp4),
                ],
                check=True,
            )
            qc_clip = studio_qc.run_studio_qc(clip_mp4, allow_no_audio=True)
            self.assertGreater(qc_clip["visual_defects"]["max_brng_ratio"], 0.5)
            self.assertIn("OUT_OF_GAMUT_CLIPPING", {h["rule"] for h in qc_clip["hard_failures"]})

            # 2. voice_align --subtitle + --broadcast-mode preserves multi-line cues & clamps nested words
            vtt_path = td_path / "netflix.vtt"
            vtt_path.write_text(
                "WEBVTT\n\n00:00:00.500 --> 00:00:02.500\nFirst calm line here.\nSecond clean line.\n",
                encoding="utf-8",
            )
            out_cap = td_path / "out_cap.json"
            proc = subprocess.run(
                [
                    sys.executable,
                    str(REPO_ROOT / "studio/pipeline/voice_align.py"),
                    "--subtitle", str(vtt_path),
                    "--brand", "studio-default",
                    "--broadcast-mode",
                    "--out-captions", str(out_cap),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
            cap_doc = json.loads(out_cap.read_text(encoding="utf-8"))
            self.assertIn("\n", cap_doc["cues"][0]["text"])

            snapped = voice_align.snap_cues_to_shot_changes(
                [{
                    "start": 0.9, "end": 2.1, "text": "hello world",
                    "words": [
                        {"text": "hello", "start": 0.9, "end": 1.4},
                        {"text": "world", "start": 1.4, "end": 2.1},
                    ],
                }],
                cut_frames=[30, 60],
                fps=30,
            )
            c0 = snapped[0]
            self.assertGreaterEqual(c0["words"][0]["start"], c0["start"])
            self.assertLessEqual(c0["words"][-1]["end"], c0["end"])

            # 3. rights_audit rejects unlisted SIL OFL font without proof & geopolitical_borders_verified=False
            bad_manifest = td_path / "bad_rights.json"
            bad_manifest.write_text(
                json.dumps({
                    "episode_id": "ep-bad",
                    "chain_of_title_owner": "Studio",
                    "pii_and_trademark_cleared": True,
                    "fonts": [{"family": "UnlistedMysteryFont", "license": "SIL OFL 1.1"}],
                    "music": [],
                    "archival_media": [],
                    "cartographic_datasets": [],
                    "fact_checks": [{
                        "claim": "Border runs north",
                        "source_url": "https://example.org/treaty",
                        "verified": True,
                        "geopolitical_borders_verified": False,
                    }],
                }),
                encoding="utf-8",
            )
            r_rep = rights_audit.audit_rights_manifest(bad_manifest)
            r_rules = {h["rule"] for h in r_rep["hard_failures"]}
            self.assertIn("FONT_LICENSE_UNVERIFIED", r_rules)
            self.assertIn("MAP_BORDERS_UNVERIFIED", r_rules)

            # 4. critic_loop preserves prior_frozen beats when routing act-level faults
            ir = {
                "episode_id": "studio-ep002",
                "fps": 30,
                "beats": [
                    {"id": "b1", "act_id": "act1", "range": {"start": {"value": 0, "rate": 30}, "duration": {"value": 30, "rate": 30}}, "frozen": False},
                    {"id": "b2", "act_id": "act1", "range": {"start": {"value": 30, "rate": 30}, "duration": {"value": 30, "rate": 30}}, "frozen": False},
                ],
            }
            rep = critic_loop.evaluate_critic(
                ir=ir,
                craft_findings=[{"rule": "camera_calm_during_read", "beat_id": "act1", "detail": "Act1 fast"}],
                lint_findings=[],
                ground_truth_qc=None,
                voice_qc=None,
                prev_report={"iteration": 1, "frozen_beats": ["b1"]},
                brand="studio-default",
            )
            self.assertIn("b1", rep["frozen_beats"])
            self.assertEqual([s["beat_id"] for s in rep["repair_signals"]], ["b2"])


if __name__ == "__main__":
    unittest.main()
