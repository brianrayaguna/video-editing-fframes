# Geoverum Brand (`brands/geoverum/`)

Governed **Brand** **Show Package** for **Geoverum** (`1080×1920 @ 30 FPS`), aligned with [ADR-0002](../../docs/adr/0002-governed-brand-show-package.md) (*Governed Brand Show Package*).

## Structure

- [brand.json](brand.json) — Machine-enforced contract (`schema_version: 1`, validated against [brand.schema.json](../../studio/schemas/brand.schema.json)): format (`1080×1920 @ 30 FPS`), loudness (`social_youtube`), narration pacing (`150–200 WPM`), audio lead/prelap (`-4f`), Show Package crate reference (`geoverum-kit`), and **Visual Ledger** config (`tracked_facets` rotating `accent_hex`, `hook_mechanic`, `pacing_archetype`, and `structural_motif`).
- [DIRECTING.md](DIRECTING.md) — Human and agent **Directing Guide** covering editorial voice, the 5-World Narrative Atlas, Asset-vs-Code Visual Craft Boundary, retention archetypes, hook/camera/quartile pacing targets, narration-to-visual choreography, and the 5-point Anti-Slop Visual Craft Gate.
- `visual_ledger.jsonl` — Append-only **Visual Ledger** recording released **Episodes** as a soft pre-production variety guardrail.
- [kit/](kit/) (`geoverum-kit`) — Modular Rust **Show Package** crate tested by `just studio-test`:
  - `theme` — Geoverum typography, subtitle baseline, blueprint palette, thermal ramp stops, `satellite_atlas_grade`, `parchment_atlas_grade`, `scientific_anomaly_field`, and Geoverum's tilted 3D comparison rig preset built on neutral `Drone3dRig::tilted_plane_sweep`.
  - `typography` — `subtitle_cue_opacity`, `lower_third_subtitle`, `neon_headline` (tight text-contoured atmospheric neon bloom with soft feathered radial aura), `stat_accent_headline`, `era_serif_header`.
  - `callouts` — `placard_label` (unified country/region placard with optional leader line), `speech_callout`, `spec_pill_badge` (with composable `BadgeIcon` slot), `terrain_micro_tag`, `language_callout_badge`.
  - `data` — `dimension_bracket_odometer`, `mercury_thermometer_callout` (built on neutral `meter_rise_state`), `impact_stamp`.
  - `stages` — `blueprint_grid_stage`, `cutout_specimen_card` (white-outlined GeoJSON/specimen medallion for World B), `parchment_ribbon_banner`, `parchment_scroll_card`.

## What Lives Outside `brands/geoverum/`

- **Per-Episode Art Direction & One-Off Props:** Episode color scripts, styleframes, custom characters/props, and topic-specific gimmicks live in `productions/geoverum/<episode>/`.
- **Brand-Neutral Craft Primitives:** Parameterized 3D camera rigs (`Drone3dRig::tilted_plane_sweep`), motion evaluators (`meter_rise_state`, `tracking_collapse_state`, `film_strip_rewind_state`, etc.), unstyled SVG primitives (`graphics::{split_divider, diagonal_hatch_pattern, tracking_collapse_title, film_strip_sprocket_frame}`), GPU shaders, transitions, layout, and audio DSP live in `studio/fframes-studio-kit/`.
- **Quality Control & Orchestration:** All pipeline validation runs uniformly through `studio/pipeline/`, parameterized declaratively by [brand.json](brand.json).
