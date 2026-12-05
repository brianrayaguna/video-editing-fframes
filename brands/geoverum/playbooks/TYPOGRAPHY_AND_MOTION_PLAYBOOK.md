# Geoverum Typography, Hierarchy & Motion Timing Playbook

Calibrated from Apple Vision OCR + full 30 FPS photometry across the 20-video reference corpus (**43,744 frames**) and 1:1 Skia glyph verification.

---

## 1. Why Each Typography Choice Exists Across Reference Videos

Typography in Geoverum is never decorative wallpaper—each typographic treatment solves a specific perceptual problem on a `1080×1920` mobile screen:

1. **Territory & Tonal-In-Fill Labels (*Strait of Gibraltar*, *Indonesia 1988*):** On **bright opaque matte territory fills** (solid `#e8962e` / `#8cc4f0`), darker saturated tonal ink (`#b83b0a` / `#1842b8`) fuses text into the landmass like printed atlas ink. On **semi-transparent polygons layered over realistic shaded satellite terrain** (`opacity 0.65–0.75`), dark tonal ink sinks into the relief — use bold pure white (`#ffffff`, `Montserrat Black`) with calibrated soft tinted drop shadow so zone names stay razor-sharp.
2. **Literal Word-Morph & Stretched Pun Typography (*Chile*):** When a word embodies a physical trait or misconception, typography acts out the transformation directly (`Chili → Chile` letter substitution; `LOOOOOONG` repeating glyphs stretching down the coastline; `Deutsch → Dutch` crimson slash & kerning collapse). Viewers grasp the thesis in `< 0.5s` before narration finishes the sentence.
3. **Earth-Plane Tilted & State-Morphing Titles (*Which Country Is Closest to Space*):** Anchoring multi-word hook headlines (`closest to SPACE`) along the tilted 3D earth plane establishes immediate spatial depth. Morphing one word's hue and Deep Glow across three semantic states (**Emerald** `SIMPLE` → **Amber** `SIMPLE?` → **Crimson** `SIMPLE?`) right as the narrator pivots (`"or maybe not"`) makes the emotional subversion physically visible.
4. **Monumental Scale-Shock Counters (*Great Plains*, *Longest Swim*, *USA Population*):** Massive `Montserrat Black 900` numerals (`220,000,000`, `20,000 miles`, `80%`) sized at **`2.7x`–`4.34x`** the subtitle height create visceral awe when contrasted against a tiny map or single silhouette.
5. **Stark Ideological Contrast Labels (*North & South Korea*):** High-contrast opposing labels (`Communism` vs `Capitalism`, `USSR` vs `USA`) use clean white/yellow/red vs blue separation and crisp shadow drop-off—never cluttered multi-line boxes—so geopolitical polarization reads instantly at a glance.
6. **Historical Era Chapter Contrast (*Holland*, *Märket*, *Chile*, *Indonesia 1988*):** Inside historical parchment chapters, ground the parchment sea deeper (`~#506466`) and set archival headings in crisp pure white (`#ffffff`, `Montserrat Black` or `PT Serif Bold`) paired with bright gold (`#ffe680`) or cyan accents — never washed-out cream `#f0e2c2` over pale paper, never horizontal decorative divider lines beneath titles, and never oversized dark blur smudge ovals behind text.

---

## 2. Five-Tier Typography Hierarchy & Optical Contrast Laws

Empirical OCR scale measurements across the 20-video corpus establish clear visual separation rules:
- **Hero-to-Subtitle Scale Ratio:** Median P90 non-subtitle hero height is **`2.70×`** subtitle height (`P10–P90: 1.45× – 4.16×`, peak `4.34×`).
- **Focal Restraint:** Keep **at most 3 focal labels** active per beat (background ambient continent/grid labels capped `<= 6` simultaneous).
- **Zero Cartoon Outlines:** Never wrap text in thick black cartoon strokes (`stroke-width >= 6px`). Separate glyphs from maps via **Tonal-In-Fill**, **Double Soft Tinted Shadow**, **3-Octave Deep Glow**, or **Sharp `rx=0` Highlighter Tape**.

| Tier | Coordinate Plane | Font & Weight | Size (`1080×1920`) | Role & Separation |
| --- | --- | --- | --- | --- |
| **1. Monumental Counters & Scale Shocks** | Screen-Hero or Map-Surface | `Montserrat` Black (`900`) | `170–260px` (`2.8–4.3×` sub) | `80%`, `60%`, `20,000 mi`, `220M`, `1910` |
| **2. Hero Country / Paradox Headlines** | Map-Surface 3D or Screen-Hero | `Inter 18pt` (`800`) or `Montserrat` (`800`) | `92–150px` (`1.9–2.7×` sub) | `Netherlands`, `SPACE`, `ENEMIES`, `NAT` |
| **3. Era Chapters & Vintage Year Stamps** | Historical Atlas Plane | `Montserrat Black` (`900`) or `PT Serif Bold` (`700`) in `#ffffff` + `#ffe680` / cyan accent | `56–150px` | Strictly historical cutaways over darkened sculpted parchment; zero divider rules, zero dark blur ovals |
| **4. Map Ridges, Tonal Polygons & Callouts** | Map-Surface or `AnchoredCallout` | `Inter 18pt` (`800`) / `Montserrat` (`800`) | `36–78px` | Tonal-in-fill, `#ebf832` `rx=0` highlighter tape, 45° leader callouts |
| **5. Editorial Narration Subtitles** | Screen-Space (locked above wipes/vignette) | `Roboto` Medium (`500`, `-0.2px` tracking) | `46–48px` (OCR `48–56px` box) | Locked at **`Y = 71.47%`** (`1372px`) default or `80.75%` (`1550px`) alt-low |

### Subtitle & Phrase Delivery Law (20-Video Calibrated)
- **Narration Speed:** **`180–215 WPM`** (corpus median **`192.5 WPM`**).
- **Phrase Chunking:** **`2–5 words`** per phrase (median **`3.0 words`**, **`1.0s`** dwell). Break strictly at spoken clause boundaries; zero trailing periods.
- **No Ghosting:** Fade in over `3–4 frames` (`100–133ms`), replace with `0-frame` hard cut.

---

## 3. How Typography Fuses Physically with Geography

1. **Territory Labels:** Use dark tonal-in-fill ink (`#b83b0a` on opaque `#e8962e`, `#1842b8` on opaque `#8cc4f0`) strictly on bright opaque matte fills; on semi-transparent polygons over realistic satellite terrain, use pure white (`#ffffff`, `Montserrat Black`) + soft drop shadow for crisp legibility.
2. **Water Labels (`Pacific Ocean`, `Strait of Gibraltar`):** Icy-white (`#e4fcff`) + dark-teal drop shadow (`#043242` @ `0.70`), zero black stroke, line-height `0.92`.
3. **Mountain Ridge Labels (`Rocky Mountains`, `Andes`):** `#ffffff` + thin warm-dark hairline rim (`<= 2.0px`, `#2e2108`) + warm ridge shadow (`#1e1504` @ `0.78`), aligned along ridge tangent underneath clouds.
4. **Native HarfBuzz Kerning & Seam-Locked Suffix Morph Invariant:** Never truncate centered text (`text-anchor="middle"`) with `reveal_prefix` (causes per-frame horizontal jitter), never split multi-word titles (`> 5` chars) into manual per-character advances, and never position morph suffixes (`SIMPLE → SIMPLE?`, `MASSIVE → MASSIVE?`) with narrow fixed character-width multipliers. Always reveal intact `<text>` via sliding `<clipPath>` wipes, estimate display widths proportionally (`estimate_display_text_width`), and lock suffix morphs at a shared seam (`text-anchor="end"` on prefix + `text-anchor="start"` on suffix scaling from its left edge via `render_state_color_morph_title`) so glyphs and punctuation can never collide.

---

## 4. Frame-Exact Animation Timing Matrix (`30 FPS`)

| Animation Event | Direction / Curve | Duration (30 FPS) | Sync Offset vs Spoken Word |
| --- | --- | --- | --- |
| **Visual Anticipation Lead** | Map highlight / camera dive | Starts early | **`-2 to -4 frames` (`-67..-133ms`)** before keyword |
| **Per-Character Scale-Pop (`<= 5` chars)** | `0.0 → 1.0` cubic ease-out | `4f`/char, `1.1f` (`3.0f` acronym) stagger | Land final glyph on keyword |
| **Earth-Plane Tilted Slide-In** | Masked slide along map plane | `12f` (`400ms`) ease-out | `-3f` lead into subject phrase |
| **Fast Hook Z-Slam** | `4.5x → 1.0x` expo ease-out | `12f` (`400ms`) | Contact at `0f` with hero SFX |
| **Documentary Hero Z-Slam** | `4.5x → 1.0x` expo ease-out | `23f` (`767ms`) | Contact at `0f` |
| **3-State Semantic Color Morph** | Green → Amber → Crimson + glow | `10f` (`333ms`) | Triggers on pivot word (`"or maybe not"`) |
| **Editorial Yellow Highlighter Wipe** | Left-to-right `rx=0` clip wipe | `13f` (`433ms`) | Completes right on city/region name |
| **Bent 45° Leader Draw-In** | `stroke-dashoffset` + pop | `5f` (`167ms`) | Completes on noun |
| **Word-Morph / Acronym Expand** | Slash `8f` + close `8f` / Expand `28f` | `16f` / `28f` | Slash on contrast verb; settle on target word |
| **Number Ticker / Icon Wave** | Ease-out count / `1.55x` overshoot | `30f` / `2.2f` step (`18f` settle) | Lands on spoken statistic |
| **Anticipatory Scale-Collapse Exit** | `1.0x → 0.0x` expo ease-in | `5f` (`167ms`) | **`5f` before** camera whip-swoop |
| **Reverse Z-Slam Exit** | `1.0x → 4.5x` expo ease-in | `8f` (`267ms`) | Clears stage right before new beat |
| **Camera Fly-Through Icon Exit** | `1.0x → 6.5x` past lens edge | `15f` (`500ms`) | Synced to forward Z-dive |
