# Editorial Grammar, Story Blueprints & Director IR

Use this reference when designing multi-act videos, documentaries, explainers, or narrative
shorts with `studio/fframes-director` and `studio/fframes-studio-kit`.

## 1. Pre-Production Blueprint (`studio_blueprint.schema.json`)

Author a brand-neutral `studio_blueprint.json` validated against
`studio/schemas/studio_blueprint.schema.json` before writing Rust scene code. Required sections:

- `creative_brief`: `premise`, `audience`, `platform`, `duration_s`, `aspect_ratio`, `tone`.
- `story_structure`: ordered `acts` with Robert McKee value shifts (`story_value`,
  `start_charge` != `end_charge`, `turning_point_s`, `information_gap`) and explicit causal
  links (`Therefore` / `But`, avoiding disconnected `"and then"` sequences).
- `shot_list`: per-beat `shot_size` (`ECU`..`EWS`), `camera_angle`, `camera_regime`,
  `edit_grammar` (`cut_kind`, `axis_side`, `camera_angle_delta_deg`, `murch_primary_priority`),
  and optional `pattern_interrupt_kind`.
- `color_script`: hex palette progression across acts (`color_script_palette`).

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
- **30-degree / jump-cut guard:** consecutive `HardCut` beats with identical `shot_size` and
  `< 30°` camera angle change trigger `AccidentalJumpCut` unless explicitly marked
  `CutKind::JumpCutIntentional`.
- **Pattern-interrupt pacing:** consecutive non-`"none"` pattern interrupts respect both a
  maximum staleness interval and `min_interval_s` (`PatternInterruptHyperactive` prevents
  hyperactive beat spam).

## 3. Walter Murch's Rule of Six & Cut Types

Prioritize cuts in order: **Emotion (51%) > Story (23%) > Rhythm (10%) > Eye-trace (7%) >
2D plane of screen (5%) > 3D space of action (4%)**.

- `CutKind::{HardCut, JCut, LCut, MatchCut, ActionCut, Dissolve, Wipe, SmashCut, JumpCutIntentional}`.
- **J-cut / L-cut:** use `audio_prelap_f` (negative frames) so the incoming voice or whoosh
  leads the picture cut by 3–6 frames; keep outgoing ambience trailing briefly on L-cuts.
- **Spatial & motion transitions (`fframes_studio_kit::transitions`):**
  `cross_dissolve_opacities`, `dip_to_black_opacity`, `parallax_slide_offsets`,
  `push_through_scale_opacity`, `mask_reveal_progress`, and `luma_wipe_alpha`.

## 4. Camera, Motion Physics & Layout Primitives

- **Camera (`fframes_studio_kit::camera`):** `ShotSize`, `CameraAngle`,
  `focal_length_to_vfov_deg(mm, sensor_h)`, `dolly_zoom_fov_deg`, `perlin_handheld_drift`,
  and `render_composition_guides` (rule of thirds / golden spiral debug overlay).
- **Motion (`fframes_studio_kit::motion`):** calibrated spring presets (`SPRING_CRITICAL`,
  `SPRING_EDITORIAL`, `SPRING_HERO`), `stagger_progress`, `posterize_frame` (e.g. 12 fps on 2s),
  `BezierCubic2D` + `morph_cubic_chains`, and `stroke_draw_on_attrs`.
- **Data & Cartography (`fframes_studio_kit::cartography`):** `douglas_peucker_simplify` for
  vector LOD and `DataAxis::zero_based` to prevent misleading truncated bar/area charts.
