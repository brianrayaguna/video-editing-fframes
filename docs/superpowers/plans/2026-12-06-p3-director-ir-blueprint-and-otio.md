# P3: Director IR v2, Brand-Neutral Blueprints, Editing Grammar & Full OTIO Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Harden `studio/fframes-director` into a complete brand-neutral pre-production & editorial IR compiler supporting Walter Murch / continuity grammar, all missing IR invariants, brand-neutral studio blueprints (AV script, color script, motion spec, shot list), and full DaVinci Resolve OTIO `Transition.1` + audio stem offset export.

**Architecture:** All new fields on `SpineAct` and `EditorialBeat` use `#[serde(default, skip_serializing_if = "Option::is_none")]` so existing `director_ir.json` fixtures remain 100% backward compatible. Standalone Draft 2020-12 JSON Schemas live under `studio/schemas/` and `fframes-director` gains a `from-spec` compiler subcommand converting brand-neutral blueprints directly into validated `DirectorTimeline` JSON.

**Tech Stack:** Rust 2024 (`studio/fframes-director`: `serde`, `serde_json`, `thiserror`), JSON Schema Draft 2020-12, OpenTimelineIO v0.18 JSON.

**Spec:** `docs/research/2026-12-06-studio-architecture-18-domains.md` (Domains 1, 2, 3, 4).

## Global Constraints

- Zero edits to core `fframes*` crates.
- Zero external heavy dependencies added to `studio/fframes-director/Cargo.toml` (keep `serde`, `serde_json`, `thiserror` only).
- 100% backward compatibility with existing `director_ir.json` emitted by `brands/geoverum/analysis/validate_spec.py --emit-ir` and `studio/pipeline/tests/fixtures/visual_audit_spec.json`.
- OTIO `Transition.1` emission strictly obeys DaVinci Resolve rules: `"SMPTE_Dissolve"`, matching timeline `rate`, never placed at track ends or adjacent to another transition, and clamped to adjacent clip handles.

## Review Focus

- **Backward compatibility of legacy IR JSON:** Deserializing a v1 `DirectorTimeline` JSON (without `edit_grammar`, `energy`, `color_script`, or `causality`) must succeed with `None` defaults and pass validation.
- **Boundary-adjacent beats & turning points:** A beat whose `start` equals its act's `start` and `end_exclusive` equals its act's `end_exclusive` must be accepted; a beat spilling even 1 frame outside its referenced `act_id` must emit `BeatOutsideAct`.
- **Duplicate IDs across acts or beats:** Two acts or two beats sharing an `id` must emit `DuplicateActId` / `DuplicateBeatId` instead of silently shadowing in lookups or OTIO markers.
- **Short clips adjacent to `SMPTE_Dissolve` transitions:** If an act/beat clip is shorter than the requested transition `in_offset` or `out_offset`, OTIO export must reject or clamp cleanly rather than emitting invalid Resolve handle geometry.
- **Invalid `--audio-stem-offset` / `--audio-stem-frames` CLI flags:** Negative or non-numeric CLI values or referencing an undeclared stem name must exit non-zero with a clear diagnostic message on `stderr`.

---

## File Structure

- Create: `studio/schemas/director_ir.schema.json` — Draft 2020-12 JSON Schema for `DirectorTimeline` v2.
- Create: `studio/schemas/studio_blueprint.schema.json` — Brand-neutral pre-production blueprint schema (AV two-column script, beat sheet, styleframes, color script, motion language spec, asset manifest & shot list).
- Modify: `studio/fframes-director/src/ir.rs` — Add optional `EditGrammar`, `CutKind`, `ShotSize`, `AxisSide`, `CausalityLink`, `ColorScriptBand`, plus missing invariants (`min_interval_s` hyperactivity check, duplicate act/beat IDs, beat-within-act bounds, `turning_point_s` within act, 180° unmotivated axis-crossing warning/error, 30° jump-cut guard).
- Modify: `studio/fframes-director/src/runtime.rs` — Add `CompiledTimeline::from_timeline_with_limits` and `compile_with_limits`.
- Modify: `studio/fframes-director/src/otio.rs` — Emit `OtioTrackItem::Transition` (`SMPTE_Dissolve`) between adjacent clips when `emit_transitions` is enabled and `transition_out` is `"cross_dissolve"`/`"dissolve"`, respecting handle limits.
- Modify: `studio/fframes-director/src/bin/fframes-director.rs` — Add `from-spec <blueprint.json> --out <director_ir.json>` subcommand and expose `--audio-stem-start <name>=<frame>`, `--audio-stem-duration <name>=<frames>`, `--audio-stem-disabled <name>`, and `--emit-transitions` on `export-otio`.
- Create: `studio/fframes-director/src/blueprint.rs` — Brand-neutral blueprint deserialization and compiler into `DirectorTimeline`.

---

### Task 1: Harden `DirectorTimeline` IR Invariants & Add Editorial Grammar Metadata

**Files:**
- Modify: `studio/fframes-director/src/ir.rs`
- Modify: `studio/fframes-director/src/runtime.rs`

**Interfaces:**
- Consumes: `RationalTime`, `TimeRange` from `rational_time.rs`.
- Produces:
  - `CutKind::{Hard, Smash, GraphicMatch, MotionMatch, AudioBridge, ConceptualMatch, JumpIntentional, Cutaway, CrossCut, Invisible}`
  - `ShotSize::{Ews, Ws, Ms, Cu, Ecu, Insert}`
  - `AxisSide::{Left, Right, Neutral}`
  - `EditGrammar { cut_in: Option<CutKind>, audio_postlap_f: i32, shot_size: Option<ShotSize>, camera_angle_deg: Option<f32>, axis_side: Option<AxisSide>, axis_cross_motivated: bool, eye_trace_xy: Option<(f32, f32)>, hold_breath_f: u32, energy: Option<f32> }`
  - `CausalityLink::{But, Therefore, Setup, Payoff}`
  - New `IrValidationError` variants: `DuplicateActId`, `DuplicateBeatId`, `BeatOutsideAct`, `TurningPointOutOfAct`, `PatternInterruptHyperactive`, `UnmotivatedAxisCrossing`, `AccidentalJumpCut`, `EmptyBeats` (opt-in via `CadenceLimits::require_beats`)
  - `CompiledTimeline::from_timeline_with_limits(timeline: &DirectorTimeline, limits: CadenceLimits) -> Result<Self, Vec<IrValidationError>>`

- [ ] **Step 1: Write failing unit tests in `studio/fframes-director/src/ir.rs` and `runtime.rs`**

```rust
#[test]
fn enforces_min_interval_duplicate_ids_beat_bounds_and_axis_rules() {
    // 1. Duplicate act/beat IDs -> DuplicateActId / DuplicateBeatId
    // 2. Beat end > act end -> BeatOutsideAct
    // 3. turning_point_s outside act [start_s, end_s] -> TurningPointOutOfAct
    // 4. Two non-"none" interrupts 0.4s apart (< min_interval_s 1.2s) -> PatternInterruptHyperactive
    // 5. Same-world consecutive beats flipping AxisSide::Left -> AxisSide::Right with axis_cross_motivated=false -> UnmotivatedAxisCrossing
    // 6. Same-world consecutive beats with |angle_a - angle_b| < 30.0 deg and cut_in != JumpIntentional -> AccidentalJumpCut
}

#[test]
fn v1_ir_json_deserializes_with_default_grammar_and_custom_limits() {
    // Deserialize minimal v1 DirectorTimeline JSON lacking edit_grammar/causality -> succeeds and compiles via from_timeline_with_limits
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-director`
Expected: FAIL.

- [ ] **Step 3: Implement editorial grammar types, invariants, and `from_timeline_with_limits`**

Add optional `#[serde(default, skip_serializing_if = "Option::is_none")]` fields `causality: Option<CausalityLink>` and `color_script_palette: Option<String>` to `SpineAct`, and `edit_grammar: Option<EditGrammar>` to `EditorialBeat`. Enforce `min_interval_s` in `validate_with_limits` (skipping when `min_interval_s <= 0.0`). Check `DuplicateActId`, `DuplicateBeatId`, `BeatOutsideAct`, `TurningPointOutOfAct`, `UnmotivatedAxisCrossing`, and `AccidentalJumpCut` when `edit_grammar` fields are populated.

- [ ] **Step 4: Run tests including existing pipeline integration fixtures**

Run: `cargo test -p fframes-director && python3 -m unittest studio/pipeline/tests/test_studio_pipeline.py -v`
Expected: PASS (0 regressions on `visual_audit_spec.json`).

- [ ] **Step 5: Commit**

```bash
git add studio/fframes-director
git commit -m "feat(director): enforce full IR invariants and add editorial grammar metadata"
```

---

### Task 2: Brand-Neutral Pre-Production Blueprint Schema & `fframes-director from-spec` Compiler

**Files:**
- Create: `studio/schemas/director_ir.schema.json`
- Create: `studio/schemas/studio_blueprint.schema.json`
- Create: `studio/fframes-director/src/blueprint.rs`
- Modify: `studio/fframes-director/src/lib.rs`
- Modify: `studio/fframes-director/src/bin/fframes-director.rs`

**Interfaces:**
- Consumes: `DirectorTimeline`, `SpineAct`, `EditorialBeat`, `EditGrammar` from Task 1.
- Produces:
  - `StudioBlueprint` (AV two-column script entries, styleframes `3..=5`, color script per act, motion language spec, asset manifest & shot list, acts/beats)
  - `compile_blueprint_to_ir(blueprint: &StudioBlueprint) -> Result<DirectorTimeline, BlueprintError>`
  - CLI subcommand: `fframes-director from-spec <blueprint.json> --out <director_ir.json> [--validate]`

- [ ] **Step 1: Write failing tests in `studio/fframes-director/src/blueprint.rs`**

```rust
#[test]
fn blueprint_compiles_av_script_color_script_and_beats_to_valid_ir() {
    // Parse a brand-neutral StudioBlueprint JSON with 2 acts, 3 styleframes, color_script, motion_language, asset_manifest, and 4 beats
    // Assert compile_blueprint_to_ir returns Ok(ir) and ir.validate().is_ok()
    // Assert blueprint with <3 styleframes or missing AV audio/visual columns fails with BlueprintError
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-director`
Expected: FAIL.

- [ ] **Step 3: Create `studio/schemas/{director_ir,studio_blueprint}.schema.json`, implement `blueprint.rs`, and wire `from-spec` CLI**

Author Draft 2020-12 JSON schemas matching Rust `serde` serialization verbatim. Implement `compile_blueprint_to_ir` converting second-based or frame-based act/beat spans into exact `RationalTime` frames at `blueprint.fps` with contiguous act boundaries.

- [ ] **Step 4: Run test to verify pass**

Run: `cargo test -p fframes-director`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/schemas studio/fframes-director
git commit -m "feat(director): add brand-neutral blueprint schemas and from-spec IR compiler"
```

---

### Task 3: Full OTIO `Transition.1` (`SMPTE_Dissolve`) & Audio Stem Timing CLI in `export-otio`

**Files:**
- Modify: `studio/fframes-director/src/otio.rs`
- Modify: `studio/fframes-director/src/bin/fframes-director.rs`

**Interfaces:**
- Consumes: `CompiledTimeline`, `DirectorTimeline`, `OtioExportConfig`, `AudioStemSpec`.
- Produces:
  - `OtioExportConfig::emit_transitions: bool` and `default_dissolve_frames: i64` (default `12`, split `6`/`6` `in_offset`/`out_offset`)
  - Emits `OtioTrackItem::Transition` (`OTIO_SCHEMA: "Transition.1"`, `transition_type: "SMPTE_Dissolve"`) between consecutive clips when outgoing act/beat `transition_out` matches `"cross_dissolve"` / `"dissolve"` and both adjacent clips have `duration_frames >= in_offset + out_offset` (or clamps symmetrically to `min(clip_a, clip_b) / 2` when shorter, skipping if `< 2` frames).
  - CLI flags on `export-otio`: `--emit-transitions`, `--dissolve-frames <n>`, `--audio-stem-start <name>=<frame>`, `--audio-stem-duration <name>=<frames>`, `--audio-stem-disabled <name>`.

- [ ] **Step 1: Write failing tests in `studio/fframes-director/src/otio.rs`**

```rust
#[test]
fn otio_emits_resolve_compatible_smpte_dissolve_and_audio_stem_offsets() {
    // 2 acts with act 1 transition_out = "cross_dissolve", emit_transitions = true, dissolve = 12f
    // Assert V1 children sequence is [Clip, Transition(SMPTE_Dissolve, in=6, out=6), Clip]
    // Assert no Transition appears at index 0 or last index, and adjacent short clip (4f) clamps to in=2, out=2
    // Assert audio stem with start_frame=30, duration_frames=60, enabled=false sets enabled=false and leading Gap(30)
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p fframes-director otio`
Expected: FAIL.

- [ ] **Step 3: Implement `Transition.1` emission in `otio.rs` and CLI flags in `bin/fframes-director.rs`**

Ensure `build_video_track` validates that transitions only sit between two `Clip` items (never adjacent to `Gap` or another `Transition`), uses timeline `fps` as `RationalTime.rate`, and updates CLI parsing with clear stderr errors on malformed `<name>=<int>` flags or unknown stem names.

- [ ] **Step 4: Run Rust + Python Resolve handoff tests**

Run: `cargo test -p fframes-director && python3 -m unittest studio/pipeline/tests/test_resolve_handoff.py -v`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add studio/fframes-director
git commit -m "feat(director): emit OTIO SMPTE_Dissolve transitions and expose audio stem CLI offsets"
```
