# Editorial Grammar, Episode Blueprints & Director IR

Use this reference when designing multi-act **Episodes**, documentaries, explainers, or narrative
shorts with `studio/fframes-director`, `studio/pipeline/visual_ledger.py`, and
`studio/fframes-studio-kit`.

## 1. Episode Blueprint (`episode_blueprint.schema.json`)

Author an **Episode Blueprint** (`docs/episode_blueprint.json`) validated against
`studio/schemas/episode_blueprint.schema.json` before writing Rust scene code. The **Episode Blueprint** owns
100% of an **Episode**'s topic-driven art direction.

Required sections:

- Header & canvas: `episode_id`, `title`, `fps`, `width`, `height`, plus optional `brand`
  (omitted or `null` resolves to `"studio-default"` for unbranded **Episodes**).
- `styleframes` (3–5 key visual anchors referencing valid `act_id`s), `color_script` (`>= 1`
  band with `act_id`, `palette`, `primary_hex`, `accent_hex`), and `motion_language`
  (`entrance_ease`, `exit_ease`, `spring_damping_ratio`, `camera_rules`).
- `av_script`: two-column `[{beat_id, audio, visual}]` referencing valid `beats[].id`s.
- `acts`: ordered acts (`start_s`, `end_s`, `world`, `transition_out`) with Robert McKee
  `value_shift` (`story_value`, `start_charge != end_charge`, `turning_point_s`, `information_gap`)
  and optional `causality` (`CausalityLink::{Setup, But, Therefore, Payoff}`).
- `beats`: per-beat `camera_regime`, `pattern_interrupt_kind`, `visual_anticipation_lead_f`,
  `audio_prelap_f`, `focal_labels_max`, optional `edit_grammar` (`cut_in`, `audio_postlap_f`,
  `shot_size` in `ShotSize::{Ews, Ws, Ms, Cu, Ecu, Insert}`, `camera_angle_deg`, `axis_side`,
  `axis_cross_motivated`, `eye_trace_xy`, `hold_breath_f`, `energy`), and pre-code Beatboard
  fields (`visual_metaphor`, `camera_move`, `typography_role`, `asset_refs`) required whenever
  the active Brand sets `directing.require_beatboard_fields: true` (with standalone hero titles
  capped by `directing.max_hero_title_beats`).

Optional **Visual Ledger** variety fields (for branded **Episodes**):

- `visual_signature`: `{dominant_hex, accent_hex, palette_family, visual_treatment, hook_mechanic, pacing_archetype, structural_motif}`.
- `visual_variety_rationale`: non-empty explanation when intentionally echoing a recent **Episode**
  (for example, a multi-part series); downgrades triggered **Visual Ledger** advisories to
  `ACKNOWLEDGED`.

Compile an **Episode Blueprint** into validated `DirectorTimeline` IR
(`studio/schemas/director_ir.schema.json`):

```bash
cargo run --quiet -p fframes-director -- from-spec docs/episode_blueprint.json --out output/director_ir.json
cargo run --quiet -p fframes-director -- validate output/director_ir.json
```

Or via `just from-spec <episode>`.

### Pre-Code Asset Gate, Prop Prep & Post-Render Telemetry Gate

- Store `.geojson`, `captions.json`, and map metadata under `data/` and keep `media/` strictly for
  renderable raster images, audio, and fonts so `MediaDirectory::read_folder` emits zero warnings.
- Generate bespoke 2.5D props on flat `#FF00FF` chroma-key backgrounds, key + despill to RGBA PNGs,
  and validate every declared `asset_manifest` entry before coding scenes (`just asset-gate <episode> <brand>`).
- Verify rendered kinetic continuity (`just telemetry-gate <video.mp4> --brand <brand>` or
  `just analyze-reference --gate-mp4 <video.mp4> --brand <brand>`).

### Pre-Production Visual Ledger Check (`studio/pipeline/visual_ledger.py`)

For branded **Episodes** with `variety.ledger_enabled: true` in `brands/<brand-id>/brand.json`,
check the candidate `episode_blueprint.json` against `brands/<brand-id>/visual_ledger.jsonl`
before rendering:

```bash
python3 studio/pipeline/visual_ledger.py check \
  --blueprint productions/<ep>/docs/episode_blueprint.json \
  --brand <brand-id> \
  --out productions/<ep>/output/visual_ledger_report.json
```

- Computes perceptual Oklab color distance ($\Delta E_{\text{OK}}$) and recency-weighted Gower
  similarity over the **Brand**'s rolling window.
- Strictly non-blocking: always exits `0` on valid inputs with status `PASS`, `ADVISORY`, or
  `ACKNOWLEDGED` (when `visual_variety_rationale` is supplied), and never blocks renders or
  triggers hard critic faults.
- After releasing an **Episode**, append its validated entry
  (`studio/schemas/visual_ledger_entry.schema.json`, duplicate `episode_id` rejected):

```bash
python3 studio/pipeline/visual_ledger.py record \
  --brand <brand-id> \
  --entry-json productions/<ep>/output/visual_ledger_entry.json
```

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
- **Data & Cartography (`fframes_studio_kit::cartography` & `studio/tools/cartography/`):**
  `douglas_peucker_simplify` for vector LOD and `DataAxis::zero_based` to prevent misleading
  truncated bar/area charts. For HD satellite, DEM, boundary, or GPU-baked editorial vector
  basemaps, invoke the neutral **Domain Tools** `just fetch-map`
  (`studio/tools/cartography/fetch_hd_map.py`) and `fframes-map-baker`
  (`studio/tools/cartography/map_baker/`).
