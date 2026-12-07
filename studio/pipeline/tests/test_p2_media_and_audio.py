#!/usr/bin/env python3
"""Unit tests for studio/pipeline/audio_features.py and studio/pipeline/media_prep.py."""

from __future__ import annotations

import math
import struct
import sys
import tempfile
import unittest
import wave
from pathlib import Path

PIPELINE_DIR = Path(__file__).resolve().parents[1]
if str(PIPELINE_DIR) not in sys.path:
    sys.path.insert(0, str(PIPELINE_DIR))


def _write_mono_wav(path: Path, samples: list[float], sample_rate: int = 48000) -> None:
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(sample_rate)
        packed = bytearray()
        for s in samples:
            v = max(-1.0, min(1.0, s))
            packed.extend(struct.pack("<h", int(round(v * 32767.0))))
        wf.writeframes(bytes(packed))


class AudioFeaturesAndMediaPrepTests(unittest.TestCase):
    def test_audio_features_detects_burst_onset_and_handles_silence(self) -> None:
        import audio_features

        with tempfile.TemporaryDirectory() as td:
            td_path = Path(td)
            sr = 48000
            # 1.0 s audio: silence for 0.5 s then 440 Hz burst for 0.2 s
            burst_samples = [0.0] * (sr // 2)
            for i in range(int(sr * 0.2)):
                burst_samples.append(0.8 * math.sin(2.0 * math.pi * 440.0 * i / sr))
            burst_samples.extend([0.0] * (sr - len(burst_samples)))
            burst_wav = td_path / "burst.wav"
            _write_mono_wav(burst_wav, burst_samples, sr)

            feat = audio_features.extract_audio_features(burst_wav, fps=30)
            self.assertEqual(feat["fps"], 30)
            self.assertEqual(len(feat["frames"]), 30)
            self.assertTrue(
                any(13 <= f <= 17 for f in feat["onset_frames"]),
                f"expected onset near frame 15, got {feat['onset_frames']}",
            )
            f16 = feat["frames"][16]
            self.assertGreater(f16["mid"], f16["sub"])

            silent_wav = td_path / "silent.wav"
            _write_mono_wav(silent_wav, [0.0] * (sr // 2), sr)
            sfeat = audio_features.extract_audio_features(silent_wav, fps=30)
            self.assertEqual(sfeat["onset_frames"], [])
            for fr in sfeat["frames"]:
                for k in ("rms", "sub", "low", "mid", "high"):
                    self.assertTrue(math.isfinite(fr[k]))
                    self.assertEqual(fr[k], 0.0)

    def test_media_prep_builds_safe_aspect_fit_and_restoration_commands(self) -> None:
        import media_prep

        src = Path("/tmp/in.mov")
        dst = Path("/tmp/out.mp4")

        fit_cmd = media_prep.build_aspect_fit_cmd(src, dst, 1080, 1920, mode="pillarbox_blur")
        joined = " ".join(fit_cmd)
        self.assertIn("force_original_aspect_ratio=decrease", joined)
        self.assertIn("boxblur", joined)
        self.assertIn("bt709", joined)

        crop_cmd = media_prep.build_aspect_fit_cmd(src, dst, 1081, 1921, mode="cover_crop")
        joined_crop = " ".join(crop_cmd)
        # Even-dimension enforcement for yuv420p
        self.assertIn("1080", joined_crop)
        self.assertIn("1920", joined_crop)
        self.assertIn("force_original_aspect_ratio=increase", joined_crop)

        restore_cmd = media_prep.build_archival_restore_cmd(
            src, dst, deinterlace=True, deflicker=True, denoise=True
        )
        joined_r = " ".join(restore_cmd)
        self.assertIn("bwdif", joined_r)
        self.assertIn("deflicker", joined_r)
        self.assertIn("hqdn3d", joined_r)
        self.assertIn("bt709", joined_r)

        retime_cmd = media_prep.build_cfr_retime_cmd(src, dst, fps=30.0, optical_flow=True)
        joined_t = " ".join(retime_cmd)
        self.assertIn("minterpolate", joined_t)
        self.assertIn("cfr", joined_t)

        # Speed != 1.0 emits cascaded atempo filter for audio sync, and aspect-fit normalizes non-square SAR first.
        fast_cmd = media_prep.build_cfr_retime_cmd(src, dst, fps=30.0, speed=4.0)
        joined_fast = " ".join(fast_cmd)
        self.assertIn("-af atempo=2.0,atempo=2.0", joined_fast)
        self.assertIn("scale=trunc(iw*sar/2)*2:trunc(ih/2)*2,setsar=1", joined)
        self.assertIn("scale=trunc(iw*sar/2)*2:trunc(ih/2)*2,setsar=1", joined_crop)

        audio_wav_cmd = media_prep.build_audio_retime_cmd(
            Path("/tmp/vo.mp3"), Path("/tmp/vo_1_3x.wav"), speed=1.3, channels=1
        )
        joined_audio = " ".join(audio_wav_cmd)
        self.assertIn("-vn", joined_audio)
        self.assertIn("-af atempo=1.30000", joined_audio)
        self.assertIn("-ac 1", joined_audio)
        self.assertIn("-ar 48000", joined_audio)
        self.assertIn("-c:a pcm_s24le", joined_audio)


if __name__ == "__main__":
    unittest.main()
