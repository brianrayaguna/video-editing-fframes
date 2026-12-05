# Geoverum End-to-End AI Concept-to-Render Production Pipeline

Deterministic **7-stage workflow** for generating an original, studio-grade Geoverum episode from a raw topic prompt—translating Geoverum's visual, motion, camera, and audio standards into repeatable execution.

---

## Stage 1 — Paradox & Angle Extraction (Anti-Encyclopedia Gate)
Given any geographic/historical topic:
1. List the **3 lazy assumptions** a viewer holds (`"Everest is closest to space"`, `"Gibraltar is narrow so a bridge is trivial"`, `"All Indonesian islands share one timezone"`).
2. Pick the **single sharpest factual contradiction** and verify all real coordinates, dates, distances, and elevation numbers against primary sources before writing a single line of copy.
3. Select **1–2 bespoke human-scale analogies** (e.g., *London-to-Baghdad*, *5× France*, *75m vs 945m*)—never raw Wikipedia numbers alone.

---

## Stage 2 — Psychological Narrative Spine & 6-Axis Uniqueness Spec
Write the episode specification conforming to `brands/geoverum/schemas/episode_spec.schema.json`:
1. Fill `uniqueness_signature` across all 6 axes (Archetype, Biome Grade, Subtitle Band, Hero Type Mood, 2–4 Signature Mechanics, Human-Scale Analogies, Climax Payoff).
2. Fill `psychology_architecture`:
   - `curiosity_gap_hook_0_4s`: exact visual + verbal contradiction in frames `1–120`.
   - `open_loops`: 2–3 nested questions spanning Act I → Act II → Climax.
   - `pattern_interrupt_target_s`: `~1.935s` (`1.40–2.49s`, first hook hit `~0.53s`) via color-world shifts, camera swooshes, optical DoF wipes, and modality switches.
   - `creative_operators`: choose 2–3 from `literal_visual_pun`, `scale_transplant`, `dimensional_cutaway`, `projection_flip`, `humanized_micro_scene`, `surreal_tactile_object_on_map`, `kinetic_verdict_stinger`.

---

## Stage 3 — 192 WPM Rhythm Copywriting & 3-Word Caption Slicing
1. Draft the spoken script at **`180–215 WPM`** (`~185–220 words` for a 60s short; `~250–310 words` for an 85–95s short).
2. Slice into **2–5 word caption phrases** (`~3.0 words` / `1.0s` median dwell), breaking strictly on natural spoken clauses with zero trailing periods.
3. Interleave short 1–3 word reversal punches (`"or maybe not"`, `"but that's wrong"`, `"Look"`, `"Just kidding"`) every `8–15s`.
4. Design the closing line as a **conceptual exclamation mark** (zero `"like and subscribe"` CTA).

---

## Stage 4 — Modality Assignment & Color/Typography Storyboard
Walk beat-by-beat through the script (`1.5–2.5s` per visual beat):
1. Assign **Visual Modality** from `THREE_D_ASSETS_AND_VISUAL_GRAMMAR_PLAYBOOK.md` (3D Satellite Map / Abyss Spotlight, 3D Globe, 3D Oblique Mountain, 2D Cross-Section Cutaway via `17f` horizon pitch, Cobalt Blueprint Fact-Sheet / Ranking Plane, Authentic Scientific UI / Reality Letterbox, or Tactile Prop / 2D Sitcom Diorama).
2. Assign **Color World & Semantic Pair** (13 visual worlds: daylight satellite, Abyss Spotlight `#040d14`, cobalt blueprint `#0858a8`, 6-region choropleth, sculpted parchment + Fog-of-War, framed espresso storybook, 35mm film gate, NOAA thermal / scorched inferno, blood-crimson landlocked slam, or molten conflict frontline).
3. Assign **Typography Plane & Treatment**:
   - `MapSurface3D` / `TonalInFill` for country/ridge/ocean names (`4–6f` white activation flash before regional color settle)
   - `AnchoredCallout` (`HighlighterTape` `13f`, `rx=0` color-matched region tape, `BentLeader45` `5f`, or `Instrument Serif` italic annotations)
   - `ScreenHero` (`ZSlam`, `DualGlow`, `StateColorMorph`, `RubberStamp7f`, `StrikethroughSwap`, `CharPop`) for monumental stats (`2.0×–4.34×` subtitle height)
   - Era-matched archival chapters (`#ffffff` + `#ffe680` over darkened sculpted parchment, or `>=10:1` `#4a321f` espresso serif on framed `#efe1c6` storybook pages, or 35mm film gate for 19th–20th c. crises).
4. Retrieve matching 6-frame visual exemplars from the 34-exemplar bank via `python3 brands/geoverum/exemplars/retrieve_exemplars.py <keywords>`.

---

## Stage 5 — 30 FPS Choreography & Smooth Camera Baking
1. Map every visual cue **`-2` to `-4 frames` ahead** of its spoken keyword timestamp (`VISUAL_ANTICIPATION_LEAD_FRAMES = -3.0`).
2. Schedule motivated exits (`ScaleCollapse5f` `5f` prior to swooshes, `ReverseZSlam8f`, `CameraFlythrough15f`, or `PanOff`).
3. Author camera beats via `compile_camera_beats` or `Drone3dRig` with `PacingUrgency` (`Contemplative`, `Gliding`, `Narrative`, `Urgent`, `WhipCut`), then bake once via `Drone3dRig::precompute(total_frames)` into `BakedCameraPath` (`hold jerk <= 0.05 px/f²`).

---

## Stage 6 — Audio, Music Ducking & `-3.5f` Pre-Lap Cue Sheet
1. Mix narration centered at `-17.0` to `-16.5 LUFS` (`80 Hz` high-pass).
2. Duck music bed `120–300 Hz` body by **`-18` to `-22 dB`** (`-20.0 dB` target) beneath active voice, opening brief `0.25–0.5s` gaps/swells on twist pivots.
3. Place `mid_whoosh` transition cues **`-3 to -4 frames` (`-117 ms`) ahead** of visual swoosh/wipe peaks; lock `sub_impact` hits at `0f`/`-1f` on Z-Slam contact; keep transient density at **`~2.55 hits/sec`** across all 3 spectral classes (`<= -1.5 dBFS` True Peak, `-18.6 LUFS` integrated).

---

## Stage 7 — Automated Craft, Anti-Slop & Visual QC Gates
Before final 1080×1920 render:
1. Build the episode binary (`cargo build --release --manifest-path productions/<episode>/Cargo.toml --target-dir target`) and run core `fframes` CLI verification (`./target/release/<episode> <cmd>`):
   - `timeline` (verify scene names, durations, and audio tracks)
   - `inspect --fail-on warning --every 0.25s` and `inspect --pops` (zero missing fonts/media, zero clipped text, zero single-frame pops)
   - `audio analyze --waveform productions/<episode>/output/preview/audio_qc.png` (confirm `-18.6 LUFS` target and `<= -1.5 dBFS` True Peak)
   - `strip -n 12 --width 420 -o productions/<episode>/output/preview/strip.png` & `preview` (real-time GPU window review)
2. Run `python3 brands/geoverum/analysis/lint_anti_slop.py productions/<episode>` → **0 violations**.
3. Export deterministic `scene_trace.jsonl` via `FFRAMES_TRACE_OUT=productions/<episode>/output/scene_trace.jsonl ./target/release/<episode> inspect --fail-on warning --every 0.25s` and run `python3 brands/geoverum/analysis/verify_craft.py --trace productions/<episode>/output/scene_trace.jsonl --spec productions/<episode>/docs/episode_spec.json --preview-dir productions/<episode>/output/preview/frames` → **PASS** (zero label skating, zero safe-zone leaks, zero bbox collisions, `hold_jerk <= 0.35 px/f²`, `>= 4` visual mechanics, top band luma `>= 36`).
4. Inspect compact contact-sheet PNGs (`strip.png`, `--width 420`) directly and open full-resolution `1080×1920` frames selectively for problem timestamps to confirm optical hierarchy, color harmony, and zero visual glitches.
