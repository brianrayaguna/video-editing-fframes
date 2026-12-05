# Geoverum Editorial Craft & Anti-AI-Slop Standards

> **Mandatory pre-edit rule:** Every agent creating or modifying a `geoverum` episode MUST read this document and run `python3 brands/geoverum/analysis/lint_anti_slop.py productions/<episode>` plus `python3 brands/geoverum/analysis/verify_craft.py` before claiming completion.

---

## 1. Documentary Editing & Design Principles

Core documentary editing and visual restraint standards for Geoverum productions:

### A. Visual Restraint & Single-Focus Hierarchy (`distill`)
- **One visual argument per beat.** Every graphic on screen must illustrate the current spoken sentence. If the viewer understands the beat without a widget, delete the widget.
- **Full-bleed cinema viewport.** The map, globe, or 2D cutaway owns 100% of the `1080×1920` frame. Never frame the video inside app chrome, persistent top bars, or dashboard headers.
- **Progressive disclosure & focal cap.** Reveal geography and text sequentially ahead of the narrator's voice (`-2` to `-4f` lead), keeping **at most 3 focal callouts** active per beat (`<= 6` total background labels).

### B. Color Discipline — "The Highlighter Rule" (`colorize`)
- **Muted base (`80–85%` of frame):** Keep the Satellite World grounded (target luma `~89.7`, sat `~0.574`, cool ocean shadows) so geography recedes cleanly; for micro-islands (`<50 km²`), isolate via `#040d14` Abyss Spotlight.
- **One semantic accent hue (or opposing semantic pair) per beat:** Never scatter rainbow accents across one shot.
  - Warm Orange (`#e8962e`) vs Cool Cyan (`#8cc4f0`) → opposing territories across straits or borders
  - Cobalt / Ice-Cyan (`#2b6fbe` / `#6999cd` / `#baebfd`) → primary nation, multi-province breakdown, sub-province isolation
  - Crimson (`#ff0822`) vs Emerald (`#1ec91e`) → crisis/danger/negation vs ecological solution/safety
  - Emphasis Yellow / Gold (`#f9ff0f` / `#ebf832` / `#ffe600`) → population corridors, highlighter tape, great-circle routes, oval lassos
- **Surface-tinted shadows, never raw black borders:** Derive shadows from the surface below (`#043242` over water, `#1c0d04` over earth). Never wrap labels in dark opaque rounded boxes or thick cartoon black strokes.

### C. Diegetic, Naked Typography & Tonal-In-Fill (`typeset` + `craft-floor`)
- **Typography separates by scale (`2.7×` hero-to-sub median), weight, and light — NEVER by bloated SaaS cards, HUD pills, or cartoon black outlines.**
  - **Territory Labels:** Use dark tonal-in-fill ink (`#b83b0a` / `#1842b8`) only on bright opaque matte fills; over semi-transparent polygons on realistic shaded satellite terrain, use bold pure white (`#ffffff`, `Montserrat Black`) with soft tinted drop shadow so labels remain legible.
  - **Naked Neo-Grotesque Titles (`Inter 18pt` / `Montserrat` `800`/`900`):** Fused to the map via soft tinted drop shadow or normal-composited 3-octave Deep Glow.
  - **Historical Era Chapters:** Pure white (`#ffffff`) + bright gold (`#ffe680`) / cyan editorial typography over deepened sculpted parchment (`sea ~#587878`); or framed antique cream storybook covers (`#efe1c6`) paired strictly with `>= 10:1` dark espresso serif ink (`#4a321f`). Zero washed-out cream text over pale paper, zero decorative divider rules under modern map titles, and zero dark blur smudge ovals behind titles.
  - **Editorial Highlighter Tape & Choropleth Tags:** Sharp `0px`-corner (`rx=0`, zero stroke) `#ebf832` ribbon (`13f` wipe) or solid color-matched region tape (`#080808` matte charcoal for landforms). Compact borderless dark-translucent map-pin chips (`#1a1d1f @ 82%`, `rx=8`, zero neon border) are permitted strictly when 6+ simultaneous city/clock labels sit over colorful choropleths (*Time Zones*).
  - **Editorial Subtitles:** `Roboto` Medium (`500`, `46–48px`, `Y = 71.44%` default or `80.75%` alt-low), 3–4 frame fade-in, 0-frame hard cut-out, zero pill box. Suppress bottom narrator subtitles during 2D character comedy skits with overhead captions; guard against white Antarctica ice entering the `Y = 1372px` subtitle band.
- **Monospace is NOT a costume.** Never use `IBM Plex Mono` for decorative labels, headers, or fake coordinates.

### D. Tactile Grounding & 5-Modality Discipline (`craft-floor`)
- Root maps in real 10m vector masks, biome-accurate satellite grades, historical parchment, 3D orbital globes, or clean 2D side-profile cross-sections when depth/altitude is the causal story.
- Purposeful contextual metaphors (*magnifying glass*, *chili pepper pun*, *tractors plowing prairie roots*, *3D airliner*, *lighthouse*, *lit PBR 3D boreal pine forests via `PineForest3dMeshes`*) elevate storytelling; flat 2D vector clipart curtains pasted over photorealistic satellite maps remain banned.

### E. Smooth C1 Camera & Motivated Motion (`emil-design-eng`)
- Precompute C1 Fritsch-Carlson camera rigs via `Drone3dRig::precompute` (`BakedCameraPath`) so hold-regime jerk stays `<= 0.05 px/f²`.
- Pair kinetic entrances (`CharPop`, `ZSlam`, `MaskedSlideUp`, `HighlighterWipe13f`, `LeaderDraw5f`) with motivated exits (`ReverseZSlam8f`, `ScaleCollapse5f`, `CameraFlythrough15f`, `StrokeRetract6f`, `PanOff`).

---

## 2. Absolute Anti-AI-Slop Bans (Enforced by `lint_anti_slop.py` & `verify_craft.py`)

1. **NEVER wrap geographic labels, coordinates, or callouts in dark rounded pill boxes with colored borders** (`<rect rx=... fill="#07131a" stroke=...> + <text>`).
2. **NEVER add persistent fake sci-fi telemetry HUD bars, altitude/pitch readouts, glowing status dots, or top hairline dividers** (e.g. `• GEOVERUM   ALT 1021 KM · 46.0° N`).
3. **NEVER draw generic SaaS/dashboard metric widgets** (rows of tiny rounded progress/density squares, sparklines, progress rings, or eyebrow kickers above headings).
4. **NEVER place flat 2D geometric clipart curtains over photorealistic satellite maps** (e.g. flat SVG triangle pine-tree strips). When depicting forests or biomes on a 3D map, use lit shadow-casting PBR 3D procedural props (`PineForest3dMeshes`), or clean editorial 2D trees strictly inside 2D cross-section cutaways.
5. **NEVER use `IBM Plex Mono` as decorative UI/label chrome.**
6. **NEVER apply thick dark cartoon outlines (`stroke-width >= 6px`) on typography (`NO_CARTOON_TEXT_OUTLINE`).** Use tonal-in-fill labels, double soft tinted drop shadows, or 3-octave Deep Glow instead.
7. **NEVER use `reveal_prefix` with `text-anchor="middle"`** (causes frame-to-frame horizontal center jitter). Always use sliding `<clipPath>` horizontal wipes on intact `<text>` nodes (`render_map_integrated_label` / `render_screen_hero`).
8. **NEVER evaluate `Drone3dRig::evaluate` per frame inside `render_frame`** (causes `O(N²)` scaling). Always precompute `BakedCameraPath` once via `OnceLock` and query `pose(frame_1idx)` in `O(1)`.
9. **NEVER paste small floating rectangular paper cards over maps.** Use full-bleed `1080×1920` `render_full_bleed_archival_page_swipe` for archival cutaways.
10. **NEVER place oversized dark blur smudge ovals (`<ellipse fill="#18120c" ... filter="url(#geo-glow-wide)">`) or horizontal decorative divider rules behind/beneath titles (`NO_DARK_SMUDGE_BACKING`, `NO_TITLE_DIVIDER_LINES`).** Ground the underlying map grade deeper so naked crisp typography pops cleanly on its own.
11. **NEVER ship unverified on-map spelling mismatches, crowded micro-state label collisions, or unguarded white-on-white polar subtitles (`L028`).** Cross-check every on-map proper noun against the spoken script, stagger dense micro-state clusters (e.g. Levant/Gulf), and protect `Y = 1372px` subtitles whenever white Antarctica fills the bottom frame band.

---

## 3. Automated Verification Gate

Run before rendering or claiming completion on any Geoverum episode:

```bash
python3 brands/geoverum/analysis/lint_anti_slop.py productions/<episode>
python3 brands/geoverum/analysis/verify_craft.py --trace productions/<episode>/output/scene_trace.jsonl
```
