# Geoverum — Directing Guide

Creative, visual-storytelling, and camera-directing playbook for **Geoverum** (`1080×1920 @ 30 FPS`). All machine-enforced contracts (format, loudness, WPM, subtitle word bounds, beatboard requirements, stroke cap `<= 2.5 px`, motion-energy floors, and Visual Ledger vocabulary) live in [brand.json](brand.json). Reusable Show Package primitives live in [kit/](kit/).

---

## Core Directing Philosophy: Why Geoverum Feels Alive

Geoverum is **Kinetic Cartography + Concrete Physical Visual Metaphors + Map-Integrated Hero Typography**—never a narrated slideshow or infographic dashboard.

- **Low hard cuts (`0–6`) never means a static camera.** A 65–80 second Geoverum short packs **25–40 distinct visual beats** (`1.4–2.6 s` median, hard cap `3.5 s` per beat) linked by continuous 3D-tilted map glides, zoom-dives, whip-pans, layer morphs, and physical prop cutaways.
- **Every 1.5–2.5 s spoken clause needs a concrete visual reason.** Never leave the camera sitting flat over an unchanging map or freeze on a blue diagram slide while the narrator talks. If you cannot name the physical metaphor, geographic motion, or prop reaction for a beat, rewrite the beat before writing Rust.
- **Cold open on frame 0:** Start immediately on live graded satellite cartography with the first visual event or camera move landing within `0.3–0.7 s`. Close on a calm, unmistakable visual thesis over live cartography—zero subscribe/CTA outro.

---

## Mandatory Two-Stage Production Workflow

Never jump straight from a narration track into Rust scene code. Separate **Directing** from **Implementation** so the coding pass executes a concrete shot list with the same precision as a 1:1 reference recreation:

1. **Transcribe & Align First:** Extract acoustic word-level timestamps and run `voice_align.py --brand geoverum` (`155–200 WPM` guardrail, `1–4 words` per bare subtitle cue, `-4f` visual anticipation anchors). Never use uniform timing interpolation.
2. **Verify Real Geography & Unspoken Context:** Look up exact lat/lon coordinates, neighboring borders, dual-unit conversions (`km` + `mi`, `m` + `ft`), historical dates, and human-scale comparators (landmarks, country/continent overlays). Never approximate borders or invent numbers.
3. **Lock the Pre-Code Director's Beatboard (`docs/episode_blueprint.json`):** Before writing any Rust scene, author a 1:1 beat-by-beat shot list where every beat (`<= 3.5 s`, no consecutive static holds) declares:
   - `av_script` row (exact spoken phrase + concrete visual action)
   - `visual_metaphor` (the physical/cartographic reason this beat exists)
   - `camera_move` (`dive_zoom`, `tilted_orbit`, `lateral_glide`, `pull_out_reveal`, `whip_pan`, `bokeh_cutaway`, or closing `settle_hold`)
   - `typography_role` (exact functional role from the Typography table below — default to minimal `0°` map labels or physical visual props with **no** headline banner; cap standalone hero display titles at `<= 2` per episode)
   - `asset_refs` (every real GeoJSON polygon and transparent PNG prop used in the beat)
   - Validate immediately with `just from-spec <episode>` and `just ledger-check <episode> geoverum`.
4. **Hybrid Media-First Asset Prep (`data/` & `media/`):**
   - **Territories vs Cities (Scale Honesty):** Extract real Natural Earth (`10m`) or OSM GeoJSON polygons into `data/` ONLY when the narration refers to that country, state, province, or sea (e.g., `"Western Europe"`, `"Greenland"`, `"Caspian Sea"`). **Never shade an entire province or country block (like rectangular Alberta or the whole UK) when the narration is about a single city (`Calgary`, `London`, `Vancouver`).** Represent cities with crisp glowing pinpoints, rings, geodesic lines, and bespoke visual props/dioramas. **Never draw 4-corner rectangles for real territories.**
   - **Physical Metaphor Props:** Source or generate bespoke visual props (padlocks, salt shakers, analog clocks, thermometers, illustrated street/weather vignettes, landmarks, power stations, mountains, icons) as clean **transparent-alpha PNGs** into `media/`.
   - Validate all declared assets pre-code with `just asset-gate <episode> geoverum`.
5. **Execute Rust Scenes & Verify Against Hard Gates:** Implement the approved beatboard faithfully in Rust, inspect contact sheets and full-res keyframes visually, then pass `inspect --fail-on warning`, `studio-qc --brand geoverum`, and `telemetry-gate` / `analyze-reference --gate-mp4 --brand geoverum`.

---

## Visual Worlds & Cutaway Stages

Anchor **70–95%** of runtime in **World A (Modern Satellite Atlas)** and transition into secondary stages only when a specific beat earns it:

| World / Stage | When to Use | Visual Grammar |
| --- | --- | --- |
| **World A — Modern Satellite Atlas** | Primary continuous-camera storytelling spine | Deep midnight-teal bathymetry (`#083848`–`#091B27`) over `#4A86A6` raw ocean backing (preventing black pull-out edges) paired with sunlit natural terrain relief (rich ochre deserts, olive forests, crisp snow) and subtle atmospheric clouds/terrain watermarks. Highlight real GeoJSON territories via (a) 5-frame bright-white flash settling into translucent tint + `2.2 px` white border, or (b) transparent `60°` diagonal white hatch + outer bloom. |
| **World B — 2D Geological / Depth Cross-Section** | Depth, elevation, or physical scale comparisons | Paper-grain textured 2D cutaway (sky + layered depth blues + ochre seabed profile) with a vertical white dot-ended measurement rod, `#FFEE00` dual-unit readout, and a pure-white human-scale landmark silhouette (e.g., Burj Khalifa). **Never replace this with a static flat PowerPoint grid slide.** |
| **World C — Historical Atlas & 35mm Archive** | Treaties, wars, colonies, historical splits | Entered via 15–25f 35mm sprocket rewind or whip-pan blur with bold white year anchor (`1606`, `1863`). Muted-teal sea (`#557D78`), warm tan neutral land (`#AE9E7A`), inked crimson (`#9E2525`) & steel-blue (`#2C587C`) faction fills, archival photo cutouts, and optional historical character skits only when the script features human dialogue. |
| **Optical Bokeh Prop Cutaway** | Pivotal clock, date, lock, or physical object beats without losing map continuity | Blur the live map underneath into heavy optical bokeh while a crisp physical prop (analog clock, padlock, split-flap schedule board) slides cleanly into center frame, performs its beat, and exits downward back into sharp cartography. |
| **Crimson Isolation / Blocked Route** | Landlocked status, border refusal, severed links | Deep crimson isolation wash with glowing red shoreline rim (`#E51924`), or dashed white routes halted by glowing crimson `X` badges. |

---

## Camera Choreography & Beat Rhythm

- **Continuous 3D-tilted cartographic presence:** Use subtle perspective tilt (`63°–66°` elevation, gentle roll `-4°..+3°`, logarithmic zoom curves) and purposeful travel across macro (continent/ocean) → meso (region/border) → micro (strait/city/island) → macro synthesis. Avoid lifeless flat 2D box pans.
- **Kinetic floor, zero dead air:** Keep visual motion actively breathing across beats (target `motion_mad_mean >= 7.0`, `motion_mad_median >= 2.5`, `low_motion_pct <= 42%`, and **never hold a static visual frame for `> 5.5 s`**). Even during calm explanatory beats, animate map drift, polygon highlights, arrows, or layered prop entrances.
- **Motivated transitions (no random slideshow cuts):**
  - **8-frame pure-white vertical wipe bar (`28 px`):** Sweep L→R or R→L to morph historical borders into modern states without cutting.
  - **4–8f horizontal whip-pan or 5f radial zoom-blur:** Leap between distant regions, cutaways, and eras.
  - **15–25f 35mm vertical sprocket rewind:** Jump backward into historical chapters.
- **4-Quartile Breathing Wave:**
  - **Q1 Opening Hook:** Cold open on frame 0, visual event within `0.3–0.7 s`, rapid visual intrigue.
  - **Q2 Baseline Mechanism:** Establish normal geography or rules clearly via real territories and clean comparisons.
  - **Q3 Kinetic Escalation:** Layer paradoxes, physical props, cross-sections, multi-region roll-calls, and bold map typography.
  - **Q4 Calm Thesis Payoff:** Pull out or settle smoothly over live cartography with a single crisp thesis visual (`1.5–3.0 s` settle), zero CTA.

---

## Typography, Stroke & Callout Hierarchy

**Hard brand invariants:**
- Every text outline stays strictly **`<= 2.5 px`** (enforced in `brand.json` and `kit/` tests). Rely on soft grounded drop shadows and clean contrast.
- **Strictly `0°` Horizontal Text Default:** All titles, cutaways, callouts, city labels, and metrics render **dead straight (`0°`)**. Never randomly tilt headlines (`-2°`, `-5°`, `-16°`) in flat 2D cutaways, bokeh stages, or standard map views. Rotation is permitted *only* when aligning a short vector readout directly along an angled distance beam (`2,440 km`) or an actual 3D-tilted ground plane.
- **Show, Don't Banner-Spam (`<= 2` Hero Display Titles per Episode):** Across an entire 60–80 s short, use at most **1–2 large display headlines** (strictly for a twist reveal or historical year anchor like `Caspian Lake` or `1815`). For 85%+ of beats, let physical props, illustrated vignettes, animated map layers, and small restrained `0°` map labels tell the story with **zero** floating title banner.

| Role | Font & Weight (in `MANIFEST.json`) | Size (`1080×1920`) | Treatment & Placement |
| --- | --- | --- | --- |
| **Lower-Third Subtitle** | `Roboto` Medium (`500`) | `54 px` | Pure white `#FFFFFF`, hairline dark edge (`<= 2.4 px`) + soft drop shadow, **zero box/pill**. Centered at `y = 72.1%` (`1385 px`), `1–4 words` per cue, 3-frame (`0.10 s`) fade. Pause automatically during dialogue skits. |
| **Sparse Hero Twist / Year Anchor** | `Montserrat` ExtraBold / Black (`800–900`) | `72–140 px` | Pure white or two-tone `#FFEE00` + white, soft drop shadow, **strictly horizontal (`0°`)** (`1606`, `1815`, `Caspian Lake`). **Cap at `<= 2` beats per episode**—never slap giant yellow titles onto every beat. |
| **Clean Floating Place / Region Label** | `Montserrat` Bold / ExtraBold (`700–800`) | `30–46 px` | Crisp horizontal (`0°`) floating white label with soft shadow and optional cyan glow (`#2AA8FF` for seas) (`Calgary`, `London`, `Vancouver`, `Black Sea`, `Russia`). **Small, restrained, cartographic—never oversized banners and never dark-glass pills for place names.** |
| **Strikethrough Twist Headline** | `Montserrat` Black (`900`) | `78–100 px` | Horizontal (`0°`) white prefix with `#2AA8FF` cyan bloom; struck word shifts coral-pink under a glowing `#E51924` white-cored slash, morphing into `#FFEE00` truth word (`Caspian Sea` → `Caspian Lake`). |
| **Hairline Pin Callout** | `Montserrat` Bold (`700`) | `32–42 px` | Clean horizontal (`0°`) white text + `1.8 px` straight or bent-elbow hairline ending in a glowing pinpoint dot (`Tristan da Cunha`, `Saint Helena`, `Bosphorus`, `Calgary`, `London`). |
| **Compact Dark-Glass Time / Value Pill** | `Inter 24pt` Bold (`700`) | `30–38 px` | Translucent charcoal `#0D151C` (`84%` opacity, `1.5 px` subtle rim), auto-sized, `0°` horizontal. **Strictly reserved for compact clock times or inline values (`10 AM`, `+5°C`, `-20°C`, `2,010 mi`)—never spammed on city or scientist names.** |
| **Color-Rimmed Category Pill** | `Montserrat` ExtraBold (`800`) | `32–40 px` | Zone-matched solid fill, `1.5 px` white rim, auto-sized, `0°` horizontal (`UTC-8`, `MINES`, `FARMS`). |
| **Distance Beam & Depth Readout** | `Montserrat` Black (`900`) | `38–58 px` | `#FFEE00` numerals + white units (`2,440 km`, `2,810 ft (857 m)`, `3,363 ft (1,025 m)`). Keep horizontal (`0°`) in cutaways; align along the line *only* on diagonal map distance beams. |
| **Organic Italic Annotation & Arrow** | `PT Serif` Italic or `Instrument Serif` Italic (`400 italic`) | `40–52 px` | Horizontal (`0°`) white or sky-blue `#5AA2F5` italic note with soft shadow paired with a `3 px` white quadratic curved open-chevron arrow (`Paratethys`, `Tristan da Cunha`, `William Glass`). |

---

## Narration-to-Visual Directing Rules

1. **4-Frame Visual Anticipation (`-133 ms`):** Trigger every territory flash, distance beam, prop entrance, strikethrough, and camera swoosh ~4 frames before its anchor keyword lands.
2. **Literalize Spatial & Physical Verbs:**
   - *"zoom in / deep inside"* → logarithmic dive-zoom with cloud parallax into real coastline.
   - *"separated by / stretches / distance"* → glowing distance beam or double-headed span arrow with rotated dual-unit readout.
   - *"split / broke away / divided"* → glowing fissure/crack line, contrasting faction fills, or physical impact prop splitting the real polygon.
   - *"landlocked / refused / blocked"* → golden/red padlock prop slamming onto target, glowing crimson `X` badges, or crimson isolation wash.
   - *"deeper than / larger than"* → 2D cross-section cutaway with pure-white landmark silhouette, or real translucent GeoJSON area overlay.
3. **Clean Visual Composition:** Keep `<= 3` focal labels active inside `y = 22–75%`, clear expired overlays cleanly before the next beat, keep `y = 72.1%` reserved exclusively for bare lower-third subtitles, and never repeat the same beat mechanic back-to-back.
4. **Audio Integration:** Pair the VO with a deeply ducked music bed (`-21` to `-31 dB` contrast) and tactile punctual SFX (`~2–3/sec`: clicks, map whooshes, pops, locks, ticks) mastered to `-14.0 LUFS` (`[-16.0, -12.0]` hard corridor, `<= -1.0 dBTP`).

---

## Canonical Visual Ledger Vocabulary

When populating `visual_signature` in `docs/episode_blueprint.json`, use only canonical tokens declared in [brand.json](brand.json) so variety tracking stays accurate:

- **`hook_mechanic`:** `pinch_dive_zoom`, `strikethrough_myth_bust`, `border_split_impact`, `meridian_sweep_reveal`, `territory_flash_paradox`, `scale_overlay_shock`
- **`pacing_archetype`:** `front_loaded_wave`, `kinetic_escalation`, `historical_rewind_arc`, `dual_region_pingpong`
- **`structural_motif`:** `continuous_atlas_glide`, `depth_cross_section`, `bokeh_prop_cutaway`, `faction_color_flood`, `landlocked_crimson_isolation`, `historical_character_skit`

---

## Pre-Ship Visual Craft Gate & Promotion Rule

Before considering any Geoverum episode complete, verify on full-resolution `1080×1920` contact sheets & keyframes (alongside `just from-spec`, `just asset-gate`, `inspect --fail-on warning`, `studio-qc`, and `telemetry-gate`):

1. **Real Geography Only:** Zero rectangular/boxy territory placeholders; rich midnight-teal bathymetry and natural sunlit terrain relief.
2. **Concrete Visual Storytelling:** Every 1.5–3.5 s beat has a justified visual metaphor or physical prop; zero prolonged static blueprint/infographic slides.
3. **Map-Integrated Typography:** Zero comic strokes (`<= 2.5 px`), zero pill-box overflow, zero dark-pill spam on city/person labels, and zero subtitle collisions at `y = 72.1%`.
4. **Kinetic Continuity:** Smooth tilted camera choreography passing all motion-energy floors (`motion_mad_mean >= 7.0`, `motion_mad_median >= 2.5`, `low_motion_pct <= 42%`, `max_static_run_s <= 5.5 s`).
5. **Show Package Promotion:** Keep one-off episode props local to `productions/geoverum/<episode>/src/` and `media/`; promote a graphic to `brands/geoverum/kit/` only once reused across 2+ episodes in parameterized form.
