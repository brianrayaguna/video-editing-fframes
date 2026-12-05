# Geoverum Color Grading, Lighting & Deep Glow Playbook

Authoritative color-grading, photometric lighting, world-palette, and 3-octave Deep Glow standards for Geoverum `1080×1920 @ 30 FPS` Skia Metal productions.

---

## 1. Color Grading Science & Split-Toning Calibration

Great cartographic shorts never leave raw flat satellite maps ungraded, nor do they crush shadows into muddy black. Maintain these strict photometric targets:

- **Luma Window:** Target mean frame luma **`89.7`** (range `71.0–117.6` on `0–255`), global contrast `luma_std ≈ 39.9`. Keep base land/ocean dark enough (`65–95`) so white subtitles (`#f5f5f5`), yellow highlights (`#f9ff0f`), and cyan arcs pop effortlessly without boxes.
- **Saturation Discipline:** Target HSV saturation **`0.574`** (range `0.43–0.67`). Desaturate background terrain slightly (`0.38–0.52`) so semantic territory accents (`0.80–1.00`) command instant visual priority.
- **Cool-Shadow / Warm-Highlight Split Toning:** Deep ocean shadows carry a cool teal-navy bias (`B - R ≈ +32`, e.g. `#082838`–`#0d3d4f`), while midtone terrain shifts warm-olive (`#3a4224`–`#505d33`) or warm-sand (`#c8ae8b`–`#f6d29b`).
- **60-30-10 Cartographic Grading Rule:**
  - **60% Base Ocean & Desaturated Land:** Grounded bathymetry & biome-graded terrain.
  - **30% Atmospheric Depth, Vignette & Graticule:** Subtle corner vignette (**`16.5%` target falloff**; `<10%` on bright daylight maps, `20–33%` on dramatic/spotlighted beats), clouds, and subtle shadows.
  - **10% Semantic Focal Accents:** One primary accent (or one opposing semantic pair, or a controlled 6-region taxonomy in continental explainers) per beat (`glow_ratio` typically `1.5%–5.0%` of pixels).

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

### B. Secondary & Cutaway Worlds (13 Visual Worlds)
1. **Dark Analytical World:** Matte charcoal ocean (`#232527`) + matte black land (`#0a0b0c`) + `0.8px` Natural Earth admin-1 borders (`#1e2022`).
2. **Dark Nautical Blueprint Grid:** Slate-teal grid (`#234756`) with crisp lat/lon lines for true-scale country comparisons.
3. **Cobalt Technical Fact-Sheet Blueprint (`world_fact_sheet_blueprint`):** Rich cobalt-azure grid (`#0858a8`–`#2b6b94`, `108px` pitch) showcasing white die-cut photo stickers (`7px` `#ffffff` border, *Dingo Fence*) or 2.5D tilted continent rankings with cyan cutout halos (`#20b8f0`, *Asia's Regions*).
4. **High-Key Mint/Aqua Analytical World:** Luminous icy mint sea (`#56e2db`) + coral/periwinkle territories for polar proximity contrasts.
5. **Abyss Spotlight Micro-Territory World (`world_abyss_spotlight`):** Deep `#040d14` abyssal ocean with a circular feathered daylight spotlight (`90px` feather) isolating tiny islands (`<50 km²`, *Nauru*, *Tristan da Cunha*) for `>12:1` foreground contrast on neon counters (`#6eff5e`), crimson rubber stamps (`#e60808`), and chord webs.
6. **Historical Parchment, Storybook & Fog-of-War Atlas:** Sculpted slate-teal sea (`#587878` / `#818d85`) + embossed ochre land (`#a89878` / `#ae967f`) + volumetric dark-slate Fog-of-War clouds (`#2f3c4c`, *Brazil*) for 15th–18th century exploration; or framed antique cream storybook pages (`#efe1c6`) paired strictly with `>= 10:1` dark espresso serif ink (`#4a321f`, *Saint Martin*).
7. **35mm Celluloid Archival Film Gate (`world_archival_35mm_film`):** Pure black sprocket rails (`#08080a`), indigo/magenta optical halation (`#241b35` / `#c96ba8`), subtle vertical scratch, and dark slate-crimson crisis grading (`#1e2220` + `#ff1414`, *Tristan 1815*, *El Niño 1876–1878*) for 19th–20th century tragedies.
8. **NOAA Scientific Thermal & Scorched Inferno World (`world_thermal_climate`):** Coastline-masked SST anomaly ramp (`#7cf2b0 → #fff066 → #ff8810 → #e6001a → #98004c`), cold cyan upwelling (`#1ca8e8`) vs coral warm plume (`#e87464`), escalating to scorched molten-bronze land (`#d87220`/`#ffdf70`), ash oceans (`#252e28`), solar lens flare, and drifting fiery embers (*El Niño*).
9. **Landlocked Blood-Crimson & Molten Conflict World (`world_conflict_and_isolation`):** 1-frame blood-crimson landmass slam (`#5b0c0d` + `#ffffff/#ff2424` neon rim, *Caspian Sea*), Union `#1644de` vs Confederacy `#ba2424`, and 4-octave incandescent molten-fire frontline seams (`#ffffff → #fff180 → #ff7b14 → #d9200a`, *Virginia*).
10. **6-Region Master Choropleth Taxonomy (`choropleth_6_region_taxonomy`):** Harmonized 6-hue semantic set (South `#469e22`, Central `#c6411c`, East `#d6cf34`, SE `#22adc2`, North `#1c54a8`, West `#ee9d28`) with `4–6f` white activation flashes, matching `rx=0` solid tape tags, and `#080808` charcoal mountain tags (*Asia's Regions*).
11. **3D Orbital Space Globe (`world_globe_space`) & Emerald Comedy Void:** Deep space `#051118` + cyan Fresnel rim `#38a8c8` + golden great-circle `#ffe600`, or luminous emerald starfield (`#083834`, *El Niño*) preserving the non-black luma floor.
12. **2D Cross-Section Strata (`world_cross_section_2d`):** Clean sky (`#f4f8fa` or periwinkle `#adc8f2`) + 4-step bathymetric ocean strata (`#3b82b6 → #183e58`) + stippled ochre canyon walls (`#96825e`) or dark bedrock (`#1a2026`) + vertical golden comparison bar (`#ffd23f`).
13. **Live Data Radar, Photographic Diorama & Reality Letterbox:** Charcoal vector radar (`#12161c`), authentic NASA Worldview / satellite captures, desaturated real volcanic beach plates (`#584838`) hosting 2D chibi casts, and unfiltered 16:9 drone footage inside mirrored Gaussian-blurred 9:16 letterbox bands (*Nauru*).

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

- **Normal-Composited Saturated Stack & Dual-Color Glow:** Composite colored Gaussian stacks in **normal alpha mode** behind crisp white glyphs (preserving deep amber/crimson/royal-blue saturation over cool teal water instead of `Screen`/`Add` pastel washout). For escalating compound titles (e.g., `Super El Niño`), split independent Deep Glow hues across one seam-locked line (`Super` crimson + `El Niño` royal blue).
2. **Three Stacked Octaves (`150–190px` reach):**
   - Tight Core (`4.5px`), Mid Halo (`18px` standard / `12px` fast), Wide Bloom (`44px` standard / `26px` fast).
3. **Skia Performance Discipline:**
   - Reserve unclipped `-400%..900%` filter boxes (`geo-glow-wide`) strictly for stationary or hero focal elements.
   - Use **tight-bound fast filters** (`geo-glow-wide-fast`, `-180%..460%`) or **zero-blur `<radialGradient>` ellipses** (`render_ambient_halo_ellipse`) for animated/moving map glows so Skia GPU pass cost stays minimal.
   - Never apply `objectBoundingBox` filters to zero-width vertical/horizontal `<line>` elements (always use `filterUnits="userSpaceOnUse"` via `#geo-line-glow-wide`).
4. **Top-Left Key Light Invariant:** Maintain consistent top-left key light → bottom-right shadow across extruded 3D terrain, pins, planes, and typography.
