# Geoverum — Directing Guide

Creative, typographic, and visual-directing playbook for **Geoverum** (`1080×1920 @ 30 FPS`). Machine-enforced delivery contracts (format, loudness, WPM, lead/prelap, and Visual Ledger thresholds) live in [brand.json](brand.json). Reusable Show Package primitives live in [kit/](kit/).

---

## Editorial Voice & Audience

- **Audience:** Curious global viewers on 9:16 short-form platforms drawn to geography mysteries, border paradoxes, time-zone quirks, historical territorial splits, remote islands, and earth-science scale explainers.
- **Voice:** Crisp, clear, and gently wry spatial-geography and history storyteller (`165–195 WPM` sweet spot; `155–200 WPM` guardrail).
  - Cold-open on frame 0 directly over live shaded-relief cartography and deep-teal bathymetry (no intro bumper, no fade from black).
  - Establish baseline geography or normal rules visually before revealing the anomaly, contradiction, or historical turning point.
  - Pair every spoken beat with tactile, punctual sound design (~2.7 SFX transients/sec: subtle clicks, mechanical ticks, map whooshes, pops, padlocks, chimes) over a deeply ducked music bed (`-21` to `-31 dB` voice-bed contrast, `-14.4 LUFS` integrated).
  - Close on a calm, unmistakable visual thesis payoff (or brief deadpan visual gag over calm cartography) with zero subscribe/CTA outro.

---

## Visual Worlds & Cutaway Stages

Use **World A (Modern Satellite Atlas)** as the continuous home canvas (`70–95%` of runtime) and shift into secondary worlds strictly for narrative clarity:

| World / Stage | Role | Visual Grammar |
| --- | --- | --- |
| **World A — Modern Satellite Atlas** | Primary continuous-camera storytelling canvas | Deep midnight-teal bathymetry (`#083848`–`#091B27`) paired with sunlit natural terrain relief (rich ochre deserts, olive-green forests, crisp snow peaks) and subtle ~25%-opacity wide-tracked terrain country watermarks (`CANADA`, `USA`). Highlighted regions preserve underlying relief via translucent color tints + crisp `2–2.5 px` white borders, `60°` diagonal white hatch + matching outer bloom, or a 5-frame bright-white flash settling into frosted white highlight. High-latitude zoomed-out edges frame cleanly against a royal-blue blueprint top strip separated by a `3 px` white border line. |
| **World B — Blueprint & 2D Textured Cross-Section** | Scale benchmarks, elevation/depth comparisons, and structural profiles | Either royal-blue radial-vignette engineering grid (`#1772C4`→`#063164`) for specs/lineups OR paper-grain textured 2D geological/bathymetric cutaway (`sky` + layered depth blues + ochre seabed slopes) with a vertical white dot-ended measurement rod, yellow dual-unit odometer (`3,363 ft / (1,025 m)`), and pure-white landmark silhouette (`Burj Khalifa`) for instant human-scale parity. |
| **World C — Historical Atlas & 35mm Archive** | Past-tense treaties, wars, colonies, and historical proof | Entered via vertical scrolling 35mm sprocket rewind (rounded white sprockets, subtle edge lettering, purple/warm archival wash, bold white geometric sans year `1815`) or whip-pan blur. Vintage political atlas uses dusty-teal ocean (`#557D78`), warm tan neutral land (`#AE9E7A`), crimson (`#9E2525`) & steel-blue (`#2C587C`) inked faction fills, teardrop photo map pins, and optional archival/illustrated cutouts. |
| **Optical Bokeh Prop Cutaway** | Pivotal clock/date/object moments without breaking map continuity | Keep the live map underneath at heavy Gaussian bokeh blur while a crisp foreground physical/skeuomorphic graphic (e.g., analog clock with `"November 1"` date window) slides into center frame, executes its beat, and exits downward back into sharp focus. |
| **Crimson Landlocked / Blocked Isolation** | Emphasizing denial, border refusal, or severed links | Wash surrounding terrain in deep crimson-maroon isolating a bright blue target with a glowing red shoreline rim, or fire dashed white routes blocked by glowing crimson `X` badges and radial red warning glow. |

---

## Camera Grammar & Pacing Rhythm

Calibrated across Geoverum's 30 FPS corpus (`67–85 s` typical short; `15–30 s` compact micro-explainer scales proportionally):

- **Continuous single-take bias:** Default to **0–4 hard cuts** across an entire short. Let logarithmic camera glides, swoops, and pull-outs carry the viewer geographically from macro (EWS continent/ocean) → meso (WS region/border) → micro (CU strait/city/island) → macro synthesis.
- **Motivated era & world transitions:**
  - **8-frame vertical white wipe bar (`~28 px` pure `#FFFFFF`):** Sweep cleanly R→L or L→R to morph political/historical map states into modern borders without cutting.
  - **5-frame radial zoom-blur or 4–8f horizontal whip-pan blur:** Jump between ground-level scenes, paleogeography eras, or cross-sections back to live satellite maps.
  - **15–25f 35mm vertical sprocket rewind:** Enter historical flashbacks with a bold white sans year anchor.
- **Motion mix & stability:**
  - **Calm hold:** `50–62%` (rock-steady hold jerk `<= 0.04`).
  - **Slow living drift:** `23–33%` (median camera speed `0.4–1.0 px/f`, p90 `8–10 px/f`).
  - **Fast motivated swoosh:** `13–20%` (peak `15–75 px/f`, roll cap `<= 6.5–7.0°/s`).
- **Pattern interrupt cadence:** `1.7–2.4 s` median (`16–26` interrupts/min) with a **front-loaded breathing wave**:
  - **Q1 Opening Hook:** Cold open on frame 0; first graphic, vignette, or camera move lands within `0.3–0.7 s` (`~28–33` interrupts/min).
  - **Q2 Clarity Breath:** Steady baseline geography or normal rule explanation (`~15–25` interrupts/min, `~65%` calm hold).
  - **Q3 Kinetic Escalation:** Paradoxes, multi-region roll-calls, economic/physical evidence (`~25–28` interrupts/min).
  - **Q4 Calm Thesis Climax:** Slows to `~7–17` interrupts/min with `60–73%` calm hold and a clean 1.5–3 s closing settle — zero CTA.

---

## Typography, Stroke & Callout Hierarchy

Every text treatment has a strict functional role. **Never apply chunky comic-book thick black outlines** to subtitles or map callouts — Geoverum's signature polish comes from sleek contrast, soft drop shadows, and translucent dark-glass backing:

| Element | Font & Weight | Size (`1080×1920`) | Color, Stroke & Shadow | Usage & Placement |
| --- | --- | --- | --- | --- |
| **Lower-Third Subtitle** | `Roboto` Medium (`500`) | `54 px` | Pure white `#FFFFFF`, sleek hairline dark outline (`~2.2 px`, `82%` opacity) + soft grounded drop shadow; **zero box/pill**. | Centered horizontally at baseline **`y = 72.1%` (`1385 px`)**, 1–4 words per cue, 3-frame (`0.10 s`) ease fade. **Automatically pause** during floating character dialogue skits. |
| **Display & Historical Year** | `Montserrat` ExtraBold / Black (`800–900`) | `72–170 px` | Pure white `#FFFFFF` (or two-tone `#FFEE00` accent + white), **soft drop shadow** (`feDropShadow`), zero heavy outline. | Cold-open titles (`Middle of Nowhere`), era anchors (`1815`, `1606`, `1863`), event titles (`Civil War / (1861-1865)`), stacked emphasis (`LARGEST lake / by surface area`). |
| **Strikethrough Twist Headline** | `Montserrat` Black (`900`) | `78–104 px` | White prefix with soft cyan bloom (`#2AA8FF`); struck word shifts coral-pink with glowing crimson-rimmed white slash bar, morphing into vivid yellow `#FFEE00` truth word. | Myth-busting & paradox reveals (`Caspian Sea` → `Caspian Lake`). |
| **Dark-Glass Map Pill** | `Montserrat` / `Inter 24pt` Bold (`700–800`) | `30–40 px` | Translucent charcoal `#0D151C` (`78–84%` opacity, `rx = 9`), optional `1.5 px` translucent white rim, optional downward notch or concentric white map pin dot. | City pins (`Calgary`, `Vancouver`), province labels (`Alberta`), and meridian-tilted time/value badges (`10 AM`, `9 AM`). |
| **Color-Rimmed Category Pill** | `Montserrat` ExtraBold (`800`) | `34–42 px` | Vibrant zone-matched fill, `rx = 8`, crisp `1.5 px` white border, soft shadow, crisp white text. | Categorical map tags (`UTC-8`, `UTC-5`) and compact icon ribbon tags (`MINES`, `FARMS`). |
| **Hairline Pin & Two-Tone Territory Label** | `Montserrat` Bold / ExtraBold (`700–800`) | `36–52 px` | White or two-tone modifier (`North` yellow + `Dakota` white) with soft drop shadow, thin `1.8 px` straight or bent-elbow white hairline ending in a crisp white or red-centered dot. | State/strait/island annotations (`Bosphorus`, `West Virginia`, `Tristan da Cunha`). |
| **Parallel Metric & Odometer** | `Montserrat` Black (`900`) | `46–72 px` | Vivid yellow `#FFEE00` numerals + white units (or silver-white along cyan beam, or dark `#22262B` on tilted `#FFEE00` counter ribbon). | Rotated parallel to glowing distance beams (`2,440 km`), double-headed span arrows (`745 mi / 1200 km`), or dark mid-line pills (`2,010 mi`). |
| **Organic Annotation & Curved Arrow** | Italic Sans / Hand-lettered | `42–56 px` | Crisp white or sky-blue `#5AA2F5`, soft shadow, paired with a `3 px` white quadratic curved arrow + open-chevron tip. | Paleogeography (`Paratethys`), island titles (`Tristan da Cunha`), historical notes, and playful callouts (`People... HERE?!`). |

---

## Audio-Only Pre-Production & Fact Research Protocol

When given only a narration audio file without a storyboard or directing notes, treat the voiceover as the primary timeline and execute this research-and-directing sequence before writing scene code:

1. **Transcribe & Word-Level Align First:** Listen directly to the audio to lock editorial phrasing and verify proper-noun spelling, then extract acoustic word-level timestamps via local `faster-whisper` (or any word-level STT / forced aligner via `voice_align.py --aligner-cmd`) → `studio/pipeline/voice_align.py --brand geoverum` to check WPM (`155–200 WPM`), identify natural breath pauses, and compute `-4f` (`-133 ms`) visual anticipation anchors. Never use uniform timing interpolation.
2. **Research Unspoken Geographic, Historical & Scale Facts:** Verify and enrich every implied spatial or historical claim before designing visuals:
   - Exact latitude/longitude coordinates for all named or implied places, islands, straits, and borders.
   - Real contextual anchors omitted from the script (e.g., exact nearest landmasses/cities, bordering countries, meridian longitudes, elevation/depth figures, or treaty years) so the map tells a richer story than literal caption illustrations.
   - Verified dual-unit conversions (`km` + `mi`, `m` + `ft`) and real-world scale comparators (`Burj Khalifa`, country/continent GeoJSON overlays) whenever the narrator cites distances, sizes, or depths.
   - Never guess coordinates, territorial shapes, historical border dates, or quantitative stats.
3. **Acquire Real Cartographic & Visual Assets:** Locate exact features in `assets/maps/vector/10m/` (`countries`, `lakes`, `marine_polys`, `states_provinces`), bake a seamless conformal Web Mercator basemap centered to avoid antimeridian seams (or fetch regional Sentinel-2 / Blue Marble mosaics via `studio/tools/cartography/fetch_hd_map.py` for close-ups tighter than `~40°` span), and prepare clean silhouettes or props.
4. **Draft the 4-Quartile Directing Blueprint & Check Visual Memory:** Map the aligned transcript onto Q1 Hook → Q2 Baseline → Q3 Paradox/Escalation → Q4 Calm Thesis, assign World A as the continuous camera spine with secondary worlds/cutaways only where narratively earned, rotate beat mechanics from the Narration-to-Visual rules below, and check `visual_ledger.jsonl` (`just ledger-check`) so the opening treatment and accent choices stay fresh against recent episodes.
5. **Complete Sound Design & Ship Gates:** Pair the supplied VO with a `-21` to `-31 dB` ducked underscore bed and punctual tactile SFX aligned to `-4f` visual beats (`-14.4 LUFS` integrated, `<= -1.0 dBTP`), then verify full-resolution renders against `inspect --fail-on warning`, `studio-qc --brand geoverum`, and `analyze-reference --gate-mp4 --brand geoverum`.

---

## Narration-to-Visual Directing Rules

1. **4-Frame Visual Anticipation (`-133 ms`):** Trigger every territory flash, callout pill, distance beam, strikethrough, and camera move ~4 frames before its spoken keyword lands so picture leads speech naturally.
2. **Literalize Spatial & Physical Verbs:**
   - *"zoom in"* → pinch/logarithmic cloud dive into island or city.
   - *"separated by / stretches"* → glowing distance beam or double-headed span arrow with rolling dual-unit odometer + glowing meridian angle arc (`27.5°`).
   - *"split / broke away"* → physical dark rift slicing the map, fiery glowing border seam, or contrasting Union/Confederacy color floods.
   - *"landlocked / refused / decided not to switch"* → golden/red padlock slamming onto map or clock face, glowing crimson `X` badges, or dark crimson isolation mask.
   - *"twice the size / taller than"* → hatched circular radius + real translucent GeoJSON overlay (`Europe`) or 2D depth cross-section with pure-white landmark silhouette (`Burj Khalifa`).
3. **Never Stack Competing Focal Points:** Keep `<= 3` active visual channels simultaneously inside the middle vertical safe band (`y = 22–75%`), clearing expired props cleanly before introducing the next beat, and keeping `y = 72.1%` reserved exclusively for bare lower-third subtitles.
4. **Rotate Beat Mechanics:** Never repeat the exact same graphic reveal back-to-back; alternate across 5-frame white territory flashes, diagonal hatch + bloom, glowing distance beams, meridian arcs, dark-glass pin pills, curved pointer arrows, strikethrough twists, optical bokeh props, and 8-frame vertical white wipes.

---

## Asset-vs-Code Boundary & Pre-Ship Visual Craft Gate

| Visual Element | Required Medium | Forbidden Fallback |
| --- | --- | --- |
| **Modern & historical basemaps** | Shared Natural Earth shaded relief graded with `geoverum_kit::satellite_atlas_grade()` (backed by a matching `#4A86A6` raw ocean fill `<rect>` before the grading pass so extreme pull-outs never expose black edges), or regional Sentinel-2 / Blue Marble Web Mercator mosaics via `studio/tools/cartography/fetch_hd_map.py` when zooming tighter than `~40°` span | Flat solid-color vector fills, washed-out gray-blue oceans, neon oversaturated terrain, or hard unfeathered polar seams |
| **Countries, states, lakes & islands** | Real Natural Earth GeoJSON (`10m` / `50m`) projected into map coordinates with crisp `2–2.5 px` white strokes | Hand-drawn approximate polygons or potato blobs |
| **Routes, currents & curved pointers** | Smooth cubic/quadratic Bezier arcs with tapered glow, animated dashes, or crisp open-chevron curved arrows | Jagged straight-segment polylines or stiff boxy connectors |
| **Landmarks & real-world objects** | Clean flat architectural silhouettes (`Burj Khalifa`), mechanical vector props (clocks, padlocks, split-flap boards), or prepared transparent-PNG cutouts | Primitive clipart (triangle ships, stick figures) or messy hand-coded faces |
| **Closing beat (Q4 Calm Climax)** | Live cartography settling calmly with clean thesis typography (e.g., glowing title + yellow verdict tag + curved arrow) | Dark SaaS/HUD modal cards, decorative top chrome badges, or subscribe/CTA outros |

Before shipping any render (alongside `inspect --fail-on warning`, `analyze-reference --gate-mp4 --brand geoverum`, and `studio-qc`), verify these 5 gates on full-resolution `1080×1920` PNGs:

1. **Bathymetry & Relief Depth:** Oceans read deep midnight-teal with visible bathymetry and sunlit natural terrain relief (never flat vector or washed-out gray).
2. **Sleek Typography (Zero Comic Stroke):** Subtitles (`54 px` at `y = 72.1%`) and display labels use clean soft drop shadows and hairline outlines — never chunky thick black borders or boxed subtitle pills.
3. **Continuous Flow & Pin Lock:** Camera motion glides smoothly (`hold jerk <= 0.04`) with every hairline leader, dark-glass pill, and glowing node locked tightly to its geographic anchor.
4. **Visual-Narration Anticipation:** Key visuals enter ~3–5 frames ahead of spoken keywords, and lower-third subtitles never collide with map callouts or dialogue bubbles.
5. **Zero Slop / Zero Chrome:** Every graphic directly illustrates a spoken geographic or historical fact; zero filler badges, zero generic clipart, and zero subscribe/CTA outro.

---

## Show Package Promotion Rule

- Keep single-episode bespoke illustrations or one-off props local to `productions/geoverum/<episode>/src/`.
- Promote a graphic to `brands/geoverum/kit/` only when observed across **2 or more Episodes** in parameterized, typed form.
- Keep brand-neutral math, camera rigs, and unstyled shaders in `studio/fframes-studio-kit/`.
