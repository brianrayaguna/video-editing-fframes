# P4: Brand-Neutral Pipeline, Broadcast Studio QC, Rights Governance & Enhanced Subtitles Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Decouple `studio/pipeline/` from Geoverum via a brand adapter, upgrade `voice_align.py` to broadcast subtitle standards (Netflix 17–20 CPS, 2-line syntactic breaks, shot-change snapping, SDH, `--subtitle`), add `studio_qc.py` (ITU-R BT.1702 PSE flash gate, black/freeze/clipping, BT.709/CFR/GOP probe, multi-profile audio QC + stem sum, SSIM/PSNR/optional VMAF, scopes & A/B split-screen), add `rights_audit.py` governance, and extend `critic_loop.py`, `orchestrator.py`, and `infra/modal/render_fframes.py`.

**Architecture:** `studio/pipeline/brand_profile.py` resolves brand-specific token directories, linters, and rule maps dynamically via `--brand <id>` while providing a built-in `studio-default` profile for unbranded episodes. All QC tools rely solely on Python 3 stdlib + `numpy` + local FFmpeg 9.0.2 (`libvmaf` auto-detected and gracefully skipped if absent). Every new gate outputs structured JSON consumed by `critic_loop.py` and `orchestrator.py`.

**Tech Stack:** Python 3 (stdlib + `numpy`), FFmpeg 9.0.2 / `ffprobe`, JSON Schema Draft 2020-12, Modal Python SDK (`infra/modal/render_fframes.py`).

**Spec:** `docs/research/2026-12-06-studio-architecture-18-domains.md` (Domains 8, 13, 15, 16, 17, 18).

## Global Constraints

- Zero edits to core `fframes*` crates.
- Python tools under `studio/pipeline/` use zero third-party packages beyond `numpy` (and `modal` solely inside `infra/modal/`).
- `libvmaf` is NOT assumed installed; perceptual regression always computes `ssim` + `psnr` via FFmpeg and adds `vmaf` only when `ffmpeg -filters` reports `libvmaf`.
- All existing tests in `just studio-test` continue to pass unchanged.

## Review Focus

- **PSE flash false positives on normal cross-dissolves or small UI blinks:** ITU-R BT.1702 detector must check BOTH area (`>= 25%` of frame pixels changing luminance by `>= 20%`) AND opposing flash pairs (`> 3` flashes in a rolling 1.0 s window), so slow fades or tiny cursor blinks never falsely fail.
- **Subtitle shot-change snapping producing inverted or zero-duration cues:** Snapping a cue boundary to a nearby cut (`<= 7f`) must clamp to preserve `end > start` and minimum 2-frame gap with neighbors; never emit negative duration cues.
- **Unbranded episode running `orchestrator.py --brand studio-default`:** When no `brands/<id>/` directory exists, `orchestrator.py` must skip Geoverum-specific `validate_spec.py` / `lint_anti_slop.py` and run `fframes-director` + `studio_qc.py` + `rights_audit.py` cleanly without `FileNotFoundError`.
- **Silent or missing-audio video in `studio_qc.py` / `infra/modal/render_fframes.py`:** Clean-plate / silent renders (`--allow-no-audio` or `--pass clean_plate`) must pass without crashing on `ebur128` or FFmpeg `-map 1:a:0`.
- **Missing `libvmaf` or missing optional reference MP4:** Perceptual regression must gracefully fall back to SSIM+PSNR and report `vmaf_available: false`, never raising `CalledProcessError`.

---

## File Structure

- Create: `studio/pipeline/brand_profile.py` — `BrandProfile` registry loading `studio-default` or `brands/<id>/brand.json` (tokens dir, analysis scripts, fault-rule map, loudness preset).
- Create: `studio/pipeline/studio_qc.py` — Comprehensive FFmpeg + NumPy studio QC CLI:
  - `check_pse_flashes(mp4, fps)` (ITU-R BT.1702-3 luminance + saturated red + 25% area + >3 Hz rolling 1s window)
  - `check_visual_defects(mp4)` (`blackdetect`, `freezedetect`, `signalstats` clipping/out-of-gamut)
  - `check_container_and_color(mp4)` (`ffprobe` BT.709 primaries/trc/space, `tv` range, CFR variance, closed GOP 2–4s, 48kHz audio)
  - `check_audio_profile(mp4, profile, stems=None)` (Netflix `-27`, ATSC `-24`, EBU `-23`, Social `-14`, Geoverum `-18.6`, plus optional stem-sum phase/level delta check)
  - `check_perceptual_regression(reference_mp4, candidate_mp4)` (`ssim`, `psnr`, optional `libvmaf`)
  - `render_review_artifacts(mp4, out_dir, reference_mp4=None)` (scopes PNG: waveform/parade/vectorscope/histogram; A/B split-screen MP4; burn-in TC MP4)
- Create: `studio/schemas/rights_manifest.schema.json` — Draft 2020-12 schema for Chain of Title, font licenses, music clearance/Content ID, archival rights (PD/CC/Fair Use), cartographic/dataset attribution, trademark/PII clearance, and editorial fact citations.
- Create: `studio/pipeline/rights_audit.py` — Validates an episode's `rights_manifest.json` against `assets/fonts/MANIFEST.json` and `assets/maps/CREDITS.json`, flagging uncleared commercial fonts, unverified music Content ID status, missing attributions, or unresolved PII/fact checks.
- Modify: `studio/pipeline/voice_align.py` — Decouple from Geoverum default via `brand_profile`, add `--subtitle` CLI flag, fix 1-word cue check (`< 2` words), add `--broadcast-mode` (Netflix 17–20 CPS, 2-line syntactic cap, 42-char width, 2-frame min gap, shot-change snapping 7f/12f zones, SDH `[music]`/`(door slams)` preservation), and multi-word keyword anchor matching.
- Modify: `studio/pipeline/critic_loop.py` — Load brand rule maps via `brand_profile.py`, ingest `studio_qc` + `rights_audit` + `ground_truth_qc["advisories"]`, and attribute act-level faults to all non-frozen beats in that act.
- Modify: `studio/pipeline/orchestrator.py` — Parameterize `--brand` (default `studio-default`, supports `geoverum`), forward `--prev-report`/`--vlm-backend`/`--vlm-cmd`, and add optional `--studio-qc`, `--rights-manifest`, and `--resolve-handoff` DAG stages.
- Modify: `studio/pipeline/resolve_handoff.py` — Validate audio stem sample rate (`48000` Hz warning/check) and forward stem start/duration offsets to `fframes-director export-otio`.
- Modify: `infra/modal/render_fframes.py` — Add `--render-pass full|clean_plate|overlay_alpha` and `--allow-no-audio` support for ProRes 422 HQ / 4444 `.mov` cloud renders.
- Create: `studio/pipeline/tests/test_studio_qc_and_rights.py` — Comprehensive unit tests (synthetic FFmpeg clips + fixture manifests) for `brand_profile`, `studio_qc`, `rights_audit`, upgraded `voice_align`, `critic_loop`, and `orchestrator`.

---

### Task 1: Brand Profile Decoupling (`brand_profile.py`) & Upgraded `voice_align.py` (Netflix CPS / 2-Line / Shot-Snap / SDH)

**Files:**
- Create: `studio/pipeline/brand_profile.py`
- Modify: `studio/pipeline/voice_align.py`
- Create: `studio/pipeline/tests/test_studio_qc_and_rights.py`

**Interfaces:**
- Consumes: `brands/<id>/brand.json` (when present).
- Produces:
  - `BrandProfile` dataclass (`brand_id`, `tokens_dir`, `analysis_dir`, `loudness_profile`, `rule_to_fault: dict[str, str]`)
  - `load_brand_profile(brand_id: str = "studio-default", repo_root: Path = REPO_ROOT) -> BrandProfile`
  - `voice_align.evaluate_broadcast_subtitle_qc(cues: list[dict], *, fps: int = 30, max_cps: float = 20.0, max_lines: int = 2, max_chars_per_line: int = 42, cut_frames: list[int] | None = None, preserve_sdh: bool = True) -> dict`
  - `voice_align.snap_cues_to_shot_changes(cues: list[dict], cut_frames: list[int], fps: int = 30) -> list[dict]`
  - CLI flags added to `voice_align.py`: `--subtitle <vtt|srt|json>`, `--brand <id>`, `--broadcast-mode`, `--cut-frames <json>`, `--max-cps <float>`.

- [ ] **Step 1: Write failing unit tests in `studio/pipeline/tests/test_studio_qc_and_rights.py`**

Test:
1. `load_brand_profile("studio-default")` resolves without touching `brands/geoverum/`, while `load_brand_profile("geoverum")` resolves Geoverum paths.
2. `evaluate_broadcast_subtitle_qc` flags cues > 20 CPS, > 2 lines, > 42 chars/line, or `< 2`-frame inter-cue gaps, and preserves SDH `[thunder rumbles]` cues cleanly.
3. `snap_cues_to_shot_changes` snaps a cue starting 4 frames before a cut (`<= 7f` red zone) onto the cut frame without inverting `end <= start`.
4. `voice_align.evaluate_voice_qc` now properly flags a 1-word cue when `min_words=2`, and `build_keyword_anchors` matches multi-word phrases (e.g., `"red sea"`).

- [ ] **Step 2: Run test to verify it fails**

Run: `python3 -m unittest studio/pipeline/tests/test_studio_qc_and_rights.py -v`
Expected: FAIL.

- [ ] **Step 3: Implement `brand_profile.py` and upgrade `voice_align.py`**

Add `--subtitle` ingestion path routing through existing `parse_subtitle_with_cues`, fix `len(c_words) < 2`, add multi-word sliding-window phrase matching in `build_keyword_anchors`, and implement Netflix CPS/2-line/shot-change snapping.

- [ ] **Step 4: Run all studio pipeline tests**

Run: `python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/pipeline/brand_profile.py studio/pipeline/voice_align.py studio/pipeline/tests/test_studio_qc_and_rights.py
git commit -m "feat(pipeline): decouple brand profile and add broadcast subtitle CPS/shot-snap QC"
```

---

### Task 2: Broadcast & Studio QC Engine (`studio_qc.py` — ITU-R BT.1702 PSE, Visual Defects, Audio Profiles, Perceptual & Scopes)

**Files:**
- Create: `studio/pipeline/studio_qc.py`
- Modify: `studio/pipeline/tests/test_studio_qc_and_rights.py`

**Interfaces:**
- Consumes: Local `ffmpeg`/`ffprobe`, `numpy`.
- Produces:
  - `LOUDNESS_PROFILES: dict[str, dict]` (`netflix`, `atsc_a85`, `ebu_r128`, `social_youtube`, `geoverum`)
  - `run_studio_qc(mp4_path: Path, *, audio_profile: str = "social_youtube", reference_mp4: Path | None = None, stems: list[Path] | None = None, allow_no_audio: bool = False, render_scopes_dir: Path | None = None) -> dict`
  - CLI: `python3 studio/pipeline/studio_qc.py <video.mp4> [--audio-profile ...] [--reference <ref.mp4>] [--stem <wav>...] [--allow-no-audio] [--scopes-dir <dir>] [--split-screen-out <mp4>] [--json-out <json>]`

- [ ] **Step 1: Write failing tests in `studio/pipeline/tests/test_studio_qc_and_rights.py`**

Synthesize two tiny 2-second 30 FPS test MP4 clips via `ffmpeg` in a temp dir:
- Clip A (clean): solid mid-gray BT.709 `yuv420p` with `-14 LUFS` 48 kHz sine audio -> assert `run_studio_qc` passes PSE (`0` flash violations), zero black/freeze defects, `color_ok == True`, `cfr_ok == True`, audio `passed == True`, and `check_perceptual_regression(A, A)` yields `ssim >= 0.999` with graceful `vmaf_available` boolean.
- Clip B (strobe hazard): 10 Hz alternating full-screen black/white flashes -> assert `check_pse_flashes` flags `PSE_LUMINANCE_FLASH_VIOLATION` (`flashes_per_sec > 3`).
- Clip C (scopes): assert `render_review_artifacts` creates a non-empty `scopes.png` (waveform + RGB parade + vectorscope + histogram).

- [ ] **Step 2: Run test to verify it fails**

Run: `python3 -m unittest studio/pipeline/tests/test_studio_qc_and_rights.py -v`
Expected: FAIL.

- [ ] **Step 3: Implement `studio/pipeline/studio_qc.py`**

Implement:
- `check_pse_flashes`: stream downscaled `160x90` RGB24 frames via FFmpeg into NumPy, track per-pixel luminance (`0.2126R+0.7152G+0.0722B`) and saturated-red mask (`R/(R+G+B+1e-6) >= 0.80` & `R - max(G,B) >= 0.25`), count opposing transitions affecting `>= 25%` of pixels across a rolling `int(round(fps))`-frame window, flagging `> 3` flashes/s.
- `check_visual_defects`: single FFmpeg filtergraph `blackdetect=d=0.1:pix_th=0.05,freezedetect=n=0.001:d=2.0,signalstats` parsing black intervals, frozen intervals, and YMIN/YMAX/BRNG out-of-gamut ratios.
- `check_container_and_color`: `ffprobe -show_streams -show_format -show_frames` (sampled GOP keyframe cadence) checking `bt709` tags, `tv` range, CFR (`r_frame_rate == avg_frame_rate`), and `48000` Hz audio.
- `check_audio_profile`: `ebur128=peak=true` vs `LOUDNESS_PROFILES` + optional stem-sum `amix` LUFS delta (`<= 0.5 LU`).
- `check_perceptual_regression`: FFmpeg `ssim` + `psnr`, plus `libvmaf` only if detected in `ffmpeg -filters`.
- `render_review_artifacts`: FFmpeg `waveform`, `vectorscope`, `histogram` composite PNG and optional `hstack`/`crop` A/B split-screen MP4.

- [ ] **Step 4: Run test to verify pass**

Run: `python3 -m unittest studio/pipeline/tests/test_studio_qc_and_rights.py -v`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/pipeline/studio_qc.py studio/pipeline/tests/test_studio_qc_and_rights.py
git commit -m "feat(pipeline): add studio_qc with ITU-R BT.1702 PSE, defect, audio, perceptual, and scope gates"
```

---

### Task 3: Rights, Licensing, Provenance & Fact-Check Gate (`rights_audit.py`)

**Files:**
- Create: `studio/schemas/rights_manifest.schema.json`
- Create: `studio/pipeline/rights_audit.py`
- Modify: `studio/pipeline/tests/test_studio_qc_and_rights.py`

**Interfaces:**
- Consumes: `assets/fonts/MANIFEST.json`, `assets/maps/CREDITS.json`.
- Produces:
  - `audit_rights_manifest(manifest_path: Path, *, repo_root: Path = REPO_ROOT) -> dict` returning `{status: "PASS"|"FAIL", hard_failures: [...], advisories: [...], required_credits: [...]}`.
  - CLI: `python3 studio/pipeline/rights_audit.py <rights_manifest.json> [--json-out <json>]`.

- [ ] **Step 1: Write failing tests in `studio/pipeline/tests/test_studio_qc_and_rights.py`**

Test:
1. Valid manifest referencing SIL OFL font from `assets/fonts/MANIFEST.json`, cleared music track with Content ID status `"cleared"`, Natural Earth map credit, `pii_and_trademark_cleared: true`, and verified fact citations -> `status == "PASS"`.
2. Manifest with an unlisted/unlicensed font, `"uncleared"` music track, or unverified geopolitical/fact claim -> `status == "FAIL"` with typed rules (`FONT_LICENSE_UNVERIFIED`, `MUSIC_CLEARANCE_MISSING`, `FACT_CHECK_UNVERIFIED`).

- [ ] **Step 2: Run test to verify it fails**

Run: `python3 -m unittest studio/pipeline/tests/test_studio_qc_and_rights.py -v`
Expected: FAIL.

- [ ] **Step 3: Create `studio/schemas/rights_manifest.schema.json` and implement `studio/pipeline/rights_audit.py`**

Cross-check declared `fonts[]` against `assets/fonts/MANIFEST.json` (or require explicit commercial license receipt field), verify `music[]` has `sync_cleared`, `master_cleared`, and `content_id_status`, verify `archival_media[]` carries `license_type` (`public_domain` | `creative_commons` | `fair_use` | `licensed`) + attribution, verify `cartographic_datasets[]` against `assets/maps/CREDITS.json`, and verify `fact_checks[]` + `pii_and_trademark_cleared`.

- [ ] **Step 4: Run test to verify pass**

Run: `python3 -m unittest studio/pipeline/tests/test_studio_qc_and_rights.py -v`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/schemas/rights_manifest.schema.json studio/pipeline/rights_audit.py studio/pipeline/tests/test_studio_qc_and_rights.py
git commit -m "feat(pipeline): add rights, licensing, provenance, and fact-check audit gate"
```

---

### Task 4: Wire `critic_loop.py`, `orchestrator.py`, `resolve_handoff.py` & `infra/modal/render_fframes.py`

**Files:**
- Modify: `studio/pipeline/critic_loop.py`
- Modify: `studio/pipeline/orchestrator.py`
- Modify: `studio/pipeline/resolve_handoff.py`
- Modify: `infra/modal/render_fframes.py`
- Modify: `studio/pipeline/tests/test_studio_qc_and_rights.py`

**Interfaces:**
- Consumes: `BrandProfile` (Task 1), `studio_qc.py` JSON (Task 2), `rights_audit.py` JSON (Task 3), `fframes-director export-otio` stem offset flags (P3 Task 3).
- Produces:
  - `critic_loop.evaluate_critic(..., brand: str = "geoverum", studio_qc: dict | None = None, rights_audit: dict | None = None, include_advisories: bool = False)` (maps PSE/rights/QC rules to `F_retrieval`/`F_layout`/`F_timing`, attributes act-level faults to all non-frozen beats in the act).
  - `orchestrator.build_dag_plan(..., brand: str = "geoverum", prev_report: Path | None = None, vlm_backend: str = "none", vlm_cmd: str | None = None, rights_manifest: Path | None = None, run_studio_qc: bool = False, audio_profile: str = "geoverum", run_resolve_handoff: bool = False)`.
  - `resolve_handoff.py` forwards stem `start_frame` offsets and warns when audio stem `sample_rate != 48000`.
  - `infra/modal/render_fframes.py` `main(..., render_pass="full", allow_no_audio=False)` passing `FFRAMES_RENDER_PASS` and supporting `.mov` ProRes/clean-plate cloud renders without failing on missing audio.

- [ ] **Step 1: Write failing tests in `studio/pipeline/tests/test_studio_qc_and_rights.py`**

Test:
1. `orchestrator.build_dag_plan(..., brand="studio-default", run_studio_qc=True, rights_manifest=..., prev_report=..., vlm_backend="cmd", vlm_cmd="echo []")` contains `director_validate`, `studio_qc`, `rights_audit`, and forwards `--prev-report` and `--vlm-backend` to `critic_loop.py`, with ZERO `brands/geoverum/` references.
2. `critic_loop.evaluate_critic` with an act-level fault (`act_id="act2"` containing beats `b2`, `b3`) routes repairs to BOTH `b2` and `b3` (skipping frozen beats) and maps `PSE_LUMINANCE_FLASH_VIOLATION` -> `F_timing` and `MUSIC_CLEARANCE_MISSING` -> `F_retrieval`.

- [ ] **Step 2: Run test to verify it fails**

Run: `python3 -m unittest studio/pipeline/tests/test_studio_qc_and_rights.py -v`
Expected: FAIL.

- [ ] **Step 3: Update `critic_loop.py`, `orchestrator.py`, `resolve_handoff.py`, and `infra/modal/render_fframes.py`**

Keep default `brand="geoverum"` in `orchestrator.py` / `critic_loop.py` where needed for existing unit tests, while allowing `--brand studio-default` (or any future brand under `brands/<id>/`) everywhere.

- [ ] **Step 4: Run full studio test suite**

Run: `just studio-test`
Expected: PASS across all Rust and Python tests.

- [ ] **Step 5: Commit**

```bash
git add studio/pipeline/critic_loop.py studio/pipeline/orchestrator.py studio/pipeline/resolve_handoff.py infra/modal/render_fframes.py studio/pipeline/tests/test_studio_qc_and_rights.py
git commit -m "feat(pipeline): wire brand-neutral orchestrator, critic, resolve offsets, and modal passes"
```
