# Geoverum Color Grading, Lighting & Deep Glow Playbook

Derived from full 30 FPS photometric RGB/HSV analysis across the 20-video corpus (**43,744 frames**), 2D-FFT pattern telemetry, and 1:1 `fframes` Skia Metal calibration.

---

## 1. Color Grading Science & Split-Toning Calibration

Great cartographic shorts never leave raw flat satellite maps ungraded, nor do they crush shadows into muddy black. Across all 20 reference videos, photometric measurement reveals a tightly disciplined grading target:

- **Luma Window:** Median episode mean luma **`85.6`** (`P10–P90: 70.6–116.8` on `0–255`), global contrast `luma_std ≈ 39.5`. Keep base land/ocean dark enough (`65–95`) so white subtitles (`#f5f5f5`), yellow highlights (`#f9ff0f`), and cyan arcs pop effortlessly without boxes.
- **Saturation Discipline:** Median HSV saturation **`0.558`** (`P10–P90: 0.505–0.690`). Desaturate background terrain slightly (`0.38–0.52`) so semantic territory accents (`0.80–1.00`) command instant visual priority.
- **Cool-Shadow / Warm-Highlight Split Toning:** Deep ocean shadows carry a cool teal-navy bias (`B - R ≈ +32`, e.g. `#082838`–`#0d3d4f`), while midtone terrain shifts warm-olive (`#3a4224`–`#505d33`) or warm-sand (`#c8ae8b`–`#f6d29b`).
- **60-30-10 Cartographic Grading Rule:**
  - **60% Base Ocean & Desaturated Land:** Grounded bathymetry & biome-graded terrain.
  - **30% Atmospheric Depth, Vignette & Graticule:** Subtle corner vignette (**`14.3%` median falloff**; `<10%` on bright daylight maps, `24–34%` on dramatic/night beats), clouds, and subtle shadows.
  - **10% Semantic Focal Accents:** One primary accent (or one opposing semantic pair) per beat (`glow_ratio` typically `1.5%–5.0%` of pixels).

### Semantic Color Pairing Matrix (Never Scatter Random Hues)
- **Opposing Territory Spatial Pair:** Warm Terracotta/Orange (`#e8962e`) vs Cool Sky-Cyan (`#8cc4f0`) — e.g. *Spain vs Morocco*, *USA vs Russia* enclaves.
- **Problem vs Solution Pair:** Alarm Crimson (`#ff0822`) → Revitalizing Emerald (`#1ec91e` / `#00ff22`) — e.g. *Great Plains dust crisis → tree shelterbelt*, *Simple (green) → Complex (crimson)*.
- **Ideological / Geopolitical Pair:** Imperial/Soviet Red (`#d82020` / `#a31f26`) vs Allied/Western Cobalt (`#2b6fbe` / `#1461ae`) — e.g. *North vs South Korea*.
- **Invisible System / Trajectory Pair:** Deep Slate-Teal (`#083848`) + High-Luminance Gold/Yellow (`#ffe600` / `#f9ff0f`) — e.g. *Jet Stream*, *Longest Swim*, *Wallace Line*.

---

## 2. Biome-Adaptive Satellite Grades & Secondary Cartographic Worlds

Every episode grades its primary satellite stage to its real-world biome and contrasts against secondary analytical or historical worlds when the narrative shifts register:

### A. Biome-Adaptive Satellite Grades (Primary Stage)
- **Daylight Temperate Europe:** Clean North Sea teal (`#275e64`, `< 10%` vignette) + olive-moss land (`#505d33`).
- **Moody Olive-Earth / Tropical Indo-Pacific:** Deep bathymetric teal-navy (`#082838`–`#0d3d4f`) + desaturated olive-brown land (`#3a4224`–`#4d5432`) + `14–28%` vignette.
- **Arabian Golden Desert:** Sun-drenched sand (`#f6d29b`, high luma `~135`) paired with deep gulf teal (`#103744`).
- **Sub-Arctic Deep Sea & Winter Freeze:** Cold Bering Strait slate-navy (`#0f212d`) crystallizing over `20f` into snow sea ice (`#ddeef3`).
- **Nordic Baltic & Dark Skerry:** Deep emerald/cobalt sea (`#164463` → `#15271b`) for high-contrast coastal islands.
- **North American Boreal / Continental Dust Plains:** Deep boreal green (`#304825`) shifting to parched dust-ochre (`#c8ae8b`) during drought/erosion beats.

### B. Secondary & Cutaway Worlds
1. **Dark Analytical World:** Matte charcoal ocean (`#232527`) + matte black land (`#0a0b0c`) + `0.8px` Natural Earth admin-1 borders (`#1e2022`).
2. **Dark Nautical Blueprint Grid:** Slate-teal grid (`#234756`) with crisp lat/lon lines for true-scale country comparisons.
3. **High-Key Mint/Aqua Analytical World:** Luminous icy mint sea (`#56e2db`) + coral/periwinkle territories for polar proximity contrasts.
4. **Historical Parchment / Atlas World:** Slate-sage sea (`#818d85`) with fine graticule + parchment land (`#ae967f`) + petrol-teal/crimson empire fills + `PT Serif` (`#f0e2c2`).
5. **3D Orbital Space Globe (`world_globe_space`):** Deep space `#051118` + cyan Fresnel atmospheric rim `#38a8c8` + golden great-circle arc `#ffe600`.
6. **2D Cross-Section Strata (`world_cross_section_2d`):** Clean sky (`#f4f8fa`) + shallow/abyssal ocean (`#2a7ca8` → `#14344d`) + dark bedrock (`#1a2026`) or topsoil/subsoil (`#6b4423` / `#4a2c12`) + vertical golden comparison bar (`#ffd23f`).
7. **Live Data Radar (`live_data_radar`):** Charcoal vector map (`#12161c`) + swarming bright yellow tracking icons (`#ffe600`) + crimson no-fly/blackout zone glow.

---

## 3. Territory Highlight Materials & 2D-FFT Patterns

- **Extruded Cutout Shadow:** Bottom-right ambient shadow (`dx=+8..14px, dy=+10..16px, σ=8px, opacity=0.46..0.65`) lifting active territories off the map plane.
- **Crisp White Coastline Rim:** `2.5–3.2px` pure/near-white contour (`#ffffff` / `#fff9f0`).
- **Tonal-In-Fill Label Integration:** Use dark saturated hue of the polygon itself (`#b83b0a` on `#e8962e`, `#1842b8` on `#8cc4f0`) when labeling bright solid country fills.
- **Calibrated Pattern Overlays:**
  - *Territory Diagonal Hatch:* `26°` cream lines (`#ffefd9`, `3.6px`, `14px` period, `0.42` opacity).
  - *Flood / Hazard Hatch:* `-48°` coastal blue (`#3b82b8`, `2.2px`, `8.5px` period).
  - *Cultural / Linguistic Pinstripe:* `90°` white (`#ffffff`, `1.4px`, `12.3px` period, `0.48` opacity).

---

## 4. Photometric Lighting & 3-Octave Deep Glow (Performance-Aware)

1. **Normal-Composited Saturated Stack:** Composite colored Gaussian stacks in **normal alpha mode** behind crisp white glyphs (preserving deep amber/crimson/royal-blue saturation over cool teal water instead of `Screen`/`Add` pastel washout).
2. **Three Stacked Octaves (`150–190px` reach):**
   - Tight Core (`4.5px`), Mid Halo (`18px` standard / `12px` fast), Wide Bloom (`44px` standard / `26px` fast).
3. **Skia Performance Discipline:**
   - Reserve unclipped `-400%..900%` filter boxes (`geo-glow-wide`) strictly for stationary or hero focal elements.
   - Use **tight-bound fast filters** (`geo-glow-wide-fast`, `-180%..460%`) or **zero-blur `<radialGradient>` ellipses** (`render_ambient_halo_ellipse`) for animated/moving map glows so Skia GPU pass cost stays minimal.
   - Never apply `objectBoundingBox` filters to zero-width vertical/horizontal `<line>` elements (always use `filterUnits="userSpaceOnUse"` via `#geo-line-glow-wide`).
4. **Top-Left Key Light Invariant:** Maintain consistent top-left key light → bottom-right shadow across extruded 3D terrain, pins, planes, and typography.
