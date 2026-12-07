# Geoverum — Directing Guide

Creative and editorial playbook for **Geoverum** (`1080×1920 @ 30 FPS`). Machine-enforced delivery contracts (format, loudness, WPM, audio lead/prelap, and Visual Ledger thresholds) live in [brand.json](brand.json). Reusable Show Package graphics live in [kit/](kit/).

---

## Editorial Voice & Audience

- **Audience:** Curious global viewers on 9:16 short-form platforms drawn to geography mysteries, mega-structures, regional definitions, border paradoxes, climate/earth phenomena, and concise spatial-historical explanations.
- **Voice:** Crisp, clear, and gently wry spatial-geography and earth-science storyteller.
  - Cold-open on frame 0 directly over live textured bathymetry and shaded-relief cartography.
  - Establish baseline physical or spatial mechanics visually before introducing twists, reversals, or paradoxes.
  - Distinguish documented treaties, physical measurements, and scientific data cleanly from folklore or perspective irony.
  - Settle into a calm, high-impact visual climax with zero subscribe/CTA outro.

---

## The 5-World Narrative Atlas

Switch visual worlds strictly for narrative purpose rather than cosmetic decoration:

| World | Role | Typical Share | Visual Grammar |
| --- | --- | --- | --- |
| **World A — Modern Satellite Atlas** | Default narrative home for present-day geography and physical mechanisms | 65–85% | Deep midnight-teal bathymetry + crisp shaded terrain relief (graded over Natural Earth or high-zoom `fframes-map-baker` mosaics), horizontally tiled across the 180° dateline with feathered polar seam gradients; smooth cubic-spline tectonic, route, and current arcs; highlighted territories blend over real relief with ~70° diagonal hatch or a 5-frame bright-white flash settling into translucent color with crisp white borders. |
| **World B — Royal-Blue Engineering Blueprint Stage** | Measurements, specs, rankings, and biological/structural profiles | 5–15% | Radial-vignette royal-blue engineering grid entered via circular radial flood or tilted 3D comparison plane; real GeoJSON silhouettes or prepared white-outlined cutouts, spec pill badges, and dual-unit dimension brackets — never bare untextured 3D cubes. |
| **World C — Historical Flashback Atlas** | Past-tense treaties, rivalries, and historical proof | 5–15% | Two registers: warm antique parchment grade with paper fiber texture preserving crisp coastlines + prepared stylized archival cutouts via directional whip-pan for narrative conflicts, OR desaturated 35mm sepia archive entered via vertical scrolling sprocket rewind for historical proof. |
| **World D — Deep-Teal Starry Symbolic Void** | Brief emotional hyperbole or conceptual punchlines | 2–3s max | Entered and exited via 5–6f radial zoom-blur warp; sparse high-contrast symbolic visuals anchored to real geographic geometry or prepared cutouts, paired with tight text-contoured neon glow (never oversized muddy oval fog). |
| **World E — Scientific Time-Series Data Feed** | Real-world empirical credibility and forecasts | 3–8s | Entered via deliberate hard cut to authentic animated scientific rasters, calibrated zero-based time-series plots, or SkSL isoline contour fields — never hand-placed blurred solid ellipses. |

---

## Three Retention Archetypes

Select the structure that fits the Episode's script intent (never force a topic into the wrong template):

1. **Spatial Taxonomy & Myth-Busting (70–100s)**
   Rapid-fire curiosity hook -> tilted 3D blueprint scale anchor -> additive persistent multi-region exploration -> paradox or perspective-flip twist -> grand master map synthesis.
2. **Geographic Mystery & Cause-Effect (55–80s)**
   Deadpan visual-gag misdirection hook -> extreme ground-to-continent scale reveal + 50/50 split benchmark -> radial blueprint flood subject profile -> whip-pan historical parchment flashback -> radial zoom-blur time-warp return to modern satellite payoff.
3. **Natural Phenomenon & Physical Mechanism (65–85s)**
   Concrete everyday metaphor prop planted directly on the satellite map + dual-glow phenomenon title -> dark curved shadow wipe into baseline normal physics -> reversal/failure mechanism + rising quantitative gauges -> 2–3s radial-warp symbolic cutaway -> multi-continent ripple impacts -> 35mm film rewind historical extremum proof + rolling impact odometer -> hard cut to authentic scientific forecast feed -> calm high-impact future climax.

---

## Hook, Camera & Pacing Rhythm Targets

Calibrated across Geoverum's 30 FPS reference corpus:

### Hook Window (`0.0s – 10.5s`)
- **Cold open required:** First camera or graphic motion lands within `0.13–0.25s` (4–7 frames).
- **Hard cuts in hook:** ≤ 4.
- **Motivated masking:** Mask hook transitions with a 5f snap-flip, 12–15f zoom-through lens, 5–12f radial zoom-blur dive, 4–8f directional whip-pan blur, 7–15f split-screen wipe, or 5–6f dark curved shadow wipe.

### Camera Grammar
- **Active motion share:** 60–92% (slow drift 20–35%, fast swoosh 14–28%, deliberate calm holds 42–65%).
- **Body hard cuts:** ≤ 6 (reserve raw hard cuts for scientific raster/telemetry drops).
- **Roll & zoom caps:** Roll ≤ 6.5°/s, p90 zoom ≤ 1.85%/frame, hold jerk ≤ 0.04.
- **Shot scale progression:** Alternate EWS (global/ocean basin) <-> WS (continental context) <-> MS (coastline/corridor/lineup) <-> CU (ground detail, roll-call, gauges) using logarithmic zoom curves.
- **3D & optical focus:** Tilted 3D comparison planes (elevation ~62–68°, subtle roll -2° to -5°, FOV 34–38°, gentle living drift) for rankings; smooth optical bokeh (peak radius 14–18 px, 10f ramp) behind sharp foreground cards.

### Quartile Pacing Wave (`1.4–2.3s` median interrupt, `20–32` interrupts/min)

| Quartile | Target Feel | Interrupt Cadence | Camera Tempo |
| --- | --- | --- | --- |
| **Q1 — Opening Hook** | Immediate visual momentum | ~28 / min | Fast entry (motion ≤ 0.25s) |
| **Q2 — Clarity Breath** | Effortless geography / baseline physics | ~19 / min | Steady ~0.8 px/f |
| **Q3 — Kinetic Escalation** | Multi-region impacts or flashbacks | ~27 / min | Peak velocity ~1.2 px/f |
| **Q4 — Calm Climax** | Unmistakable thesis payoff, zero CTA | ~24 / min | Slows to ~0.35 px/f (~70% calm hold, 3–5s final settle) |

---

## Narration-to-Visual & Choreography Principles

- **Anticipation lead:** Lead every spoken keyword, geographic highlight, or graphic reveal visually by ~4 frames (-133 ms) so picture anticipates speech.
- **Anchor abstractions to concrete parity:** Translate unfamiliar distances, sizes, or anomalies into direct visual comparisons — 50/50 split wipes with dual-unit dimension brackets, blueprint scale lineups with spec pills, rising semantic gauges, or rolling impact odometers.
- **Animate directional verbs literally:** Turn wind, current, route, and directional prepositions into curved flow streamlines, dual directional arrows, gliding transport markers, thermal plumes, and rising heat vectors.
- **Make reversals & ironies unmistakable:** Express exclusions, perspective flips, or breaking mechanisms through crisp graphic interventions (animated red strikethrough, upside-down snap-flip, expressive character eyes, semantic color morphs) rather than text explanations.
- **Rotate beat mechanics:** Never repeat the exact same visual beat mechanic back-to-back; cycle across territory flash roll-calls, glowing polylines + dimension brackets, 50/50 split wipes, radial blueprint floods, animated streamlines, rising gauges, dual-glow headlines, pinned archive badges, and rack-focus foreground cards.
- **Safe-band layout:** Keep primary action inside the middle 50–60% vertical safe band (`y = 25–75%`), clear of Shorts/Reels chrome, reserving `y = 71.8%` exclusively for bare 1–5 word lower-third subtitles (max 3 concurrent visual channels; clear expired props before introducing the next beat).
- **Typography register:** Wide-to-tight tracking collapse (5–6f) for geographic nouns; high-contrast yellow numerals + white units for measurements; dual-color atmospheric neon glow for dramatic phenomenon headlines or rolling impact counters; classic bold serif for historical dates and archival headers.

---

## Asset-vs-Code Visual Craft Boundary

Prevent primitive SVG clipart by routing every visual element to the right medium before writing scene code:

| Visual Element | Required Medium | Forbidden Fallback |
| --- | --- | --- |
| **Modern & historical basemaps** | Shared Natural Earth relief with Geoverum's bathymetry/parchment grades, or high-zoom `fframes-map-baker` editorial mosaics | Pale ungraded rasters, flat solid-color vector fills, or hard unfeathered polar seams |
| **Country, island & continent shapes** | Real Natural Earth GeoJSON (`10m` / `50m`) projected into map or specimen space | Hand-drawn approximate blobs or stylized potato polygons |
| **Routes, arcs, currents & wind flow** | Smooth cubic-spline arcs with tapered glow and animated dashes | Jagged straight-segment polylines or rigid horizontal bars |
| **Real-world objects & historical figures** | Prepared transparent-PNG photographic/illustrated cutouts (`media/images/`) with crisp white die-cut stroke and grounded shadow | Hand-coded primitive SVG clipart (triangle ships, circle-and-line people, boxy appliances) |
| **3D Blueprint subjects (World B)** | Real GeoJSON silhouettes, white-outlined circular map medallions, or prepared cutouts placed over the tilted 3D blueprint plane | Bare untextured 3D cubes, bars, or cylinders |
| **Heatmaps, ocean plumes & anomalies** | Authentic scientific rasters (NOAA/NASA) or SkSL isoline contour fields | Blurred solid-color `<ellipse>` or `<circle>` blobs |
| **Closing beat (Q4 Calm Climax)** | Full live cartography settling calmly (with optional optical bokeh behind clean borderless typography or regional master labels) | Dark SaaS/HUD modal boxes, status pill headers, or subscribe/CTA cards |

---

## Anti-Slop Boundaries & Pre-Ship Visual Craft Gate

Hard bans across every Geoverum Episode:

- No talking-head presenter cutouts, webcam overlays, or generic stock-video b-roll filler.
- No flat solid-color vector maps or pale ungraded Natural Earth rasters in modern scenes.
- No hand-coded primitive SVG clipart props, approximate continent blobs, or jagged straight-segment routes.
- No blurred solid-color ellipses impersonating scientific heatmaps, SST plumes, or weather anomalies.
- No untextured plain 3D box/cylinder primitives on the Blueprint stage.
- No boxed subtitle pills, dark SaaS/HUD modal cards, decorative top status badges, or static slideshow holds.
- No blank fade-ins, unmotivated raw jump cuts, or linear robotic pans.
- No unverified territorial boundaries, misleading truncated scales, or subscribe/CTA outros.

Before accepting any rendered strip or keyframe as finished (in addition to `inspect --fail-on warning`), pass this 5-point **Visual Craft Gate** directly on full-resolution PNGs:

1. **Cartographic richness:** Do oceans read deep midnight-teal with visible bathymetry and crisp terrain relief (not washed-out gray-blue), with smooth feathered polar edges?
2. **Zero clipart test:** Would any single prop, continent, or heatmap look out of place next to a broadcast documentary atlas? If it reads as geometric clipart or blurred ovals, replace it with a real GeoJSON silhouette, SkSL field, or prepared cutout asset.
3. **Organic geometry & pins:** Are every route/arc smoothly curved and every leader line pin-locked to its real geographic coordinate throughout camera motion?
4. **Zero UI chrome leakage:** Are closing frames and overlays free of dark SaaS modal boxes, decorative badges, and oversized muddy neon ellipses?
5. **Safe-band & breathing room:** Do all primary labels stay strictly inside `y = 25–75%` with zero collisions and clean separation above the `y = 71.8%` bare lower-third subtitle?

---

## Show Package Promotion Rule

- Start every topic-specific illustration, custom actor, or one-off gimmick inside `productions/geoverum/<episode>/src/`.
- Promote a graphic into `brands/geoverum/kit/` only when **2 or more Episodes** genuinely reuse the same visual pattern—and generalize it with typed configuration structs and composable slots (never hardcode single-Episode copy or topic-specific icons).
- Keep brand-neutral math, shaders, 3D camera rigs, and unstyled SVG primitives in `studio/fframes-studio-kit/`.
