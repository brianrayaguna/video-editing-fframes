# Geoverum Operational Quick Reference

Compact single-file working guide distilled from the 9 Geoverum playbooks (`playbooks/`), W3C DTCG tokens (`tokens/`), and `fframes-geoverum-kit` (`kit/`). Start here for every Geoverum episode or visual revision; load individual full playbooks selectively (or via a `research` subagent) only when designing specialized mechanics.

---

## 1. Canvas, Safe Zone & Core Metrics (`1080×1920 @ 30 FPS`)

- **Safe Zone (9:16 organic):** `Left >= 72px`, `Top >= 269px`, `Bottom <= 1450px`, `Right <= 980px` (upper), `Right <= 888px` for `y >= 840px` (clears Like/Comment/Share rail).
- **Subtitles:** `Roboto Medium (500)`, `46–48px`, `Y = 1372px` (`71.47%`) default or `1550px` (`80.75%`) alt-low; `2–5` words/phrase (`~3.0` median, `~1.0s` dwell), `3–4f` fade-in, `0f` hard cut-out, zero trailing periods, zero pill background.
- **Pacing & Audio:** `180–215 WPM` narration (`~192.5` median); pattern interrupt every `1.35–2.61s` (`~1.93s` target); visual anticipation lead `-2..-4f` (`-3f`); transition SFX pre-lap `-3..-4f` (`-117ms`); sub-impact hits at `0f/-1f`; music bed ducked `-18..-22 dB` under voice; master `-18.6 LUFS`, True Peak `<= -1.5 dBFS`. Measure every SFX WAV via `volumedetect` before setting `gain_db`.
- **Top 15% Luma Floor:** Top band median luma `>= 36` (extend terrain ocean skirts `>= 340m`, keep dark/night gradients rich slate/indigo rather than black voids).

---

## 2. Typography & Color Discipline

- **Hierarchy (`2.7×` hero-to-sub median, max `3` focal labels/beat, `<= 6` total):**
  1. **Monumental Stats / Hooks:** `Montserrat Black (900)`, `92–220px`, naked with double soft surface-tinted drop shadow or 3-octave Deep Glow (`render_crisp_text`, `render_screen_hero`).
  2. **Historical / Archival Chapters:** Clean high-contrast editorial typography (`#ffffff` `Montserrat Black` + `#ffe680` / cyan accent, or crisp `PT Serif Bold` `#ffffff`) directly over darkened sculpted parchment (`sea ~#506466`). **Never** use washed-out `#f0e2c2` over pale paper, horizontal decorative divider lines under titles, or oversized dark blur oval smudges (`<ellipse fill="#18120c" filter="url(#geo-glow-wide)">`).
  3. **Territory Polygon Labels:** Over semi-transparent polygons on realistic satellite maps (`opacity 0.65–0.75`), use bold pure white (`#ffffff`, `Montserrat Black`) + soft drop shadow so text never sinks into warm/orange relief. Reserve dark tonal-in-fill ink (`#b83b0a` / `#1842b8`) strictly for bright opaque matte fills.
  4. **Callouts:** Sharp `rx=0` `#ebf832` highlighter tape (`13f` clip wipe) or `5f` bent 45° leader (`render_anchored_callout`), collapsing `5f` before camera whips.
- **Hard Anti-Slop Bans (`lint_anti_slop.py`):** Zero rounded bordered pills, zero fake telemetry HUD bars (`ALT/PITCH`), zero decorative monospace (`IBM Plex Mono`), zero dashboard square grids, zero 2D triangle clipart curtains, zero floating small paper cards, zero thick cartoon text outlines (`stroke-width >= 6px`), zero `reveal_prefix` on centered text, zero `Easing::Linear` on spatial coordinates, zero per-frame `Drone3dRig::evaluate`, zero dark blur smudge ovals behind titles, and zero horizontal decorative rules under titles.
- **2D Cutaway & Diagram Geometry:** Use symmetric grid lanes, terminate arrows outside moving dial radii (`x - (r + 24)`), fade vacated origin markers in only after the moving element clears the start column, and keep `>= 14px` vertical clearance between sub-labels and rolling mechanical clock tickers.

---

## 3. `fframes-geoverum-kit` Reusable Primitives

Depend on `fframes-geoverum-kit = { path = "../../brands/geoverum/kit", features = ["three_d"] }`.

- **Ultra-HD Satellite + DEM Terrain (`hd_terrain`):**
  - Fetch & stitch Esri World Imagery + AWS Terrarium DEM tiles (stdlib Python + `ffmpeg`, no `PIL`):
    ```bash
    python3 brands/geoverum/tools/fetch_hd_map.py --name hero_z8 --lon-min 99.84 --lon-max 122.34 --lat-min -12.55 --lat-max 8.41 --zoom 8 --out-dir productions/<episode>/media/images
    ```
  - In Rust: `MercSlabBounds`, `DemSurfaces::from_terrarium_rgba` (multi-threaded), `TerrainGrade::{TropicalSatellite, NauticalBlueprint, HistoricalParchment, DarkAnalytical}`, `grade_terrain_parallel`, and `load_or_build_graded_terrain_cached` (disk-cached RGBA + normal maps under `.cache/`).
  - Under `feature = "three_d"`: `project_lonlat`, `project_ring_path`, `project_polyline_path`.
- **Camera & Motion (`drone3d`, `camera`, `craft`):**
  - `Drone3dRig` + `LivingCameraDrift::documentary_gentle()` + `compile_camera_beats` -> precompute once via `BakedCameraPath` (`hold_jerk <= 0.05 px/f²`, `camera_vel_px >= 0.05`).
- **3D Props (`airliner3d`, `biome3d`, `globe3d`):**
  - `Airliner3dMeshes`, `build_territory_rim_tubes`, `PineForest3dMeshes`, `lonlat_to_sphere_xyz`, `build_geodesic_arc_on_sphere`.
- **Editorial UI & Transitions (`craft`, `typography`, `map_layers`, `glow`):**
  - `standard_defs`, `render_ambient_halo_ellipse`, `render_crisp_text`, `render_diegetic_watch_dial`, `render_city_pin`, `render_telecom_signal_waves`, `render_screen_hero`, `render_anchored_callout`, `render_mechanical_clock_ticker`, `render_state_color_morph_title`, `render_full_bleed_archival_page_swipe`, `continuity_wipe_x_dir`, `render_editorial_subtitle`.

---

## 4. Build, Inspection & QC Loop (Local macOS / Sandbox Aware)

`productions/` is excluded from root Cargo workspace. Keep sandboxed steps separate from GPU Metal binary invocations:

1. **Spec & IR Validation (sandboxed):**
   ```bash
   python3 brands/geoverum/analysis/validate_spec.py productions/<episode>/docs/episode_spec.json --siblings-dir productions --emit-ir productions/<episode>/output/director_ir.json
   cargo run --offline --quiet -p fframes-director -- validate productions/<episode>/output/director_ir.json
   ```
2. **Lint & Offline Release Build (sandboxed — reuse cached Skia tarball in `target/`):**
   ```bash
   python3 brands/geoverum/analysis/lint_anti_slop.py productions/<episode>
   SKIA_BINARIES_URL="file://<abs_repo_root>/target/debug/build/skia-bindings-<hash>/out/.cache/skia-binaries-{key}.tar.gz" cargo build --offline --release --manifest-path productions/<episode>/Cargo.toml --target-dir target
   ```
3. **GPU Metal Binary Commands (run `./target/release/<episode>` outside sandbox; `just` is blocked inside sandbox):**
   ```bash
   FFRAMES_TRACE_OUT=productions/<episode>/output/scene_trace.jsonl ./target/release/<episode> inspect --fail-on warning --every 0.25s
   ./target/release/<episode> strip 1.0s,5.0s,... --columns 6 --width 420 -o productions/<episode>/output/preview/strip.png
   ./target/release/<episode> frame 14.5s,49.2s -o productions/<episode>/output/preview/frames
   ./target/release/<episode> audio analyze --waveform productions/<episode>/output/preview/audio_qc.png
   ./target/release/<episode> render -o productions/<episode>/output/<episode>-1080p-30fps-final.mp4
   ```
4. **Craft Gate, MP4 Gate & Stream Verification (sandboxed):**
   ```bash
   python3 brands/geoverum/analysis/verify_craft.py --trace productions/<episode>/output/scene_trace.jsonl --spec productions/<episode>/docs/episode_spec.json --preview-dir productions/<episode>/output/preview/frames
   python3 brands/geoverum/analysis/analyze_samples.py --gate-mp4 productions/<episode>/output/<episode>-1080p-30fps-final.mp4 --transcript productions/<episode>/media/captions/captions.json
   ffprobe -v error -show_entries stream=codec_type,codec_name,width,height,nb_frames,duration,sample_rate,channels -show_entries format=size,duration,bit_rate productions/<episode>/output/<episode>-1080p-30fps-final.mp4
   ```

---

## 5. Context Hygiene: New Episode vs Visual Revision

- **New Episode:** Read `QUICKREF.md` + `memory/lessons.json` first; only read specific full playbooks when needed (or delegate reference lookup to a `research` subagent) to keep context lean.
- **Visual Revision:** Prefer `strip --width 420` across the changed timestamps for multi-frame inspection, and open full `1080×1920` `frame` PNGs only for specific problem frames. Keep edits tight and targeted, verify changed frames before running the final `inspect` + `verify_craft` + `render`, and recommend `/compact` when session context grows large before starting a new revision round.
