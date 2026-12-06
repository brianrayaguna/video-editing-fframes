# Studio-Grade AI Directing, Editing & Anti-Slop Architecture Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a closed-loop, neuro-symbolic video directing, verification, and surgical fault-routing architecture for `video-editing-fframes` that bridges declarative episode specifications (`episode_spec.json` + word-aligned captions) to deterministic Rust rendering (`fframes` + `brands/<brand-id>/kit`) without violating core engine neutrality, `SKILL.md` no-codegen rules, or local macOS/Python 3.15 toolchain constraints.

**Architecture:** The system is split into two independently deliverable phases. **Phase 1 (Tasks 1–6)** builds the deterministic foundation: a brand-neutral Rust IR/runtime library and validator CLI (`studio/fframes-director`) using exact rational time and continuous-stage scene windows (loaded via `include_str!`/`OnceLock` instead of Rust codegen), upgraded Geoverum schemas and stdlib spec validation, DTCG token single-source-of-truth tests and token-driven `verify_craft.py`, a lexer-safe multiline `lint_anti_slop.py`, and a two-tier ground-truth `.mp4` gate in `analyze_samples.py`. **Phase 2 (Tasks 7–10)** layers zero-dependency speech/caption QA (`voice_align.py` emitting strictly `fframes`-compliant `captions.json`), a dual-track fault-routing Critic (`critic_loop.py`), a parallel DAG runner (`orchestrator.py`), `justfile` conveniences, and end-to-end verification on the real `brands/geoverum/kit/examples/visual_audit` target.

**Tech Stack:** Rust 1.99 (`edition = "2024"`, `serde`, `serde_json`, `thiserror`, `fframes`), Python 3.15 (stdlib `unittest`, `json`, `re`, `subprocess`, `concurrent.futures` + `numpy`), FFmpeg / FFprobe (macOS Homebrew), Skia Metal (`fframes_skia_renderer`).

**Spec:** [studio-grade-ai-video-directing-and-editing-architecture.md](file:///Users/brianrayaguna/video-editing-fframes/docs/research/studio-grade-ai-video-directing-and-editing-architecture.md)

## Global Constraints

- **Core Engine Neutrality (`AGENTS.md`):** Crates under `fframes*`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, and `cargo-fframes` remain 1:1 with upstream `dmtrKovalenko/fframes` and never import or reference `studio/`, `brands/`, or `productions/`.
- **Multi-Brand Isolation (`AGENTS.md`):** Brand-neutral IR and orchestration live under `studio/`; brand rules, tokens, schemas, analyzers, and kits live exclusively under `brands/<brand-id>/`.
- **No External Rust Codegen (`.agents/skills/fframes-video/SKILL.md`):** Never generate `.rs` source files or Rust data tables via external scripts. Load validated JSON IR/captions into Rust via `include_str!` / `MediaDirectory` + `OnceLock`.
- **Render Determinism (`AGENTS.md`):** `Video::render_frame` remains pure, deterministic, panic-free, and free of runtime I/O or per-frame `Drone3dRig::evaluate` calls (`O(1)` `BakedCameraPath::pose(frame)` and `CompiledTimeline` lookups only).
- **Strict `fframes` Captions Schema (`.agents/skills/fframes-video/references/captions.md`):** Any `captions.json` placed in `media/` MUST have only `{"cues": [...]}` at the top level and only allowed cue/word keys (`start`, `end`, `text` or `words`, optional `id`, `speaker`, `space_before`, `metadata`); unknown keys fail `CaptionTrack::parse`.
- **macOS Metal Feature Isolation (`README.md` / `justfile`):** On macOS, never unify `metal` and `vulkan` in a single `cargo check --workspace`. Always exclude `fframes_native_player` and `fframes_skia_renderer` from blanket workspace checks and check them individually with `metal,fframes/videotoolbox`.
- **Local Toolchain Reality (No Mandatory Uninstalled Packages):** All Python scripts and tests must run with system `python3` (3.15) + `numpy` + `ffmpeg`/`ffprobe` using `python3 -m unittest` (zero mandatory `pytest`, `jsonschema`, `PIL`, `faster-whisper`, or `just`). External STT/VLM backends are opt-in via pluggable adapters.
- **Single Source of Truth for Geoverum Thresholds (`brands/geoverum/tokens/*.tokens.json`):** `hold_median_max_px_per_f2 = 0.05`, `visual_anticipation_lead_frames = -3`, `av_sync.transition_prelap_frames = -3.5`, `master_integrated_lufs_target = -18.6`, `true_peak_ceiling_dbfs = -1.5`, `pattern_interrupt_cadence.p10_p90_interval_s = [1.35, 2.61]`, `max_focal_labels_per_beat = 3`, organic 9:16 safe zone `Top >= 269`, `Bottom <= 1450`, `Left >= 72`, `Upper-Right <= 980`, `Lower-Right (y >= 840) <= 888`.
- **No Phantom Production Paths:** `productions/` is local, gitignored, and currently empty; all automated verification runs against tracked fixtures and `brands/geoverum/kit/examples/visual_audit`.

## Review Focus

1. **Continuous Camera Rig vs. Discrete `Scene` Boundaries & Frame-0 Pre-Lap Clamping:** J-cut audio pre-laps (`-3.5f`) and visual anticipation leads (`-3f`) near frame `0` or act boundaries must saturate cleanly at frame `0` (never underflow `usize`) and preserve exact `SpineAct` frame sums without double-rendering transitions — pinned in Task 2 tests.
2. **Hold-Jerk Regime-Boundary Trimming (`0.05 px/f²`):** Trimming `±2` frames adjacent to `whip_swoop`/`orbital` transitions inside `verify_craft.py` ensures legitimate swoosh ramp-downs do not falsely trigger `camera_smooth_jerk_hold`, while oscillating holds still fail — pinned in Task 4 tests.
3. **Multiline SVG Tags & `http://` URLs Inside `svgr!`:** Comment stripping in `lint_anti_slop.py` must ignore `//` inside string literals (such as `xmlns="http://www.w3.org/2000/svg"`) while still catching multiline `<text\n stroke-width="8">` and `<rect rx="12"\n stroke="#fff">` — pinned in Task 5 tests.
4. **Strict `fframes` `captions.json` Load Parity & Synthetic Uniform-Timing Rejection:** `voice_align.py` must reject evenly interpolated word durations and emit `captions.json` accepted verbatim by `fframes::captions::CaptionTrack::parse` — pinned in Task 7 and Task 10 tests.
5. **Silent `.mp4` Handling & Critic Non-Termination / Regression Guards:** `analyze_samples.py --gate-tokens` must handle no-audio videos cleanly without crashing FFmpeg and distinguish Hard Fail vs. Soft Advisory (preventing 9/10 gold-standard Geoverum corpus rejections), while `critic_loop.py` must freeze passing beats and halt at `max_iterations = 3` — pinned in Task 6 and Task 8 tests.

---

## Scope & File Structure

### Phase 1: Core Deterministic Studio IR, Schemas & Verification Gates
- Modify: `Cargo.toml` — add `"studio/fframes-director"` to `[workspace].members`.
- Create: `studio/fframes-director/Cargo.toml` — brand-neutral library + CLI crate (`serde`, `serde_json`, `thiserror` — all already cached in `Cargo.lock`).
- Create: `studio/fframes-director/src/lib.rs` — public crate exports.
- Create: `studio/fframes-director/src/rational_time.rs` — OTIO-compatible `RationalTime` and `TimeRange`.
- Create: `studio/fframes-director/src/ir.rs` — `StoryCharge`, `NarrativeValueShift`, `SpineAct`, `EditorialBeat`, `DirectorTimeline`, `IrValidationError`, `DirectorTimeline::validate`.
- Create: `studio/fframes-director/src/runtime.rs` — `CompiledTimeline`, `ActSceneWindow`, `O(1)` frame/beat/act queries, J-cut/L-cut & anticipation frame math (bridges continuous rigs with discrete `fframes::Scene`s without codegen).
- Create: `studio/fframes-director/src/bin/fframes-director.rs` — CLI (`validate`, `inspect`, `from-spec`).
- Modify: `brands/geoverum/schemas/episode_spec.schema.json` — schema v2 (`schema_version`, canonical archetypes, `value_shift`, `beats[]`, required `uniqueness_signature` & `psychology_architecture` for v2).
- Create: `brands/geoverum/analysis/validate_spec.py` — stdlib validator for schema compliance, McKee value shifts, cadence bounds, focal caps, and cross-episode uniqueness.
- Modify: `brands/geoverum/kit/src/lib.rs` — add DTCG token single-source-of-truth parity unit test (`serde_json` already in `[dev-dependencies]`) and fix any verified token drift.
- Modify: `brands/geoverum/analysis/verify_craft.py` — load thresholds from `brands/geoverum/tokens/*.tokens.json`, reconcile safe zones and `0.05 px/f²` hold jerk with `±2f` boundary trimming, add `--subtitle-band`, `--spec`, `max_focal_labels_per_beat`, and `pattern_interrupt_cadence`.
- Modify: `brands/geoverum/analysis/lint_anti_slop.py` — string-safe comment stripper, multiline `<tag ...>` scanner, `NO_LINEAR_SPATIAL_EASING`, `--self-test`.
- Modify: `brands/geoverum/analysis/analyze_samples.py` — two-tier `--gate-tokens <tokens_dir> [--strict] [--allow-no-audio] [--json-out <path>]` ground-truth `.mp4` gate + audio-stream presence check.

### Phase 2: Speech Alignment, Dual-Track Critic, DAG Orchestrator & Pilot Verification
- Create: `studio/pipeline/__init__.py`
- Create: `studio/pipeline/voice_align.py` — stdlib+numpy word-timestamp ingest/QA, uniform-interpolation rejection, 179–215 WPM / 2–5 word phrase / breath-pause QA, strictly `fframes`-valid `captions.json` + `keyword_anchors.json` + `voice_qc.json`, opt-in `--aligner-cmd`.
- Create: `studio/pipeline/critic_loop.py` — dual-track deterministic Critic with beat freezing, typed single-cause fault routing (`F_retrieval`, `F_script`, `F_layout`, `F_timing`), `max_iterations = 3` guard, pluggable `VisionCriticBackend`.
- Create: `studio/pipeline/orchestrator.py` — parallel DAG runner (`validate_spec` || `voice_align` -> `fframes-director` -> trace/strip/render -> `lint` + `verify_craft` + `analyze_samples --gate-tokens` -> `critic_loop`) using `FFRAMES_TRACE_OUT` / `GEOVERUM_AUDIT_TRACE`.
- Create: `studio/pipeline/tests/test_studio_pipeline.py` — `unittest` suite covering `validate_spec`, `analyze_samples --gate-tokens`, `voice_align`, `critic_loop`, and `orchestrator`.
- Create: `studio/pipeline/tests/fixtures/visual_audit_spec.json` — valid Geoverum v2 episode spec matching `visual_audit` (5 acts, 300 frames @ 30 FPS).
- Modify: `brands/geoverum/kit/examples/visual_audit/main.rs` — support standard `FFRAMES_TRACE_OUT` fallback alongside `GEOVERUM_AUDIT_TRACE` and ensure trace telemetry passes the reconciled `verify_craft.py` gate.
- Modify: `justfile` — add `validate-spec`, `director-validate`, `gate`, and `studio-test` recipes (plus update `test` to include `fframes-director`).

---

## Phase 1: Core Deterministic Studio IR, Schemas & Verification Gates

### Task 1: Scaffold `studio/fframes-director` Crate & Exact `RationalTime` Primitives

**Files:**
- Modify: `Cargo.toml:3-17`
- Create: `studio/fframes-director/Cargo.toml`
- Create: `studio/fframes-director/src/lib.rs`
- Create: `studio/fframes-director/src/rational_time.rs`

**Interfaces:**
- Consumes: Workspace lints from root `Cargo.toml`, cached crates `serde`, `serde_json`, `thiserror`.
- Produces:
  - `pub struct RationalTime { pub value: i64, pub rate: u32 }`
  - `pub struct TimeRange { pub start: RationalTime, pub duration: RationalTime }`
  - `RationalTime::new(value: i64, rate: u32) -> Result<Self, RationalTimeError>`
  - `RationalTime::from_seconds(sec: f64, rate: u32) -> Result<Self, RationalTimeError>`
  - `RationalTime::to_seconds(self) -> f64`
  - `RationalTime::to_frame_ceil(self) -> usize`
  - `RationalTime::to_frame_round(self) -> usize`
  - `RationalTime::rescaled_to(self, target_rate: u32) -> Result<Self, RationalTimeError>`
  - `RationalTime::offset_frames(self, delta_frames: i64) -> Self`
  - `TimeRange::end_exclusive(self) -> RationalTime`
  - `TimeRange::frame_span(self) -> (usize, usize)` (half-open `[start, end)` clamped at `0`)
  - `TimeRange::overlaps(self, other: TimeRange) -> bool`

- [ ] **Step 1: Add `"studio/fframes-director"` to root `Cargo.toml` and create `studio/fframes-director/Cargo.toml` and `src/lib.rs`**

In `Cargo.toml`, append `"studio/fframes-director"` to `[workspace].members` without touching `exclude = ["productions"]` or any `fframes*` crate.
In `studio/fframes-director/Cargo.toml`, set `name = "fframes-director"`, `edition = "2024"`, `publish = false`, `[lints] workspace = true`, dependencies `serde = { version = "1.0", features = ["derive"] }`, `serde_json = "1.0"`, `thiserror = "2.0"` (verify exact `thiserror` major version in `Cargo.lock` before finalizing so `--offline` succeeds cleanly).

- [ ] **Step 2: Write failing unit tests in `studio/fframes-director/src/rational_time.rs`**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rational_time_rejects_zero_rate_and_preserves_exact_frame_math() {
        assert!(RationalTime::new(10, 0).is_err());
        let t = RationalTime::from_seconds(1.5, 30).unwrap();
        assert_eq!(t, RationalTime { value: 45, rate: 30 });
        assert_eq!(t.to_frame_round(), 45);
        assert_eq!(t.offset_frames(-50).to_frame_round(), 0); // saturates at 0
        assert_eq!(t.rescaled_to(60).unwrap(), RationalTime { value: 90, rate: 60 });
    }

    #[test]
    fn time_range_computes_half_open_span_and_overlap_accurately() {
        let a = TimeRange {
            start: RationalTime::new(0, 30).unwrap(),
            duration: RationalTime::new(60, 30).unwrap(),
        };
        let b = TimeRange {
            start: RationalTime::new(60, 30).unwrap(),
            duration: RationalTime::new(60, 30).unwrap(),
        };
        let c = TimeRange {
            start: RationalTime::new(59, 30).unwrap(),
            duration: RationalTime::new(30, 30).unwrap(),
        };
        assert_eq!(a.frame_span(), (0, 60));
        assert!(!a.overlaps(b));
        assert!(a.overlaps(c));
    }
}
```

- [ ] **Step 3: Run test to verify it fails**

Run: `cargo test -p fframes-director --lib`
Expected: FAIL because `rational_time` types/methods are not yet implemented.

- [ ] **Step 4: Implement `RationalTime`, `TimeRange`, and `RationalTimeError` in `studio/fframes-director/src/rational_time.rs`**

Use integer arithmetic (`i128` intermediates in `rescaled_to` and `overlaps` to avoid overflow and float drift); clamp negative values to `0` in `to_frame_round` / `to_frame_ceil` / `frame_span`.

- [ ] **Step 5: Run tests and macOS Metal-isolated check to verify pass**

Run:
```bash
cargo test -p fframes-director --lib
cargo check --workspace --exclude fframes_native_player --exclude fframes_skia_renderer --features fframes/videotoolbox
```
Expected: PASS with 0 warnings under workspace pedantic clippy lints.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml Cargo.lock studio/fframes-director/
git commit -m "feat(director): scaffold fframes-director crate with exact RationalTime primitives"
```

---

### Task 2: Addressable Timeline IR, Continuous-Stage Runtime Lookup & Validation CLI (Zero Codegen)

**Files:**
- Create: `studio/fframes-director/src/ir.rs`
- Create: `studio/fframes-director/src/runtime.rs`
- Create: `studio/fframes-director/src/bin/fframes-director.rs`
- Modify: `studio/fframes-director/src/lib.rs`

**Interfaces:**
- Consumes: `RationalTime`, `TimeRange` from Task 1.
- Produces:
  - `pub enum StoryCharge { Positive, Negative, Neutral }`
  - `pub struct NarrativeValueShift { pub story_value: String, pub start_charge: StoryCharge, pub end_charge: StoryCharge, pub turning_point_s: f64, pub information_gap: String }`
  - `pub struct SpineAct { pub id: String, pub range: TimeRange, pub world: String, pub value_shift: NarrativeValueShift, pub transition_out: String }`
  - `pub struct EditorialBeat { pub id: String, pub act_id: String, pub range: TimeRange, pub world: String, pub camera_regime: String, pub pattern_interrupt_kind: String, pub visual_anticipation_lead_f: i32, pub audio_prelap_f: i32, pub focal_labels_max: u8, pub narration_anchor_word: Option<String>, pub transition_out: String, pub frozen: bool }`
  - `pub struct DirectorTimeline { pub episode_id: String, pub brand: String, pub fps: u32, pub width: u32, pub height: u32, pub acts: Vec<SpineAct>, pub beats: Vec<EditorialBeat> }`
  - `DirectorTimeline::validate(&self) -> Result<(), Vec<IrValidationError>>`
  - `DirectorTimeline::compile(&self) -> Result<CompiledTimeline, Vec<IrValidationError>>`
  - `CompiledTimeline::from_json_str(raw: &str) -> Result<Self, CompileError>`
  - `CompiledTimeline::total_frames(&self) -> usize`
  - `CompiledTimeline::act_at(&self, frame_0idx: usize) -> Option<&ActSceneWindow>`
  - `CompiledTimeline::beat_at(&self, frame_0idx: usize) -> Option<&BeatWindow>`
  - `CompiledTimeline::audio_prelap_frame(visual_peak_frame: usize, prelap_f: i32) -> usize`
  - `CompiledTimeline::anticipation_frame(keyword_frame: usize, lead_f: i32) -> usize`
  - `CompiledTimeline::act_windows(&self) -> &[ActSceneWindow]` (maps each `SpineAct` to its exact global `[start_frame, end_frame)` window so discrete `fframes::Scene` implementations index directly into one shared continuous `BakedCameraPath` without double-rendering transitions)
  - CLI binary `fframes-director`: `validate <ir.json>` and `inspect <ir.json> [--json]` (zero `.rs` codegen).

- [ ] **Step 1: Write failing unit tests in `ir.rs` and `runtime.rs`**

Cover:
1. `validate_rejects_mckee_nonevent_act`: `start_charge == end_charge` fails with `IrValidationError::NarrativeNonevent`.
2. `validate_rejects_act_gaps_and_overlaps`: non-contiguous acts fail with `IrValidationError::ActBoundaryGap` / `ActOverlap`.
3. `validate_rejects_focal_label_overload_and_invalid_prelap`: `focal_labels_max > 3` or `audio_prelap_f` outside `[-12, 0]` fails.
4. `validate_checks_pattern_interrupt_cadence_and_drought`: drought `> 3.0s` between non-`"none"` interrupts fails with `IrValidationError::PatternInterruptDrought`.
5. `compiled_timeline_bridges_discrete_acts_and_saturates_prelap_at_zero` (Review Focus #1): verifies `total_frames()` equals exact sum of contiguous `ActSceneWindow`s, `act_at(frame)` / `beat_at(frame)` are `O(1)`/`O(log N)` across boundaries without double-counting boundary frames, and `audio_prelap_frame(2, -4) == 0` and `anticipation_frame(1, -3) == 0`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p fframes-director`
Expected: FAIL with missing modules/types.

- [ ] **Step 3: Implement `ir.rs`, `runtime.rs`, and `src/bin/fframes-director.rs`**

Implement validation rules directly against the struct fields (keep `DirectorTimeline` brand-neutral with sensible default cadence bounds `[1.2, 3.0]` seconds that brands can override via optional `CadenceLimits` parameter).
In `src/bin/fframes-director.rs`, use minimal std `env::args()` parsing (zero extra crate deps) supporting `validate <path>` (exits 0 on valid, 1 with JSON errors on invalid) and `inspect <path>` (prints act/beat frame windows as JSON).

- [ ] **Step 4: Run tests and clippy**

Run:
```bash
cargo test -p fframes-director
cargo clippy -p fframes-director --all-targets -- -D warnings
```
Expected: PASS with 0 warnings.

- [ ] **Step 5: Commit**

```bash
git add studio/fframes-director/
git commit -m "feat(director): add addressable Timeline IR, continuous-stage runtime, and validator CLI"
```

---

### Task 3: Geoverum `episode_spec.schema.json` v2 & Zero-Dependency `validate_spec.py`

**Files:**
- Modify: `brands/geoverum/schemas/episode_spec.schema.json`
- Create: `brands/geoverum/analysis/validate_spec.py`

**Interfaces:**
- Consumes: `brands/geoverum/schemas/episode_spec.schema.json`, `brands/geoverum/tokens/camera.tokens.json`, `brands/geoverum/tokens/motion.tokens.json`.
- Produces:
  - CLI `python3 brands/geoverum/analysis/validate_spec.py <episode_spec.json> [--siblings-dir <dir>] [--json] [--self-test]`
  - Python functions `validate_spec_dict(spec: dict, tokens_dir: Path, sibling_specs: list[dict] | None = None) -> list[dict]` and `spec_to_director_ir(spec: dict) -> dict` (so `episode_spec.json` compiles cleanly into `DirectorTimeline` JSON for `fframes-director`).

- [ ] **Step 1: Extend `brands/geoverum/schemas/episode_spec.schema.json` cleanly**

Preserve backwards compatibility for v1 specs while adding:
- Optional `"schema_version": { "enum": ["1.0", "2.0"], "default": "2.0" }`.
- Normalize `uniqueness_signature.narrative_archetype` enum to include canonical playbook names (`hidden_system_invisible_rule`, `human_vs_nature_megaproject`) alongside existing values (`false_equivalence_untangler`, `scale_paradox_mind_bend`, `cartographic_mystery_detective`, `rule_breaker_anthology`, `extreme_journey_or_data_split`).
- Add `scenes[].value_shift` (`story_value`, `start_charge`, `end_charge`, `turning_point_s`, `information_gap`) and top-level `beats[]` (`id`, `scene_id`, `start_s`, `end_s`, `world`, `camera_regime`, `pattern_interrupt_kind`, `anticipation_lead_f`, `audio_prelap_f`, `focal_labels`, `narration_keyword`, `transition_out`).

- [ ] **Step 2: Write `validate_spec.py` with built-in `--self-test` first (failing test)**

Define `--self-test` assertions using stdlib only (zero `jsonschema` requirement):
1. Valid v2 spec passes with `[]` findings and converts cleanly via `spec_to_director_ir`.
2. Missing `uniqueness_signature` or `psychology_architecture` on `"schema_version": "2.0"` fails with rule `require_v2_blocks`.
3. Scene with `start_charge == end_charge` fails with rule `mckee_value_shift`.
4. Beat with `len(focal_labels) > 3` fails with rule `max_focal_labels_per_beat`.
5. Pattern-interrupt drought `> 3.0s` (or median outside token `p10_p90_interval_s` `[1.35, 2.61]`) flags `pattern_interrupt_cadence`.
6. Sibling episode sharing the exact `(narrative_archetype, biome_grade, tuple(sorted(signature_mechanics)))` tuple fails with rule `cross_episode_uniqueness`.

- [ ] **Step 3: Implement `validate_spec_dict`, `spec_to_director_ir`, and CLI in `brands/geoverum/analysis/validate_spec.py`**

Load `max_focal_labels_per_beat` and `pattern_interrupt_cadence.p10_p90_interval_s` directly from `brands/geoverum/tokens/{motion,camera}.tokens.json` and read enum sets from `brands/geoverum/schemas/episode_spec.schema.json` directly using stdlib `json`.

- [ ] **Step 4: Run `--self-test` to verify pass**

Run: `python3 brands/geoverum/analysis/validate_spec.py --self-test`
Expected: `SELF-TEST PASS` and exit code `0`.

- [ ] **Step 5: Commit**

```bash
git add brands/geoverum/schemas/episode_spec.schema.json brands/geoverum/analysis/validate_spec.py
git commit -m "feat(geoverum): add v2 episode spec schema and zero-dep spec validator"
```

---

### Task 4: Single-Source-of-Truth Token Parity Tests & Token-Driven `verify_craft.py`

**Files:**
- Modify: `brands/geoverum/kit/src/lib.rs` (add DTCG token parity test using existing `dev-dependencies` `serde_json`)
- Modify: `brands/geoverum/analysis/verify_craft.py`

**Interfaces:**
- Consumes: `brands/geoverum/tokens/{foundation,motion,camera,audio}.tokens.json`.
- Produces:
  - Rust unit test `tokens_match_dtcg_json_single_source_of_truth` in `brands/geoverum/kit/src/lib.rs` asserting exact parity between `crate::tokens::{timing, safe_zone, audio, fonts}` and the 4 JSON token files (no fragile `build.rs` source-parsing hack).
  - Updated `verify_craft.py`:
    - `load_craft_config(tokens_dir: Path, subtitle_band: str = "default_71pct") -> dict`
    - `verify_trace(records: list[dict], config: dict | None = None, spec: dict | None = None) -> list[dict]`
    - CLI flags `--tokens-dir <dir>`, `--subtitle-band default_71pct|alt_low_80pct`, `--spec <episode_spec.json>`, `--self-test`.

- [ ] **Step 1: Add failing DTCG token parity test in `brands/geoverum/kit/src/lib.rs`**

Read `../../tokens/{foundation,motion,camera,audio}.tokens.json` relative to `env!("CARGO_MANIFEST_DIR")` using `serde_json::Value`, and assert exact equality for:
- `HOLD_JERK_MAX_PX_F2 == 0.05`
- `VISUAL_ANTICIPATION_LEAD_FRAMES == -3.0`
- `AV_SYNC_PRELAP_FRAMES == -3.5`
- `MASTER_INTEGRATED_LUFS == -18.6`, `TRUE_PEAK_CEILING_DBFS == -1.5`, `NARRATION_LUFS == -17.0`
- `ORGANIC_TOP == 269.0`, `ORGANIC_MAX_Y == 1450.0`, `ORGANIC_LEFT == 72.0`, `ORGANIC_RIGHT_UPPER_MARGIN == 100.0`, `ORGANIC_RIGHT_LOWER_MARGIN == 192.0`, `RIGHT_RAIL_START_Y == 840.0`
- `SUBTITLE_FADE_IN_FRAMES == 4.0`, `PATTERN_INTERRUPT_MEDIAN_S == 1.93`, `SWOOSH_MEDIAN_FRAMES == 9.0`

- [ ] **Step 2: Run `cargo test -p fframes-geoverum-kit --lib` and verify token parity**

Run: `cargo test -p fframes-geoverum-kit --lib tokens_match_dtcg_json`
Expected: PASS (or if any drift exists, reconcile `tokens.rs` to match `*.tokens.json` so it passes).

- [ ] **Step 3: Expand `verify_craft.py` `run_self_test()` with failing cases for all reconciled rules**

Add must-pass and must-fail tests for:
1. Reconciled safe-zone bounds (`x0 = 60` now fails `< 72`; `y0 = 250` now fails `< 269`; `x1 = 900` at `y1 = 950` now fails `> 888`).
2. Tightened `camera_smooth_jerk_hold` (`<= 0.05 px/f²`) WITH `±2f` regime-boundary trimming (Review Focus #2): a smooth `hold_micro_creep` right after a `whip_swoop` with a ramp artifact on its first 2 frames MUST PASS, while an interior hold oscillation with `med_jerk = 0.08` MUST FAIL.
3. Dual subtitle band (`--subtitle-band alt_low_80pct` checks `[1510.0, 1590.0]` and does NOT collide with a label at `y = 1360`).
4. `max_focal_labels_per_beat`: 4 concurrent non-background focal labels (`> 3`) or `> 6` total labels fails; `<= 3` focal labels passes.
5. `pattern_interrupt_cadence`: passing a spec/IR with a drought `> 3.0s` fails when `--spec` is supplied.

- [ ] **Step 4: Implement token loading and upgraded rules in `brands/geoverum/analysis/verify_craft.py`**

Load defaults from `Path(__file__).resolve().parent.parent / "tokens"` via `load_craft_config(...)` (parsing `"269px"` dimension strings cleanly). Keep `verify_trace(records)` backwards-compatible when called with 1 argument.

- [ ] **Step 5: Run tests to verify pass**

Run:
```bash
cargo test -p fframes-geoverum-kit --lib
python3 brands/geoverum/analysis/verify_craft.py --self-test
```
Expected: Both PASS.

- [ ] **Step 6: Commit**

```bash
git add brands/geoverum/kit/src/lib.rs brands/geoverum/analysis/verify_craft.py
git commit -m "feat(geoverum): enforce DTCG token parity and token-driven craft verification"
```

---

### Task 5: Lexer-Safe Multiline Anti-Slop Linter (`lint_anti_slop.py`)

**Files:**
- Modify: `brands/geoverum/analysis/lint_anti_slop.py`

**Interfaces:**
- Produces:
  - `strip_rust_comments(src: str) -> str` (preserves newline counts for accurate line reporting AND never strips `//` or `/*` inside `"..."` or `r#"..."#` string literals)
  - `extract_svg_tags(src: str) -> list[tuple[int, str]]` (returns `(start_lineno, normalized_tag)` for every `<tag ...>` spanning 1+ lines)
  - `lint_source_text(text: str, path: pathlib.Path) -> list[tuple[pathlib.Path, int, str, str]]`
  - New rule `NO_LINEAR_SPATIAL_EASING` flagging `Easing::Linear` inside spatial `timeline!` / `KeyFrame` declarations (`translate`, `scale`, `x`, `y`, `pos`, `offset`) while allowing `rot`/`angle`/`progress`/`opacity`/`hue`.
  - CLI flag `--self-test`.

- [ ] **Step 1: Add failing `--self-test` fixtures to `lint_anti_slop.py`**

Include tests for:
1. Multiline `<text\n  x="540"\n  stroke-width="8">` triggers `NO_CARTOON_TEXT_OUTLINE` with accurate starting line number.
2. Multiline `<rect\n  rx="12"\n  stroke="#00ffff" />` triggers `NO_BOXED_PILLS`.
3. `<svg xmlns="http://www.w3.org/2000/svg">` followed by `<text stroke-width="8">` is NOT corrupted by comment stripping (Review Focus #3).
4. Commented-out `// <text stroke-width="10">` and `/* render_drone_hud() */` produce `0` violations.
5. `let x = frame.animate(timeline!(0.0 => 100.0, Easing::Linear));` triggers `NO_LINEAR_SPATIAL_EASING`, whereas `let rot_deg = frame.animate(timeline!(0.0 => 360.0, Easing::Linear));` passes with `0` violations.

- [ ] **Step 2: Run `--self-test` to verify it fails**

Run: `python3 brands/geoverum/analysis/lint_anti_slop.py --self-test`
Expected: FAIL before implementation.

- [ ] **Step 3: Implement `strip_rust_comments`, `extract_svg_tags`, `NO_LINEAR_SPATIAL_EASING`, and `argparse` CLI in `brands/geoverum/analysis/lint_anti_slop.py`**

Implement a character-level state machine for `strip_rust_comments` (handling normal strings with `\"` escapes, raw strings `r#"..."#`, line comments `//`, and nested block comments `/* ... */`, replacing comment bodies with spaces while preserving `\n` so every line number stays exact). Run tag-based rules (`NO_BOXED_PILLS`, `NO_CARTOON_TEXT_OUTLINE`, `NO_FLOATING_PAPER_CARDS`) on whitespace-normalized `<...>` tags and symbol rules on comment-stripped text.

- [ ] **Step 4: Run `--self-test` to verify pass**

Run: `python3 brands/geoverum/analysis/lint_anti_slop.py --self-test`
Expected: `SELF-TEST PASS` and exit code `0`.

- [ ] **Step 5: Commit**

```bash
git add brands/geoverum/analysis/lint_anti_slop.py
git commit -m "feat(geoverum): upgrade anti-slop linter to string-safe multiline scanner with self-test"
```

---

### Task 6: Two-Tier Ground-Truth `.mp4` Token Gate in `analyze_samples.py`

**Files:**
- Modify: `brands/geoverum/analysis/analyze_samples.py`

**Interfaces:**
- Consumes: `brands/geoverum/tokens/{foundation,camera,audio}.tokens.json`, rendered `.mp4` files.
- Produces:
  - `has_audio_stream(video_path: Path) -> bool` (checks `ffprobe` stream list so silent renders do not crash `analyze_audio`)
  - `evaluate_gate(visual_summary: dict, audio_summary: dict | None, tokens_dir: Path, allow_no_audio: bool = False) -> dict` returning:
    - `status`: `"PASS"` | `"WARN"` | `"FAIL"`
    - `hard_failures`: list of `{metric, actual, expected, severity: "hard"}`
    - `advisories`: list of `{metric, actual, expected, severity: "warn"}`
    - `metrics`: full per-metric dict
  - CLI mode: `python3 brands/geoverum/analysis/analyze_samples.py --gate-mp4 <video.mp4> --gate-tokens <brands/geoverum/tokens> [--strict] [--allow-no-audio] [--json-out <report.json>]` (retaining backwards-compatible `--input-dir` / `--out-dir` corpus mode!).

**Calibration Rule (Empirically Verified Against 20-Sample Corpus):**
Hard-ANDing all 9 P10–P90 bands rejects 9/10 gold-standard Geoverum v2 reference videos. Therefore:
- **Hard Fail (exit 1):**
  - `cam_jerk_hold_median > hold_median_max_px_per_f2` (`0.05` — 10/10 corpus pass)
  - When audio present: `true_peak_dbfs > -1.0` (broadcast clipping ceiling), `integrated_lufs` outside `[-21.0, -16.0]`, `abs(av_sync_best_lag_frames) > 6` (`> 200ms` catastrophic desync).
  - When audio absent and `--allow-no-audio` not set: `missing_audio_stream`.
- **Soft Advisory (severity `"warn"`, exits 0 unless `--strict`, routed to Critic):**
  - `integrated_lufs` outside `[-19.2, -18.0]`, `true_peak_dbfs > -1.5`, `ducking_lowmid_delta_db` outside `[-26.0, -15.0]`, `av_sync_best_lag_frames` outside `[-5, -2]`, `luma_mean_avg` outside `[70.6, 116.8]`, `sat_mean_avg` outside `[0.505, 0.690]`, `vignette_falloff_pct` outside `[10.0, 28.0]`, `pattern_interrupt_median_s` outside `[1.35, 2.61]`.

- [ ] **Step 1: Add `--self-test` to `analyze_samples.py` testing `evaluate_gate` and silent-video safety**

Test cases:
1. Synthetic ideal summary passes with `status == "PASS"`, `hard_failures == []`, `advisories == []`.
2. `cam_jerk_hold_median = 0.09` or `true_peak_dbfs = -0.2` produces `status == "FAIL"` with non-empty `hard_failures`.
3. High-key daylight biome (`vignette_falloff_pct = 6.0`) with clean audio/jerk produces `status == "WARN"` (`hard_failures == []`, 1 advisory) and exits `0` without `--strict` or `1` with `--strict`.
4. `audio_summary = None` fails when `allow_no_audio=False` and passes visual checks when `allow_no_audio=True` (Review Focus #5).
5. Cross-check against `brands/geoverum/analysis/corpus_manifest.json` v2 samples confirms `>= 8/10` reference samples have zero `hard_failures` on kinematics/photometry.

- [ ] **Step 2: Implement `has_audio_stream`, `evaluate_gate`, and `--gate-mp4` / `--gate-tokens` / `--self-test` CLI modes in `brands/geoverum/analysis/analyze_samples.py`**

Make `--input-dir` / `--out-dir` optional when `--gate-mp4` or `--self-test` is provided so existing corpus batch invocations remain 100% unchanged.

- [ ] **Step 3: Run self-test to verify pass**

Run: `python3 brands/geoverum/analysis/analyze_samples.py --self-test`
Expected: `SELF-TEST PASS` and exit code `0`.

- [ ] **Step 4: Commit**

```bash
git add brands/geoverum/analysis/analyze_samples.py
git commit -m "feat(geoverum): add two-tier ground-truth mp4 token gate to analyze_samples"
```

---

## Phase 2: Speech Alignment, Dual-Track Critic, DAG Orchestrator & Pilot Verification

### Task 7: Zero-Dependency Speech/Caption QA & `fframes`-Strict `voice_align.py`

**Files:**
- Create: `studio/pipeline/__init__.py`
- Create: `studio/pipeline/voice_align.py`

**Interfaces:**
- Consumes: Word-timestamp JSON (Whisper / ElevenLabs / Deepgram / `fframes` cue format) or WebVTT, optional audio file (for `ffprobe` duration check) or optional `--aligner-cmd "<cmd>"` shell adapter, plus `brands/geoverum/tokens/{motion,audio}.tokens.json`.
- Produces:
  - Strictly `fframes`-valid `captions.json`: top-level `{"cues": [{"start": f, "end": f, "words": [{"text": s, "start": f, "end": f}]}]}` — ZERO unknown top-level/cue/word keys!
  - `keyword_anchors.json`: `{"anchors": [{"keyword": s, "word_start_s": f, "word_frame": int, "visual_lead_frame": int, "audio_prelap_frame": int}]}`
  - `voice_qc.json`: `{"status": "PASS"|"FAIL", "wpm": f, "median_words_per_phrase": f, "max_zero_breath_stretch_s": f, "findings": [...]}`
  - Functions: `detect_uniform_interpolation(words: list[dict]) -> bool`, `slice_words_into_cues(words: list[dict], min_words: int = 2, max_words: int = 5) -> list[dict]`, `evaluate_voice_qc(cues: list[dict], words: list[dict], tokens_dir: Path) -> dict`, `build_keyword_anchors(words: list[dict], keywords: list[str], fps: int, visual_lead_f: int, audio_prelap_f: float) -> list[dict]`.

- [ ] **Step 1: Create `studio/pipeline/__init__.py` and write failing `unittest` tests in `studio/pipeline/tests/test_studio_pipeline.py` for `voice_align.py`**

Test assertions:
1. `test_voice_align_rejects_uniform_interpolation` (Review Focus #4): 10 words with identical `0.300s` durations (coefficient of variation `< 0.02`) triggers `uniform_word_timing_interpolation` failure.
2. `test_voice_align_enforces_wpm_phrase_len_punctuation_and_breath_pauses`:
   - Narration outside `[179, 215]` WPM fails `narration_wpm_range`.
   - Trailing `.` on caption cue fails `no_trailing_period` (while `?` and `...` pass).
   - Continuous speech `> 12.0s` without a `>= 0.25s` inter-word gap fails `tts_breath_plateau`.
3. `test_voice_align_outputs_strict_fframes_captions_schema`: top-level keys `== {"cues"}`, every cue has only allowed `fframes` keys (`start`, `end`, `words` or `text`, optional `id`/`speaker`/`metadata`), words are strictly ordered, non-overlapping, and bounded inside `[cue.start, cue.end]`.
4. `test_voice_align_keyword_anchors_apply_leads_and_saturate_zero`: keyword at `frame 100` gets `visual_lead_frame = 97` (`-3f`) and `audio_prelap_frame = 96` (`floor/round(-3.5f)`); keyword at `frame 1` saturates at `0`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v`
Expected: FAIL with `ModuleNotFoundError` / missing functions.

- [ ] **Step 3: Implement `studio/pipeline/voice_align.py`**

Support `--words-json <path>` (normalizing `words[]` lists, Whisper `segments[].words[]`, or existing `cues[].words[]`), optional `--aligner-cmd` (spawns external STT tool writing word JSON to a temp path), `--keywords k1,k2`, `--tokens`, `--out-captions`, `--out-anchors`, `--out-qc`. Strip/flag trailing periods on cues per `STORYTELLING_COPYWRITING_AND_MINDSET_PLAYBOOK.md`.

- [ ] **Step 4: Run tests to verify pass**

Run: `python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/pipeline/__init__.py studio/pipeline/voice_align.py studio/pipeline/tests/test_studio_pipeline.py
git commit -m "feat(studio): add zero-dep voice_align QA and fframes-strict captions builder"
```

---

### Task 8: Dual-Track Fault-Routing Critic (`critic_loop.py`)

**Files:**
- Create: `studio/pipeline/critic_loop.py`
- Modify: `studio/pipeline/tests/test_studio_pipeline.py`

**Interfaces:**
- Consumes: `director_ir.json`, `scene_trace.jsonl` (or `verify_craft` findings JSON), `ground_truth_qc.json` (from `analyze_samples.py --gate-mp4`), optional `voice_qc.json`, optional `lint_findings.json`, optional previous `critic_report.json` (for iteration counting & frozen-beat persistence), and optional `--vlm-backend none|cmd`.
- Produces:
  - `class VisionCriticBackend` (abstract interface with `NoopVisionBackend` default + `CommandVisionBackend` opt-in).
  - `evaluate_critic(ir: dict, craft_findings: list[dict], lint_findings: list[dict], ground_truth_qc: dict | None, voice_qc: dict | None, prev_report: dict | None = None, max_iterations: int = 3) -> dict`
  - Output `critic_report.json`:
    - `status`: `"PASS"` | `"REPAIR_REQUIRED"` | `"MAX_ITERATIONS_EXCEEDED"`
    - `iteration`: int
    - `frozen_beats`: list of beat IDs that passed all checks and MUST NOT be modified on next pass
    - `repair_signals`: list of `{beat_id, fault_type, primary_rule, detail, suggested_scope}` where `fault_type` is strictly one of `F_retrieval | F_script | F_layout | F_timing` (single dominant cause per failing beat).

- [ ] **Step 1: Add failing `unittest` cases to `studio/pipeline/tests/test_studio_pipeline.py`**

Test assertions:
1. `test_critic_routes_each_fault_class_deterministically`:
   - `top_band_no_dark_void` -> `F_retrieval`
   - `mckee_value_shift` / `narration_wpm_range` / `tts_breath_plateau` -> `F_script`
   - `no_bbox_collision` / `safe_zone_9x16_compliant` / `max_focal_labels_per_beat` / `no_label_skating` / lint violation -> `F_layout`
   - `camera_smooth_jerk_hold` / `av_sync_best_lag_frames` / `pattern_interrupt_cadence` -> `F_timing`
2. `test_critic_freezes_passing_beats_and_preserves_freeze_across_iterations` (Review Focus #5): beat 1 passes (`frozen: true`), beat 2 fails (`F_layout`); beat 1 stays in `frozen_beats` and receives zero repair signals.
3. `test_critic_halts_at_max_iterations_3` (Review Focus #5): when `prev_report["iteration"] == 3` and failures persist, returns `status == "MAX_ITERATIONS_EXCEEDED"` instead of requesting iteration 4.

- [ ] **Step 2: Run tests to verify they fail**

Run: `python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v`
Expected: FAIL with missing `critic_loop`.

- [ ] **Step 3: Implement `studio/pipeline/critic_loop.py`**

Map every rule from `verify_craft.py`, `lint_anti_slop.py`, `validate_spec.py`, `voice_align.py`, and `analyze_samples.py --gate-mp4` cleanly to one primary fault class (`F_retrieval`, `F_script`, `F_layout`, `F_timing`), associate findings to beat IDs via frame ranges from `director_ir.json`, preserve previously frozen beats, and enforce `max_iterations = 3`.

- [ ] **Step 4: Run tests to verify pass**

Run: `python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/pipeline/critic_loop.py studio/pipeline/tests/test_studio_pipeline.py
git commit -m "feat(studio): implement dual-track fault-routing critic with freeze and iteration guards"
```

---

### Task 9: Parallel DAG Orchestrator (`orchestrator.py`) & `justfile` Recipes

**Files:**
- Create: `studio/pipeline/orchestrator.py`
- Modify: `studio/pipeline/tests/test_studio_pipeline.py`
- Modify: `justfile`

**Interfaces:**
- Consumes: `validate_spec.py`, `voice_align.py`, `fframes-director`, `lint_anti_slop.py`, `verify_craft.py`, `analyze_samples.py`, `critic_loop.py`.
- Produces:
  - `run_pipeline(target_dir: Path, spec_path: Path, out_dir: Path, *, mode: str = "episode"|"example", example_name: str | None = None, words_json: Path | None = None, mp4_path: Path | None = None, allow_no_audio: bool = False, dry_run: bool = False) -> dict`
  - Uses `ThreadPoolExecutor` to run Stage 1 (`validate_spec` || `voice_align` when `words_json` present) and Stage 4 (`lint_anti_slop` || `verify_craft` || `analyze_samples --gate-mp4` when `mp4_path` present) in parallel.
  - Passes `FFRAMES_TRACE_OUT=<out_dir>/scene_trace.jsonl` (and `GEOVERUM_AUDIT_TRACE` for example compatibility) in subprocess `env` instead of invoking a nonexistent `--trace` CLI flag on `fframes::cli`.
  - Adds `justfile` recipes: `validate-spec`, `director-validate`, `gate`, `studio-test`, and appends `cargo test -p fframes-director {{ARGS}}` to `[macos]`/`[linux]`/`[windows]` `test`.

- [ ] **Step 1: Add failing DAG planning & dry-run tests in `studio/pipeline/tests/test_studio_pipeline.py`**

Verify:
1. `build_dag_plan(...)` schedules `validate_spec` and `voice_align` in parallel Stage 1, `fframes-director validate` in Stage 2, trace/render in Stage 3 (with `FFRAMES_TRACE_OUT` env var, never `--trace` CLI flag), `lint` + `verify_craft` + `analyze_samples --gate-mp4` in parallel Stage 4, and `critic_loop` in Stage 5.
2. Dry-run executes cleanly on a fixture spec and writes a valid `pipeline_summary.json`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v`
Expected: FAIL.

- [ ] **Step 3: Implement `studio/pipeline/orchestrator.py` and update `justfile`**

Keep `orchestrator.py` stdlib-only (`concurrent.futures.ThreadPoolExecutor`, `subprocess`, `argparse`). In `justfile`, keep all existing macOS Metal/VideoToolbox split commands intact and add `validate-spec`, `director-validate`, `gate`, and `studio-test`.

- [ ] **Step 4: Run tests to verify pass**

Run: `python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/pipeline/orchestrator.py studio/pipeline/tests/test_studio_pipeline.py justfile
git commit -m "feat(studio): add parallel DAG orchestrator and workspace studio recipes"
```

---

### Task 10: Real End-to-End Pilot Verification on `visual_audit` & Cross-Language `CaptionTrack::parse` Parity

**Files:**
- Create: `studio/pipeline/tests/fixtures/visual_audit_spec.json`
- Modify: `brands/geoverum/kit/examples/visual_audit/main.rs:1038-1067`
- Modify: `studio/fframes-director/src/runtime.rs` (or integration test in `studio/fframes-director/tests/e2e_parity.rs`)

**Interfaces:**
- Consumes: All Phase 1 & Phase 2 modules + existing `brands/geoverum/kit/examples/visual_audit`.
- Produces:
  - `visual_audit_spec.json`: valid Geoverum v2 episode spec matching `visual_audit`'s 5 acts (300 frames / 10s @ 30 FPS) with non-trivial McKee `value_shift` per act and `beats[]` array.
  - `visual_audit/main.rs` accepts `FFRAMES_TRACE_OUT` (falling back to `GEOVERUM_AUDIT_TRACE`) to emit `scene_trace.jsonl` cleanly without touching core `fframes`.
  - Integration test confirming `voice_align.py` generated `captions.json` parses cleanly via `fframes::captions::CaptionTrack::parse` (Review Focus #4).

- [ ] **Step 1: Create `studio/pipeline/tests/fixtures/visual_audit_spec.json` and update `visual_audit/main.rs` env var support**

In `brands/geoverum/kit/examples/visual_audit/main.rs`, read `std::env::var("FFRAMES_TRACE_OUT").or_else(|_| std::env::var("GEOVERUM_AUDIT_TRACE"))`. Verify `visual_audit`'s emitted trace passes the newly tightened `verify_craft.py` (reconciling `visual_audit` trace coordinates/regimes if any synthetic trace bbox violates the L004 organic safe zone).

- [ ] **Step 2: Add cross-language caption schema parity test (`voice_align.py` -> `fframes::captions::CaptionTrack::parse`)**

In `brands/geoverum/kit/src/lib.rs` (or a `#[test]` in `studio/pipeline/tests/test_studio_pipeline.py` that invokes a small Rust test or validates a fixture generated by `voice_align.py` with `fframes::captions::CaptionTrack::parse`), verify a `captions.json` produced by `voice_align.py` deserializes cleanly via `fframes::captions::CaptionTrack::parse` with exact cue/word count and timestamps.

- [ ] **Step 3: Run full end-to-end verification suite (direct `cargo` + `python3` commands — zero `just` dependency)**

Run:
```bash
# 1. macOS Metal-isolated workspace compile & tests
cargo check --workspace --exclude fframes_native_player --exclude fframes_skia_renderer --features fframes/videotoolbox
cargo check -p fframes_skia_renderer --features metal,fframes/videotoolbox
cargo check -p fframes_native_player --no-default-features --features metal,audio,fframes/videotoolbox
cargo test -p webvtt-parser
cargo test -p fframes --features videotoolbox --lib
cargo test -p fframes_test_utils --no-default-features
cargo test -p fframes-geoverum-kit --lib
cargo test -p fframes-director

# 2. Brand validators & self-tests
python3 brands/geoverum/analysis/validate_spec.py --self-test
python3 brands/geoverum/analysis/validate_spec.py studio/pipeline/tests/fixtures/visual_audit_spec.json
python3 brands/geoverum/analysis/verify_craft.py --self-test
python3 brands/geoverum/analysis/lint_anti_slop.py --self-test
python3 brands/geoverum/analysis/analyze_samples.py --self-test

# 3. Studio pipeline unittest suite
python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v

# 4. Real visual_audit trace + strip + draft render + end-to-end gate
FFRAMES_TRACE_OUT=/tmp/visual_audit_trace.jsonl \
  cargo run --release -p fframes-geoverum-kit --example visual_audit --features showcase,three_d -- \
  strip -n 10 -o /tmp/visual_audit_strip.png
python3 brands/geoverum/analysis/verify_craft.py \
  --trace /tmp/visual_audit_trace.jsonl \
  --spec studio/pipeline/tests/fixtures/visual_audit_spec.json
```
Expected: Every command exits `0`, zero warnings, `verify_craft.py` prints `"status": "PASS"`, and `/tmp/visual_audit_strip.png` renders cleanly with zero visual regressions.

- [ ] **Step 4: Inspect `/tmp/visual_audit_strip.png` directly and verify `git diff` hygiene**

Visually inspect `/tmp/visual_audit_strip.png` via `read_file` and inspect `git diff --stat` to confirm zero edits to core `fframes*` crates, zero chat markers, and zero stray temporary files inside the repo.

- [ ] **Step 5: Commit**

```bash
git add studio/pipeline/tests/fixtures/visual_audit_spec.json brands/geoverum/kit/examples/visual_audit/main.rs
git commit -m "test(studio): verify end-to-end directing, alignment, and craft gate on visual_audit"
```
