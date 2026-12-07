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
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from studio.pipeline.brand import BrandGuardrails, resolve_brand

_CLEAN_TOKEN_RE = re.compile(r"[^a-z0-9]+")
_TS_LINE_RE = re.compile(
    r"(?P<start>(?:\d{1,2}:)?\d{2}:\d{2}[.,]\d{3})\s*-->\s*(?P<end>(?:\d{1,2}:)?\d{2}:\d{2}[.,]\d{3})"
)
_VTT_INLINE_TS_RE = re.compile(r"<((?:\d{1,2}:)?\d{2}:\d{2}[.,]\d{3})>")
_TAG_STRIP_RE = re.compile(r"<[^>]+>")


def _parse_ts_seconds(raw: str) -> float:
    parts = raw.strip().replace(",", ".").split(":")
    if len(parts) == 3:
        return int(parts[0]) * 3600.0 + int(parts[1]) * 60.0 + float(parts[2])
    if len(parts) == 2:
        return int(parts[0]) * 60.0 + float(parts[1])
    return float(parts[0])


def _norm_caption_line(line: str) -> str:
    clean = _TAG_STRIP_RE.sub("", line)
    return " ".join(clean.lower().split())


def parse_subtitle_with_cues(path: Path) -> dict:
    """Parse `.vtt`, `.srt`, or JSON transcript into ordered words plus clause/cue onset timestamps.

    Deduplicates YouTube-style rolling 2-line auto-VTT cues where line 2 of cue N repeats as line 1
    of cue N+1, and returns `{words, clause_onsets_s, timing_granularity}`.
    """
    raw = path.read_text(encoding="utf-8-sig")
    suffix = path.suffix.lower()
    if suffix == ".json":
        payload = json.loads(raw)
        words = normalize_word_timestamps(payload)
        clause_onsets: list[float] = []
        json_cues: list[dict] = []
        if isinstance(payload, dict) and isinstance(payload.get("cues"), list):
            for cue in payload["cues"]:
                if isinstance(cue, dict) and "start" in cue:
                    clause_onsets.append(round(float(cue["start"]), 4))
                    text_val = str(cue.get("text", "")).strip()
                    if not text_val and isinstance(cue.get("words"), list):
                        text_val = " ".join(str(w.get("text", "")) for w in cue["words"] if isinstance(w, dict)).strip()
                    json_cues.append({
                        "start": round(float(cue["start"]), 4),
                        "end": round(float(cue.get("end", float(cue["start"]) + 0.02)), 4),
                        "text": text_val,
                    })
        elif isinstance(payload, dict) and isinstance(payload.get("segments"), list):
            for seg in payload["segments"]:
                if isinstance(seg, dict) and "start" in seg:
                    clause_onsets.append(round(float(seg["start"]), 4))
                    json_cues.append({
                        "start": round(float(seg["start"]), 4),
                        "end": round(float(seg.get("end", float(seg["start"]) + 0.02)), 4),
                        "text": str(seg.get("text", "")).strip(),
                    })
        elif words:
            clause_onsets.append(float(words[0]["start"]))
        return {
            "words": words,
            "cues": json_cues,
            "clause_onsets_s": clause_onsets,
            "timing_granularity": "word",
        }

    words: list[dict] = []
    cues_out: list[dict] = []
    clause_onsets: list[float] = []
    saw_inline_word_ts = False
    prev_tail_lines: list[str] = []
    prev_cue_end = -1.0

    blocks = re.split(r"\r?\n\s*\r?\n", raw.strip())
    for block in blocks:
        lines = [ln.strip() for ln in block.splitlines() if ln.strip()]
        if not lines:
            continue
        ts_idx = next((idx for idx, ln in enumerate(lines) if _TS_LINE_RE.search(ln)), None)
        if ts_idx is None:
            continue
        m = _TS_LINE_RE.search(lines[ts_idx])
        assert m is not None
        cue_start = _parse_ts_seconds(m.group("start"))
        cue_end = max(cue_start + 0.02, _parse_ts_seconds(m.group("end")))
        body_lines = [ln for ln in lines[ts_idx + 1 :] if _norm_caption_line(ln)]
        if not body_lines:
            continue

        norm_lines = [_norm_caption_line(ln) for ln in body_lines]
        if prev_tail_lines and (cue_start - prev_cue_end) <= 0.6:
            if norm_lines == prev_tail_lines or (len(norm_lines) == 1 and norm_lines[0] == prev_tail_lines[-1]):
                prev_cue_end = max(prev_cue_end, cue_end)
                continue
            if len(norm_lines) >= 2 and norm_lines[0] == prev_tail_lines[-1]:
                body_lines = body_lines[1:]
                norm_lines = norm_lines[1:]
        prev_tail_lines = norm_lines
        prev_cue_end = cue_end

        body_raw = " ".join(body_lines).strip()
        if not body_raw:
            continue
        clean_multiline = "\n".join(
            _TAG_STRIP_RE.sub("", ln).strip() for ln in body_lines if _TAG_STRIP_RE.sub("", ln).strip()
        )
        if clean_multiline:
            cues_out.append({
                "start": round(cue_start, 4),
                "end": round(cue_end, 4),
                "text": clean_multiline,
            })

        inline_matches = list(_VTT_INLINE_TS_RE.finditer(body_raw))
        if inline_matches:
            saw_inline_word_ts = True
            segments: list[tuple[float, str]] = []
            lead_txt = _TAG_STRIP_RE.sub("", body_raw[: inline_matches[0].start()]).strip()
            if lead_txt:
                segments.append((cue_start, lead_txt))
            for i, im in enumerate(inline_matches):
                seg_start = _parse_ts_seconds(im.group(1))
                next_pos = inline_matches[i + 1].start() if i + 1 < len(inline_matches) else len(body_raw)
                seg_txt = _TAG_STRIP_RE.sub("", body_raw[im.end() : next_pos]).strip()
                if seg_txt:
                    segments.append((seg_start, seg_txt))
            if segments:
                clause_onsets.append(round(segments[0][0], 4))
            for i, (seg_start, seg_txt) in enumerate(segments):
                seg_end = segments[i + 1][0] if i + 1 < len(segments) else cue_end
                seg_end = max(seg_start + 0.02, seg_end)
                tokens = seg_txt.split()
                if not tokens:
                    continue
                total_chars = sum(max(len(t), 1) for t in tokens)
                cursor = seg_start
                for tok in tokens:
                    dur = (seg_end - seg_start) * (max(len(tok), 1) / total_chars)
                    words.append({"text": tok, "start": round(cursor, 4), "end": round(cursor + dur, 4)})
                    cursor += dur
            continue

        clean_body = _TAG_STRIP_RE.sub("", body_raw).strip()
        tokens = clean_body.split()
        if not tokens:
            continue
        clause_onsets.append(round(cue_start, 4))
        total_chars = sum(max(len(t), 1) for t in tokens)
        cursor = cue_start
        for tok in tokens:
            dur = (cue_end - cue_start) * (max(len(tok), 1) / total_chars)
            words.append({"text": tok, "start": round(cursor, 4), "end": round(cursor + dur, 4)})
            cursor += dur

    return {
        "words": normalize_word_timestamps(words),
        "cues": cues_out,
        "clause_onsets_s": clause_onsets,
        "timing_granularity": "word" if saw_inline_word_ts else "cue",
    }


def parse_subtitle_file(path: Path) -> tuple[list[dict], str]:
    """Parse `.vtt`, `.srt`, or JSON transcript/captions into ordered `{text, start, end}` entries."""
    parsed = parse_subtitle_with_cues(path)
    return parsed["words"], parsed["timing_granularity"]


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


_CLAUSE_ENDINGS = ("?", "!", "...", ".", ",", ";", ":")
_BREATH_GAP_S = 0.25


def _merge_undersized_cues(cues: list[dict], min_words: int, max_words: int) -> list[dict]:
    """Fold orphan cues shorter than `min_words` into an adjacent cue within `max_words`."""
    if len(cues) < 2:
        return cues
    merged: list[dict] = []
    i = 0
    while i < len(cues):
        cur = cues[i]
        cur_words = cur["words"]
        if len(cur_words) < min_words:
            if merged and len(merged[-1]["words"]) + len(cur_words) <= max_words:
                combined = merged[-1]["words"] + cur_words
                merged[-1] = {"start": combined[0]["start"], "end": combined[-1]["end"], "words": combined}
                i += 1
                continue
            if i + 1 < len(cues) and len(cur_words) + len(cues[i + 1]["words"]) <= max_words:
                combined = cur_words + cues[i + 1]["words"]
                merged.append({"start": combined[0]["start"], "end": combined[-1]["end"], "words": combined})
                i += 2
                continue
        merged.append(cur)
        i += 1
    return merged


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

    def _words_until_hard_break(start_idx: int) -> int:
        count = 0
        for j in range(start_idx, len(words)):
            count += 1
            if j + 1 < len(words):
                next_gap = float(words[j + 1]["start"]) - float(words[j]["end"])
                if next_gap >= _BREATH_GAP_S or str(words[j]["text"]).endswith(_CLAUSE_ENDINGS):
                    break
        return count

    for idx, w in enumerate(words):
        if buf:
            gap = float(w["start"]) - float(buf[-1]["end"])
            ends_clause = str(buf[-1]["text"]).endswith(_CLAUSE_ENDINGS)
            remaining_in_clause = _words_until_hard_break(idx)
            can_split_cleanly = remaining_in_clause >= min_words or len(buf) + remaining_in_clause > max_words
            hit_target = len(buf) >= target_words and can_split_cleanly
            if gap >= _BREATH_GAP_S or len(buf) >= max_words or (ends_clause and len(buf) >= min_words) or hit_target:
                flush()
        buf.append(w)

    flush()
    return _merge_undersized_cues(cues, min_words=min_words, max_words=max_words)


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


def _resolve_wpm_bounds(
    brand: BrandGuardrails | str | None,
    *,
    repo_root: Path = REPO_ROOT,
    wpm_min: float | None = None,
    wpm_max: float | None = None,
) -> tuple[float, float]:
    guardrails = resolve_brand(brand, repo_root=repo_root)
    eff_min = float(wpm_min) if wpm_min is not None else guardrails.wpm_range[0]
    eff_max = float(wpm_max) if wpm_max is not None else guardrails.wpm_range[1]
    if eff_min >= eff_max:
        raise ValueError(f"Invalid WPM range: min ({eff_min}) must be < max ({eff_max})")
    return (eff_min, eff_max)


def evaluate_voice_qc(
    cues: list[dict],
    words: list[dict],
    *,
    brand: BrandGuardrails | str | None = "studio-default",
    repo_root: Path = REPO_ROOT,
    wpm_min: float | None = None,
    wpm_max: float | None = None,
    min_words: int | None = None,
    max_words: int | None = None,
) -> dict:
    guardrails = resolve_brand(brand, repo_root=repo_root)
    eff_wpm_min, eff_wpm_max = _resolve_wpm_bounds(
        guardrails,
        repo_root=repo_root,
        wpm_min=wpm_min,
        wpm_max=wpm_max,
    )
    brand_words = guardrails.directing.subtitle_words_range
    eff_min_words = min_words if min_words is not None else (brand_words[0] if brand_words else 2)
    eff_max_words = max_words if max_words is not None else (brand_words[1] if brand_words else 5)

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
    if not (eff_wpm_min <= wpm <= eff_wpm_max):
        findings.append({
            "rule": "narration_wpm_range",
            "severity": "high",
            "detail": f"Narration rate {wpm:.1f} WPM outside target [{eff_wpm_min:.0f}, {eff_wpm_max:.0f}] WPM.",
        })

    cue_lengths: list[int] = []
    for idx, cue in enumerate(cues):
        c_words = cue.get("words", [])
        if isinstance(c_words, list) and c_words:
            cue_lengths.append(len(c_words))
            if len(c_words) < eff_min_words or len(c_words) > eff_max_words:
                findings.append({
                    "rule": "phrase_word_count",
                    "severity": "medium",
                    "detail": f"Cue {idx} has {len(c_words)} words (expected {eff_min_words}-{eff_max_words} words).",
                })
            last_txt = str(c_words[-1].get("text", "")).strip()
        else:
            txt = str(cue.get("text", "")).strip()
            parts = txt.split()
            cue_lengths.append(len(parts))
            if len(parts) < eff_min_words or len(parts) > eff_max_words:
                findings.append({
                    "rule": "phrase_word_count",
                    "severity": "medium",
                    "detail": f"Cue {idx} has {len(parts)} words (expected {eff_min_words}-{eff_max_words} words).",
                })
            last_txt = parts[-1] if parts else ""

        if last_txt.endswith(".") and not last_txt.endswith("..."):
            findings.append({
                "rule": "no_trailing_period",
                "severity": "medium",
                "detail": f"Cue {idx} ends with a trailing period ('{last_txt}'); omit periods on captions.",
            })

    med_words = round(float(statistics.median(cue_lengths)), 2) if cue_lengths else 0.0
    breath_gap_s = 0.16 if wpm >= 165.0 else 0.25
    max_stretch = _max_zero_breath_stretch_s(words, breath_gap_s=breath_gap_s)
    if max_stretch > 12.0:
        findings.append({
            "rule": "tts_breath_plateau",
            "severity": "high",
            "detail": (
                f"Monotonic zero-breath stretch of {max_stretch:.2f}s "
                f"(> 12.0s without >={breath_gap_s:.2f}s pause)."
            ),
        })

    return {
        "status": "FAIL" if findings else "PASS",
        "wpm": wpm,
        "median_words_per_phrase": med_words,
        "max_zero_breath_stretch_s": max_stretch,
        "findings": findings,
    }


def _cue_text(cue: dict) -> str:
    if isinstance(cue.get("text"), str):
        return cue["text"]
    words = cue.get("words", [])
    if isinstance(words, list):
        return " ".join(str(w.get("text", "")).strip() for w in words if str(w.get("text", "")).strip())
    return ""


def evaluate_broadcast_subtitle_qc(
    cues: list[dict],
    *,
    fps: int = 30,
    max_cps: float = 20.0,
    max_lines: int = 2,
    max_chars_per_line: int = 42,
    cut_frames: list[int] | None = None,
    preserve_sdh: bool = True,
) -> dict:
    """Validate subtitles against Netflix Timed Text Style Guide rules (CPS, 2-line cap, gaps, shot cuts, SDH)."""
    findings: list[dict] = []
    min_dur_s = 20.0 / 24.0
    max_dur_s = 7.0
    min_gap_f = 2
    cuts = sorted(int(c) for c in (cut_frames or []))

    prev_end_f: int | None = None
    max_observed_cps = 0.0
    for idx, cue in enumerate(cues):
        start_s = float(cue.get("start", 0.0))
        end_s = float(cue.get("end", start_s))
        dur_s = max(end_s - start_s, 1e-4)
        text = _cue_text(cue).strip()
        lines = [ln.strip() for ln in text.splitlines() if ln.strip()] or ([text] if text else [])

        if len(lines) > max_lines:
            findings.append({
                "rule": "subtitle_max_lines",
                "severity": "high",
                "detail": f"Cue {idx} has {len(lines)} lines (max {max_lines}).",
            })
        for li, line in enumerate(lines):
            if len(line) > max_chars_per_line:
                findings.append({
                    "rule": "subtitle_max_chars_per_line",
                    "severity": "medium",
                    "detail": f"Cue {idx} line {li} has {len(line)} chars (max {max_chars_per_line}).",
                })

        # Count readable characters (preserve SDH cues like [music] / (engine roars) without false rejection)
        readable_chars = sum(len(ln) for ln in lines)
        cps = readable_chars / dur_s
        max_observed_cps = max(max_observed_cps, cps)
        if cps > max_cps + 1e-6:
            findings.append({
                "rule": "subtitle_reading_speed_cps",
                "severity": "high",
                "detail": f"Cue {idx} reading speed {cps:.1f} CPS exceeds {max_cps:.1f} CPS.",
            })

        if dur_s < min_dur_s - 1e-3 or dur_s > max_dur_s + 1e-3:
            findings.append({
                "rule": "subtitle_duration_bounds",
                "severity": "medium",
                "detail": f"Cue {idx} duration {dur_s:.2f}s outside [{min_dur_s:.2f}s, {max_dur_s:.1f}s].",
            })

        start_f = int(round(start_s * fps))
        end_f = int(round(end_s * fps))
        if prev_end_f is not None and (start_f - prev_end_f) < min_gap_f:
            findings.append({
                "rule": "subtitle_min_frame_gap",
                "severity": "medium",
                "detail": f"Cue {idx} gap {start_f - prev_end_f}f from prior cue (< {min_gap_f}f minimum).",
            })
        prev_end_f = end_f

        for cut in cuts:
            # Red zone: cue starts 1..7 frames before a cut or ends 1..7 frames after a cut
            if 0 < (cut - start_f) <= 7 or 0 < (end_f - cut) <= 7:
                findings.append({
                    "rule": "subtitle_shot_change_crossing",
                    "severity": "medium",
                    "detail": f"Cue {idx} [{start_f}..{end_f}] falls in 1..7f red zone around cut frame {cut}.",
                })
                break

        if not preserve_sdh and (text.startswith("[") or text.startswith("(")):
            findings.append({
                "rule": "subtitle_sdh_unexpected",
                "severity": "low",
                "detail": f"Cue {idx} contains SDH tag while preserve_sdh=False.",
            })

    return {
        "status": "FAIL" if findings else "PASS",
        "cue_count": len(cues),
        "max_cps": round(max_observed_cps, 2),
        "findings": findings,
    }


def snap_cues_to_shot_changes(
    cues: list[dict],
    cut_frames: list[int],
    fps: int = 30,
) -> list[dict]:
    """Snap subtitle cue boundaries out of Netflix 1..7f shot-change red zones safely (never inverting start/end)."""
    cuts = sorted(int(c) for c in cut_frames)
    if not cuts or fps <= 0:
        return [dict(c) for c in cues]

    snapped: list[dict] = []
    min_gap_f = 2
    for idx, cue in enumerate(cues):
        item = dict(cue)
        start_f = int(round(float(item.get("start", 0.0)) * fps))
        end_f = int(round(float(item.get("end", 0.0)) * fps))
        if end_f <= start_f:
            end_f = start_f + 1

        min_start_f = 0
        if snapped:
            prev_end_f = int(round(float(snapped[-1]["end"]) * fps))
            min_start_f = prev_end_f + min_gap_f
            if start_f < min_start_f:
                start_f = min_start_f

        for cut in cuts:
            # In-time just before cut: red zone 1..7f -> snap forward to cut; green zone 8..11f -> pull to cut-12
            delta_in = cut - start_f
            if 0 < delta_in <= 7 and cut < end_f:
                start_f = cut
            elif 8 <= delta_in <= 11:
                candidate = max(min_start_f, cut - 12)
                # Only pull back if it does not land inside the red zone
                start_f = cut if (0 < cut - candidate <= 7 and cut < end_f) else candidate

            # Out-time just after cut: red zone 1..7f -> snap back to cut-2; green zone 8..11f -> extend to cut+12
            delta_out = end_f - cut
            if 0 < delta_out <= 7 and (cut - min_gap_f) > start_f:
                end_f = cut - min_gap_f
            elif 8 <= delta_out <= 11:
                end_f = cut + 12

        if start_f < min_start_f:
            start_f = min_start_f
        if end_f <= start_f:
            end_f = start_f + 1

        new_start = round(start_f / float(fps), 4)
        new_end = round(end_f / float(fps), 4)
        item["start"] = new_start
        item["end"] = new_end

        raw_words = item.get("words")
        if isinstance(raw_words, list) and raw_words:
            clamped_words: list[dict] = []
            prev_w_end = new_start
            n_w = len(raw_words)
            for w_idx, w in enumerate(raw_words):
                wc = dict(w)
                ws = max(prev_w_end, min(new_end, float(wc.get("start", new_start))))
                we = max(ws, min(new_end, float(wc.get("end", new_end))))
                if we <= ws:
                    rem = max(1e-4, new_end - ws)
                    step = rem / float(max(1, n_w - w_idx))
                    we = min(new_end, ws + step)
                wc["start"] = round(ws, 4)
                wc["end"] = round(we, 4)
                prev_w_end = wc["end"]
                clamped_words.append(wc)
            item["words"] = clamped_words

        snapped.append(item)
    return snapped


def build_keyword_anchors(
    words: list[dict],
    keywords: list[str],
    fps: int = 30,
    visual_lead_f: int = -3,
    audio_prelap_f: float = -3.5,
) -> list[dict]:
    """Map single-word or multi-word narration keywords to frame indices with anticipation lead and pre-lap."""
    parsed_targets: list[tuple[str, list[str]]] = []
    for raw_kw in keywords:
        parts = [_CLEAN_TOKEN_RE.sub("", p.lower()) for p in raw_kw.strip().split()]
        parts = [p for p in parts if p]
        if parts:
            parsed_targets.append((" ".join(parts), parts))
    if not parsed_targets:
        return []

    norm_words = [_CLEAN_TOKEN_RE.sub("", str(w["text"]).lower()) for w in words]
    anchors: list[dict] = []
    matched: set[str] = set()
    for i, w in enumerate(words):
        for label, seq in parsed_targets:
            if label in matched:
                continue
            seq_len = len(seq)
            if i + seq_len <= len(norm_words) and norm_words[i : i + seq_len] == seq:
                start_s = float(w["start"])
                word_frame = int(round(start_s * fps))
                vis_frame = max(0, word_frame + int(visual_lead_f))
                aud_frame = max(0, int(math.floor(word_frame + float(audio_prelap_f))))
                matched_text = " ".join(str(words[i + k]["text"]) for k in range(seq_len))
                anchors.append({
                    "keyword": label,
                    "word_text": matched_text,
                    "word_start_s": round(start_s, 4),
                    "word_frame": word_frame,
                    "visual_lead_frame": vis_frame,
                    "audio_prelap_frame": aud_frame,
                })
                matched.add(label)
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


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Validate word timestamps and build fframes-strict captions.json.")
    parser.add_argument("--words-json", type=Path, default=None, help="Pre-aligned word-timestamp JSON")
    parser.add_argument("--subtitle", type=Path, default=None, help="Input .vtt, .srt, or JSON subtitle file")
    parser.add_argument("--audio", type=Path, default=None, help="Audio file (used with --aligner-cmd)")
    parser.add_argument(
        "--aligner-cmd",
        type=str,
        default=None,
        help="Optional external aligner command template with {audio} and {out} placeholders",
    )
    parser.add_argument("--keywords", type=str, default="", help="Comma-separated anchor keywords/phrases")
    parser.add_argument("--brand", type=str, default="studio-default", help="Brand ID (or 'studio-default')")
    parser.add_argument("--repo-root", type=Path, default=REPO_ROOT, help="Repository root containing brands/")
    parser.add_argument("--wpm-min", type=float, default=None, help="Sparse override for minimum WPM bound")
    parser.add_argument("--wpm-max", type=float, default=None, help="Sparse override for maximum WPM bound")
    parser.add_argument("--visual-lead-f", type=int, default=None, help="Sparse override for visual anticipation lead frames")
    parser.add_argument("--audio-prelap-f", type=float, default=None, help="Sparse override for audio prelap frames")
    parser.add_argument("--fps", type=int, default=None, help="Frame rate override (defaults to Brand format fps or 30)")
    parser.add_argument(
        "--broadcast-mode",
        action="store_true",
        help="Run Netflix Timed Text CPS/2-line/shot-snap QC (auto-enabled when Brand pacing.subtitle_mode is 'broadcast_standard')",
    )
    parser.add_argument("--cut-frames", type=Path, default=None, help="Optional JSON list of cut frame indices")
    parser.add_argument("--max-cps", type=float, default=20.0, help="Max reading speed CPS in broadcast mode")
    parser.add_argument("--out-captions", type=Path, default=None, help="Output path for fframes-strict captions.json")
    parser.add_argument("--out-anchors", type=Path, default=None, help="Output path for keyword_anchors.json")
    parser.add_argument("--out-qc", type=Path, default=None, help="Output path for voice_qc.json")
    parser.add_argument("--keep-trailing-period", action="store_true", help="Do not strip trailing periods before QC")
    args = parser.parse_args(argv)

    parsed_subtitle_cues: list[dict] | None = None
    if args.words_json is not None:
        words = normalize_word_timestamps(json.loads(args.words_json.read_text(encoding="utf-8")))
    elif args.subtitle is not None:
        parsed_sub = parse_subtitle_with_cues(args.subtitle)
        words = parsed_sub["words"]
        parsed_subtitle_cues = parsed_sub["cues"]
    elif args.aligner_cmd and args.audio:
        words = _run_external_aligner(args.aligner_cmd, args.audio)
    else:
        parser.error("Provide --words-json <path>, --subtitle <path>, or both --audio and --aligner-cmd")

    guardrails = resolve_brand(args.brand, repo_root=args.repo_root)
    vis_lead = args.visual_lead_f if args.visual_lead_f is not None else guardrails.visual_lead_f
    aud_prelap = args.audio_prelap_f if args.audio_prelap_f is not None else guardrails.audio_prelap_f
    eff_fps = args.fps if args.fps is not None else (guardrails.format.fps if guardrails.format is not None else 30)
    broadcast_mode = bool(args.broadcast_mode or guardrails.subtitle_mode == "broadcast_standard")

    cuts = json.loads(args.cut_frames.read_text(encoding="utf-8")) if args.cut_frames else []
    if broadcast_mode and parsed_subtitle_cues is not None:
        doc = {
            "cues": [
                {
                    "start": round(float(c["start"]), 4),
                    "end": round(float(c["end"]), 4),
                    "text": str(c.get("text", "")),
                }
                for c in parsed_subtitle_cues
            ]
        }
        if cuts:
            doc["cues"] = snap_cues_to_shot_changes(doc["cues"], cuts, fps=eff_fps)
        b_qc = evaluate_broadcast_subtitle_qc(
            doc["cues"], fps=eff_fps, max_cps=args.max_cps, cut_frames=cuts
        )
        qc = {
            "status": b_qc["status"],
            "mode": "broadcast_subtitle",
            "findings": list(b_qc["findings"]),
            "broadcast_qc": b_qc,
        }
    else:
        brand_words = guardrails.directing.subtitle_words_range
        cue_min_w = brand_words[0] if brand_words else 2
        cue_max_w = brand_words[1] if brand_words else 5
        doc = build_fframes_captions_document(
            words,
            min_words=cue_min_w,
            max_words=cue_max_w,
            strip_trailing_period=not args.keep_trailing_period,
        )
        if broadcast_mode and cuts:
            doc["cues"] = snap_cues_to_shot_changes(doc["cues"], cuts, fps=eff_fps)

        qc = evaluate_voice_qc(
            doc["cues"],
            words,
            brand=guardrails,
            repo_root=args.repo_root,
            wpm_min=args.wpm_min,
            wpm_max=args.wpm_max,
            min_words=cue_min_w,
            max_words=cue_max_w,
        )
        if broadcast_mode:
            b_qc = evaluate_broadcast_subtitle_qc(
                doc["cues"], fps=eff_fps, max_cps=args.max_cps, cut_frames=cuts
            )
            qc["broadcast_qc"] = b_qc
            if b_qc["status"] != "PASS":
                qc["findings"].extend(b_qc["findings"])
                qc["status"] = "FAIL"

    kw_list = [k.strip() for k in args.keywords.split(",") if k.strip()]
    anchors = build_keyword_anchors(words, kw_list, fps=eff_fps, visual_lead_f=vis_lead, audio_prelap_f=aud_prelap)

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
