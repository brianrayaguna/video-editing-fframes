# Geoverum (`brands/geoverum/`)

Governed **Brand** **Show Package** for **Geoverum** (`1080×1920 @ 30 FPS`, `9:16` kinetic cartography, physical visual metaphors, and map-integrated historical & geographic storytelling), aligned with [ADR-0002](../../docs/adr/0002-governed-brand-show-package.md).

## Files

- [`brand.json`](brand.json) — Closed-world machine-enforced contract: `9:16` format (`1080×1920 @ 30 FPS`), loudness (`social_youtube`, `-14.0 LUFS`, `<= -1.0 dBTP`), narration pacing (`155–200 WPM`, `1–4 words` bare subtitles), `-4f` visual anticipation / `-3.5f` audio prelap, pre-code beatboard & asset guardrails (`max_beat_duration_s: 3.5`, `max_stroke_px: 2.5`, real GeoJSON & PNG alpha checks), post-render motion telemetry floors, and canonical **Visual Ledger** facet vocabulary.
- [`DIRECTING.md`](DIRECTING.md) — Actionable **Directing Guide** covering the mandatory two-stage production workflow (Pre-Code Beatboard → Hybrid Media-First Asset Prep → Rust Execution), Visual Worlds, 3D-tilted camera choreography, map-integrated typography hierarchy, and pre-ship craft gates.
- [`visual_ledger.jsonl`](visual_ledger.jsonl) — Append-only **Visual Ledger** of released Geoverum **Episodes** (soft, non-blocking pre-production variety guardrail).
- [`kit/`](kit/) — Lean, overflow-safe Rust **Show Package** crate (`geoverum-kit`, tested by `just studio-test`) with all text strokes strictly capped at `<= 2.5 px` and all fonts verified against `assets/fonts/MANIFEST.json`:
  - `theme` — Calibrated tokens (`MAX_STROKE_PX`, `CYAN_GLOW`, `ACCENT_YELLOW`, `HISTORICAL_BLUE`, `HISTORICAL_CRIMSON`, `OCEAN_BASE_RAW`), `map_tilt_camera_rig`, `satellite_atlas_grade`, `parchment_atlas_grade`.
  - `typography` — `subtitle_cue_opacity`, `lower_third_subtitle`, `lower_third_subtitle_with_id`, `display_title_callout`, `strike_twist_headline`, `territory_label`, `organic_annotation`.
  - `callouts` — Auto-sized `dark_glass_pill` (compact time/value pins), auto-sized `placard_label`, `hairline_pin_callout`, `curved_pointer_arrow`.
  - `data` — `distance_beam_callout`, `denial_x_badge`, `vertical_wipe_bar`, `dimension_bracket_odometer`, `territory_highlight_overlay`.
  - `stages` — `cross_section_cutaway`, `bokeh_prop_stage`.

## Usage

```bash
just brands
just from-spec geoverum/ep001-topic
just asset-gate geoverum/ep001-topic geoverum
just ledger-check geoverum/ep001-topic geoverum
just telemetry-gate productions/geoverum/ep001-topic/output/final.mp4 --brand geoverum
just studio-test
```
