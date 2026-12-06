# Geoverum Operational Quick Reference

Compact single-file working guide distilled from the 9 Geoverum playbooks (`playbooks/`), W3C DTCG tokens (`tokens/`), and `fframes-geoverum-kit` (`kit/`). Start here for every Geoverum episode or visual revision; load individual full playbooks selectively (or via a `research` subagent) only when designing specialized mechanics.

---

## 1. Canvas, Safe Zone & Core Metrics (`1080×1920 @ 30 FPS`)

- **Safe Zone (9:16 organic):** `Left >= 72px`, `Top >= 269px`, `Bottom <= 1450px`, `Right <= 980px` (upper), `Right <= 888px` for `y >= 840px` (clears Like/Comment/Share rail).
- **Subtitles:** `Roboto Medium (500)`, `46–48px`, `Y = 1372px` (`71.44%`) default or `1550px` (`80.75%`) alt-low; `2–5` words/phrase (`~3.0` target, `~1.0s` dwell), `3–4f` fade-in, `0f` hard cut-out, zero trailing periods, zero pill background. Suppress bottom narrator subtitles completely during 2D character skit dialogue beats (use overhead comic captions with pointer stems). Guard against bright white polar ice entering the `Y = 1372px` band.
- **Pacing & Audio:** `180–215 WPM` narration (`~195` target, `89.9%` active speech, `0.5s` breathing gaps); pattern interrupt every `1.40–2.49s` (`~1.935s` target, first hook interrupt `~0.53s`); visual anticipation lead `-2..-4f` (`-3f`); transition SFX pre-lap `-3.5..-4f` (`-117..-133ms`); sub-impact/padlock/stamp hits at `0f/-1f`; music bed ducked `-18..-22 dB` under voice + beat-specific diegetic world foley; master `-18.6 LUFS` broadcast gate (`-14.5 LUFS` / `1.9 LU` LRA hot social profile), True Peak `<= -1.5 dBFS`. Measure every SFX WAV via `volumedetect` before setting `gain_db`.
- **Top 15% Luma Floor:** Top band median luma `>= 36` (extend terrain ocean skirts `>= 340m`, keep dark/night gradients rich slate/indigo rather than black voids).

---

## 2. Typography & Color Discipline

- **Hierarchy (`2.7×` hero-to-sub median, max `3` focal labels/beat, `<= 6` total):**
  1. **Monumental Stats / Hooks:** `Montserrat Black (900)`, `92–220px`, naked with double soft surface-tinted drop shadow or 3-octave Deep Glow (including dual-color single-line glow like crimson `Super` + royal-blue `El Niño`, `render_crisp_text`, `render_screen_hero`).
  2. **Historical / Archival Chapters:** Match era to world: for 15th–18th century colonial chapters use sculpted slate-teal parchment (`#587878`/`#a89878`) with crisp `#ffffff` + `#ffe680` / cyan titles (or framed `#efe1c6` storybook pages paired strictly with `>=10:1` dark espresso `#4a321f` serif ink + `16f` 3D book page curl); for 19th–20th century crises use the `24–26f` vertical 35mm sprocket-hole film-strip gate + dark slate-crimson grade. **Never** use washed-out `#f0e2c2` over pale paper, decorative horizontal rules under modern map titles, or dark blur smudge ovals (`<ellipse fill="#18120c" filter="url(#geo-glow-wide)">`).
  3. **Territory Polygon & Choropleth Labels:** Over semi-transparent polygons on realistic satellite maps (`opacity 0.65–0.75`), use bold pure white (`#ffffff`, `Montserrat Black`) + soft drop shadow (`4–6f` white activation flash before color settle). Reserve dark tonal-in-fill ink (`#b83b0a` / `#1842b8`) strictly for bright opaque matte fills. Use sharp `rx=0` color-matched tape tags for multi-region choropleths (`#080808` matte charcoal for mountain ranges); permit compact borderless `#1a1d1f @ 82%` (`rx=8`, zero neon border) chips strictly for dense 6+ city/clock pin maps.
  4. **Callouts & Italic Annotations:** Sharp `rx=0` `#ebf832` highlighter tape (`13f` clip wipe), `5f` bent 45° leader (`render_anchored_callout`), or `Instrument Serif` italic for curved island names, character tags, and constellation surnames — collapsing `5f` before camera whips.
- **High-Craft Transitions & Mechanics (34 Exemplars):** Prefer motivated physical/optical morphs over generic hard cuts: `6f` 180° map flip, `12f` magnifying-glass portal dive, `38f` pinch-to-zoom hand gesture, `12f` foreground prop/emblem rack-focus shallow-DoF wipe (`30px` bokeh), `17f` 3D-horizon-pitch -> 2D bathymetric cutaway (`+15f` radial whip exit), `13f` radial fractal ink-bleed takeover into `#0858a8` blueprint die-cut stickers, `10–12f` feathered shadow-curtain wipe, `7f` distressed rubber-stamp Z-slam, `18f` rank-overtake leaderboard, `13f` 3D hinged document flip, `1f` padlock blood-crimson isolation slam, `20f` tectonic shatter chasm, and 4-octave molten-fire frontline seams.
- **Hard Anti-Slop Bans (`lint_anti_slop.py`):** Zero neon-bordered UI pills, zero fake telemetry HUD bars (`ALT/PITCH`), zero decorative monospace (`IBM Plex Mono`), zero dashboard square grids, zero 2D triangle clipart curtains, zero floating small paper cards, zero thick cartoon text outlines (`stroke-width >= 6px`), zero `reveal_prefix` on centered text, zero `Easing::Linear` on spatial coordinates, zero per-frame `Drone3dRig::evaluate`, zero dark blur smudge ovals behind titles, and zero horizontal decorative rules under titles. Cross-verify on-map spelling parity against spoken narration and declutter dense micro-state label clusters.
- **2D Cutaway & Diagram Geometry:** Use symmetric grid lanes, terminate arrows outside moving dial radii (`x - (r + 24)`), fade vacated origin markers in only after the moving element clears the start column, and keep `>= 14px` vertical clearance between sub-labels and rolling mechanical clock tickers.

---

## 3. `fframes-geoverum-kit` Reusable Primitives

Depend on `fframes-geoverum-kit = { path = "../../brands/geoverum/kit", features = ["three_d"] }`.

- **Ultra-HD Satellite + DEM Terrain & Editorial Vector Baker (`hd_terrain`):**
  - Fetch & stitch commercial-safe **VersaTiles Satellite (512px, CC BY 4.0 + PD)** + **Mapterhorn DEM (512px Terrarium WebP, Copernicus GLO-30)** + **geoBoundaries** crisp GeoJSON borders (stdlib Python + `ffmpeg`, auto-emits `<name>.credits.json`):
    ```bash
    python3 brands/geoverum/tools/fetch_hd_map.py --name hero_z7 --lon-min 99.84 --lon-max 122.34 --lat-min -12.55 --lat-max 8.41 --zoom 7 --borders IDN --admin-level ADM1 --out-dir productions/<episode>/media/images
    ```
  - Bake commercial-safe **MapLibre Native (Metal GPU)** editorial vector basemaps (`editorial_paper`, `editorial_dark`, `editorial_night` — OpenFreeMap, zero API key) aligned 1:1 with `map_bounds.json`:
    ```bash
    cargo run --release --manifest-path brands/geoverum/tools/map_baker/Cargo.toml -- --from-bounds productions/<episode>/media/images/map_bounds.json --name hero_z7 --preset editorial_paper --out-dir productions/<episode>/media/images
    ```
  - In Rust: `MercSlabBounds`, `DemSurfaces::from_terrarium_rgba` (multi-threaded with hillshade + valley micro-AO + bilinear elevation sampling), `TerrainGrade::{TropicalSatellite, NauticalBlueprint, HistoricalParchment, DarkAnalytical, EditorialClean}`, `grade_terrain_parallel`, and `load_or_build_graded_terrain_cached` (disk-cached RGBA + normal maps under `.cache/`).
  - Under `feature = "three_d"`: `build_displaced_terrain_mesh` (true 3D vertex-displaced terrain mesh with feathered ocean skirt), `project_lonlat`, `project_lonlat_on_dem`, `project_ring_path`, `project_ring_path_on_dem`, `project_polyline_path`, `project_polyline_path_on_dem`.
  - Brand-neutral finishing shaders in `fframes_studio_kit::shaders::post_fx`: `atmospheric_horizon_haze` and `tilt_shift_dof`.
- **Camera & Motion (`drone3d`, `camera`, `craft`):**
  - `Drone3dRig` + `LivingCameraDrift::documentary_gentle()` + `compile_camera_beats` -> precompute once via `BakedCameraPath` (`hold_jerk <= 0.05 px/f²`, `camera_vel_px >= 0.05`).
- **3D Props (`airliner3d`, `biome3d`, `globe3d`):**
  - `Airliner3dMeshes`, `build_territory_rim_tubes`, `PineForest3dMeshes`, `lonlat_to_sphere_xyz`, `build_geodesic_arc_on_sphere`.
- **Editorial UI & Transitions (`craft`, `typography`, `map_layers`, `glow`, `mechanics`):**
  - `standard_defs`, `render_ambient_halo_ellipse`, `render_crisp_text`, `render_diegetic_watch_dial`, `render_city_pin`, `render_telecom_signal_waves`, `render_screen_hero`, `render_anchored_callout`, `render_mechanical_clock_ticker`, `render_state_color_morph_title`, `render_full_bleed_archival_page_swipe`, `continuity_wipe_x_dir`, `render_editorial_subtitle`.
  - Extended `mechanics` module: `render_rubber_stamp_slam`, `render_35mm_film_strip_transition`, `render_molten_frontline_seam`, `render_radar_radius_sweep`, `render_fog_of_war_mask`, `render_radial_chord_network`, `render_dual_glow_hero_title`, `render_strikethrough_swap_title`, `render_blueprint_fact_sheet_backdrop`, `render_color_matched_region_tag`, `render_abyss_spotlight_mask`, `render_shadow_curtain_wipe`, `render_animated_leaderboard`.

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
