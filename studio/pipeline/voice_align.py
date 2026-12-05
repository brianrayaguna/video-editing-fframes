#!/usr/bin/env python3
"""Deterministic speech/caption QA, keyword anchoring, and fframes-strict captions.json builder.

Uses Python stdlib + NumPy only. Optional external STT alignment can be plugged in via `--aligner-cmd`.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import shlex
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np

REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_TOKENS_DIR = REPO_ROOT / "brands" / "geoverum" / "tokens"

_CLEAN_TOKEN_RE = re.compile(r"[^a-z0-9]+")


def normalize_word_timestamps(payload: dict | list) -> list[dict]:
    """Normalize Whisper, ElevenLabs, Deepgram, or fframes cue JSON into ordered word dicts."""
    raw_words: list[dict] = []
    if isinstance(payload, list):
        raw_words = payload
    elif isinstance(payload, dict):
        if isinstance(payload.get("words"), list):
            raw_words = payload["words"]
        elif isinstance(payload.get("segments"), list):
            for seg in payload["segments"]:
                if isinstance(seg, dict) and isinstance(seg.get("words"), list):
                    raw_words.extend(seg["words"])
        elif isinstance(payload.get("cues"), list):
            for cue in payload["cues"]:
                if isinstance(cue, dict) and isinstance(cue.get("words"), list):
                    raw_words.extend(cue["words"])

    normalized: list[dict] = []
    prev_end = 0.0
    for item in raw_words:
        if not isinstance(item, dict):
            continue
        text = str(item.get("text", item.get("word", ""))).strip()
        if not text:
            continue
        start_r = round(max(prev_end, float(item["start"])), 4)
        end_r = round(float(item["end"]), 4)
        if end_r <= start_r:
            end_r = round(start_r + 0.01, 4)
        normalized.append({
            "text": text,
            "start": start_r,
            "end": end_r,
        })
        prev_end = end_r
    return normalized


def detect_uniform_interpolation(
    words: list[dict],
    cv_threshold: float = 0.02,
    min_words: int = 6,
) -> bool:
    """Return True when word durations look artificially uniformly interpolated (near-zero variance)."""
    if len(words) < min_words:
        return False
    durs = np.array([max(0.0, float(w["end"]) - float(w["start"])) for w in words], dtype=np.float64)
    mean = float(np.mean(durs))
    if mean <= 1e-6:
        return True
    cv = float(np.std(durs) / mean)
    return cv < cv_threshold


def _strip_single_period(text: str) -> str:
    if text.endswith("...") or not text.endswith("."):
        return text
    return text[:-1]


def slice_words_into_cues(
    words: list[dict],
    min_words: int = 2,
    max_words: int = 5,
    target_words: int = 3,
    strip_trailing_period: bool = True,
) -> list[dict]:
    """Group word timestamps into fframes-strict 2-5 word cues breaking cleanly on pauses/clauses."""
    if not words:
        return []

    cues: list[dict] = []
    buf: list[dict] = []

    def flush() -> None:
        if not buf:
            return
        cue_words: list[dict] = []
        for idx, w in enumerate(buf):
            txt = str(w["text"]).strip()
            if strip_trailing_period and idx == len(buf) - 1:
                txt = _strip_single_period(txt).strip()
            if not txt:
                continue
            cue_words.append({
                "text": txt,
                "start": round(float(w["start"]), 4),
                "end": round(float(w["end"]), 4),
            })
        if cue_words:
            cues.append({
                "start": cue_words[0]["start"],
                "end": cue_words[-1]["end"],
                "words": cue_words,
            })
        buf.clear()

    for idx, w in enumerate(words):
        if buf:
            gap = float(w["start"]) - float(buf[-1]["end"])
            prev_txt = str(buf[-1]["text"])
            ends_clause = prev_txt.endswith(("?", "!", "...", ".", ",", ";", ":"))
            remaining = len(words) - idx
            hit_target = len(buf) >= target_words and remaining >= min_words
            if gap >= 0.25 or len(buf) >= max_words or (ends_clause and len(buf) >= min_words) or hit_target:
                flush()
        buf.append(w)

    flush()
    return cues


def build_fframes_captions_document(
    words: list[dict],
    min_words: int = 2,
    max_words: int = 5,
    strip_trailing_period: bool = True,
) -> dict:
    """Return a strictly fframes-valid captions.json dict containing only top-level `cues`."""
    cues = slice_words_into_cues(
        words,
        min_words=min_words,
        max_words=max_words,
        strip_trailing_period=strip_trailing_period,
    )
    return {"cues": cues}


def _max_zero_breath_stretch_s(words: list[dict], breath_gap_s: float = 0.25) -> float:
    if len(words) < 2:
        return 0.0
    stretch_start = float(words[0]["start"])
    max_stretch = 0.0
    for i in range(1, len(words)):
        gap = float(words[i]["start"]) - float(words[i - 1]["end"])
        if gap >= breath_gap_s:
            max_stretch = max(max_stretch, float(words[i - 1]["end"]) - stretch_start)
            stretch_start = float(words[i]["start"])
    max_stretch = max(max_stretch, float(words[-1]["end"]) - stretch_start)
    return round(max_stretch, 3)


def evaluate_voice_qc(
    cues: list[dict],
    words: list[dict],
    tokens_dir: Path = DEFAULT_TOKENS_DIR,
) -> dict:
    motion = json.loads((tokens_dir / "motion.tokens.json").read_text(encoding="utf-8"))
    sub_tok = motion["geoverum"]["motion"]["subtitle_editorial"]
    wpm_target = float(sub_tok["narration_wpm_target"]["$value"])
    wpm_min, wpm_max = wpm_target - 13.0, wpm_target + 23.0  # [179.0, 215.0]

    findings: list[dict] = []
    if not words:
        return {
            "status": "FAIL",
            "wpm": 0.0,
            "median_words_per_phrase": 0.0,
            "max_zero_breath_stretch_s": 0.0,
            "findings": [{"rule": "words_non_empty", "severity": "high", "detail": "No word timestamps supplied."}],
        }

    if detect_uniform_interpolation(words):
        findings.append({
            "rule": "uniform_word_timing_interpolation",
            "severity": "high",
            "detail": "Word durations exhibit near-zero variance (evenly interpolated timings are forbidden).",
        })

    total_span_s = max(float(words[-1]["end"]) - float(words[0]["start"]), 1e-3)
    wpm = round(len(words) / (total_span_s / 60.0), 2)
    if not (wpm_min <= wpm <= wpm_max):
        findings.append({
            "rule": "narration_wpm_range",
            "severity": "high",
            "detail": f"Narration rate {wpm:.1f} WPM outside Geoverum target [{wpm_min:.0f}, {wpm_max:.0f}] WPM.",
        })

    cue_lengths: list[int] = []
    for idx, cue in enumerate(cues):
        c_words = cue.get("words", [])
        if isinstance(c_words, list) and c_words:
            cue_lengths.append(len(c_words))
            if len(c_words) < 1 or len(c_words) > 5:
                findings.append({
                    "rule": "phrase_word_count",
                    "severity": "medium",
                    "detail": f"Cue {idx} has {len(c_words)} words (expected 2-5 words).",
                })
            last_txt = str(c_words[-1].get("text", "")).strip()
        else:
            txt = str(cue.get("text", "")).strip()
            parts = txt.split()
            cue_lengths.append(len(parts))
            last_txt = parts[-1] if parts else ""

        if last_txt.endswith(".") and not last_txt.endswith("..."):
            findings.append({
                "rule": "no_trailing_period",
                "severity": "medium",
                "detail": f"Cue {idx} ends with a trailing period ('{last_txt}'); omit periods on captions.",
            })

    med_words = round(float(statistics.median(cue_lengths)), 2) if cue_lengths else 0.0
    max_stretch = _max_zero_breath_stretch_s(words, breath_gap_s=0.25)
    if max_stretch > 12.0:
        findings.append({
            "rule": "tts_breath_plateau",
            "severity": "high",
            "detail": f"Monotonic zero-breath stretch of {max_stretch:.2f}s (> 12.0s without >=0.25s pause).",
        })

    return {
        "status": "FAIL" if findings else "PASS",
        "wpm": wpm,
        "median_words_per_phrase": med_words,
        "max_zero_breath_stretch_s": max_stretch,
        "findings": findings,
    }


def build_keyword_anchors(
    words: list[dict],
    keywords: list[str],
    fps: int = 30,
    visual_lead_f: int = -3,
    audio_prelap_f: float = -3.5,
) -> list[dict]:
    """Map target narration keywords to frame indices with anticipation lead and whoosh pre-lap."""
    targets = {_CLEAN_TOKEN_RE.sub("", kw.lower()) for kw in keywords if kw.strip()}
    if not targets:
        return []

    anchors: list[dict] = []
    matched: set[str] = set()
    for w in words:
        norm = _CLEAN_TOKEN_RE.sub("", str(w["text"]).lower())
        if norm in targets and norm not in matched:
            start_s = float(w["start"])
            word_frame = int(round(start_s * fps))
            vis_frame = max(0, word_frame + int(visual_lead_f))
            aud_frame = max(0, int(math.floor(word_frame + float(audio_prelap_f))))
            anchors.append({
                "keyword": norm,
                "word_text": str(w["text"]),
                "word_start_s": round(start_s, 4),
                "word_frame": word_frame,
                "visual_lead_frame": vis_frame,
                "audio_prelap_frame": aud_frame,
            })
            matched.add(norm)
    return anchors


def _run_external_aligner(aligner_cmd: str, audio_path: Path) -> list[dict]:
    with tempfile.NamedTemporaryFile(suffix=".json", delete=False) as tf:
        tmp_out = Path(tf.name)
    try:
        rendered = aligner_cmd.format(audio=str(audio_path), out=str(tmp_out))
        subprocess.run(shlex.split(rendered), check=True)
        payload = json.loads(tmp_out.read_text(encoding="utf-8"))
        return normalize_word_timestamps(payload)
    finally:
        if tmp_out.exists():
            tmp_out.unlink()


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate word timestamps and build fframes-strict captions.json.")
    parser.add_argument("--words-json", type=Path, default=None, help="Pre-aligned word-timestamp JSON")
    parser.add_argument("--audio", type=Path, default=None, help="Audio file (used with --aligner-cmd)")
    parser.add_argument(
        "--aligner-cmd",
        type=str,
        default=None,
        help="Optional external aligner command template with {audio} and {out} placeholders",
    )
    parser.add_argument("--keywords", type=str, default="", help="Comma-separated anchor keywords")
    parser.add_argument("--tokens", type=Path, default=DEFAULT_TOKENS_DIR, help="Brand tokens directory")
    parser.add_argument("--fps", type=int, default=30)
    parser.add_argument("--out-captions", type=Path, default=None, help="Output path for fframes-strict captions.json")
    parser.add_argument("--out-anchors", type=Path, default=None, help="Output path for keyword_anchors.json")
    parser.add_argument("--out-qc", type=Path, default=None, help="Output path for voice_qc.json")
    parser.add_argument("--keep-trailing-period", action="store_true", help="Do not strip trailing periods before QC")
    args = parser.parse_args()

    if args.words_json is not None:
        words = normalize_word_timestamps(json.loads(args.words_json.read_text(encoding="utf-8")))
    elif args.aligner_cmd and args.audio:
        words = _run_external_aligner(args.aligner_cmd, args.audio)
    else:
        parser.error("Provide --words-json <path> or both --audio and --aligner-cmd")

    motion = json.loads((args.tokens / "motion.tokens.json").read_text(encoding="utf-8"))
    audio_tok = json.loads((args.tokens / "audio.tokens.json").read_text(encoding="utf-8"))
    vis_lead = int(motion["geoverum"]["motion"]["visual_anticipation_lead_frames"]["$value"])
    aud_prelap = float(audio_tok["geoverum"]["audio"]["av_sync"]["transition_prelap_frames"]["$value"])

    doc = build_fframes_captions_document(
        words,
        strip_trailing_period=not args.keep_trailing_period,
    )
    qc = evaluate_voice_qc(doc["cues"], words, tokens_dir=args.tokens)
    kw_list = [k.strip() for k in args.keywords.split(",") if k.strip()]
    anchors = build_keyword_anchors(words, kw_list, fps=args.fps, visual_lead_f=vis_lead, audio_prelap_f=aud_prelap)

    if args.out_captions:
        args.out_captions.parent.mkdir(parents=True, exist_ok=True)
        args.out_captions.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    if args.out_anchors:
        args.out_anchors.parent.mkdir(parents=True, exist_ok=True)
        args.out_anchors.write_text(
            json.dumps({"anchors": anchors}, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
    if args.out_qc:
        args.out_qc.parent.mkdir(parents=True, exist_ok=True)
        args.out_qc.write_text(json.dumps(qc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    print(json.dumps(qc, indent=2, ensure_ascii=False))
    return 0 if qc["status"] == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
