# Editorial Grammar, Story Blueprints & Director IR

Use this reference when designing multi-act videos, documentaries, explainers, or narrative
shorts with `studio/fframes-director` and `studio/fframes-studio-kit`.

## 1. Pre-Production Blueprint (`studio_blueprint.schema.json`)

Author a brand-neutral `studio_blueprint.json` validated against
`studio/schemas/studio_blueprint.schema.json` before writing Rust scene code. Required sections:

- Header & canvas: `episode_id`, `title`, `brand`, `fps`, `width`, `height`.
- `styleframes` (3–5 key visual anchors referencing valid `act_id`s), `color_script` (`>= 1`
  band with `act_id`, `palette`, `primary_hex`, `accent_hex`), and `motion_language`
  (`entrance_ease`, `exit_ease`, `spring_damping_ratio`, `camera_rules`).
- `av_script`: two-column `[{beat_id, audio, visual}]` referencing valid `beats[].id`s.
- `acts`: ordered acts (`start_s`, `end_s`, `world`, `transition_out`) with Robert McKee
  `value_shift` (`story_value`, `start_charge != end_charge`, `turning_point_s`, `information_gap`)
  and optional `causality` (`CausalityLink::{Setup, But, Therefore, Payoff}`).
- `beats`: per-beat `camera_regime`, `pattern_interrupt_kind`, `visual_anticipation_lead_f`,
  `audio_prelap_f`, `focal_labels_max`, and optional `edit_grammar` (`cut_in`, `audio_postlap_f`,
  `shot_size` in `ShotSize::{Ews, Ws, Ms, Cu, Ecu, Insert}`, `camera_angle_deg`, `axis_side`,
  `axis_cross_motivated`, `eye_trace_xy`, `hold_breath_f`, `energy`).

Compile a blueprint into validated `DirectorTimeline` IR (`studio/schemas/director_ir.schema.json`):

```bash
cargo run --quiet -p fframes-director -- from-spec docs/studio_blueprint.json --out output/director_ir.json
cargo run --quiet -p fframes-director -- validate output/director_ir.json
```

Or via `just from-spec <episode>`.

## 2. Editorial Grammar & Continuity Rules

`fframes-director::CompiledTimeline::from_timeline` and `from_timeline_with_limits` enforce
structural and editorial invariants before rendering:

- **Temporal & ID integrity:** non-empty beats, unique act/beat IDs, contiguous gapless acts,
  beats strictly within their owning act, and turning points inside act bounds.
- **McKee value shifts:** every act must turn polarity (`start_charge != end_charge`) with a
  non-empty `information_gap`.
- **180-degree axis rule:** adjacent shots inside the same world cannot flip `axis_side`
  (`Left` <-> `Right`) unless motivated by a neutral cut or explicit transition
  (`UnmotivatedAxisCrossing`).
- **30-degree / jump-cut guard:** consecutive beats with identical `shot_size` and
  `< 30°` wrapped camera angle change trigger `AccidentalJumpCut` unless `cut_in` is explicitly
  `CutKind::{JumpIntentional, Cutaway, CrossCut}`.
- **Pattern-interrupt pacing:** consecutive non-`"none"` pattern interrupts respect both a
  maximum staleness interval and `min_interval_s` (`PatternInterruptHyperactive` prevents
  hyperactive beat spam).

## 3. Walter Murch's Rule of Six & Cut Types

Prioritize cuts in order: **Emotion (51%) > Story (23%) > Rhythm (10%) > Eye-trace (7%) >
2D plane of screen (5%) > 3D space of action (4%)**.

- `CutKind::{Hard, Smash, GraphicMatch, MotionMatch, AudioBridge, ConceptualMatch, JumpIntentional, Cutaway, CrossCut, Invisible}`.
- **J-cut / L-cut:** use `audio_prelap_f` (negative frames) so the incoming voice or whoosh
  leads the picture cut by 3–6 frames; set `edit_grammar.audio_postlap_f` for L-cut tails.
- **Spatial & motion transitions (`fframes_studio_kit::transitions`):**
  `cross_dissolve_opacities`, `dip_to_black_opacity`, `parallax_slide_offsets`,
  `push_through_scale_opacity`, `mask_reveal_clip`, and `luma_wipe_mask`.

## 4. Camera, Motion Physics & Layout Primitives

- **Camera (`fframes_studio_kit::camera`):** `ShotSize`, `CameraAngle`,
  `focal_length_to_vfov_deg(mm, sensor_h)`, `dolly_zoom_fov_deg`, `perlin_handheld_drift`,
  and `render_composition_guides` (rule of thirds / golden spiral debug overlay).
- **Motion (`fframes_studio_kit::motion`):** calibrated spring presets (`SPRING_CRITICAL`,
  `SPRING_EDITORIAL`, `SPRING_HERO`), `stagger_progress`, `posterize_frame` (e.g. 12 fps on 2s),
  `BezierCubic2D` + `morph_cubic_chains`, and `stroke_draw_on_attrs`.
- **Data & Cartography (`fframes_studio_kit::cartography`):** `douglas_peucker_simplify` for
  vector LOD and `DataAxis::zero_based` to prevent misleading truncated bar/area charts.
