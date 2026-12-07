# Rights Clearance, Multi-Format Reframing & Accessibility

Use this reference before final delivery to verify legal/IP clearance, produce multi-aspect
social/broadcast masters, prepare clean-feed localization passes, and verify typography/color
accessibility.

## 1. Rights, Licensing & Fact-Check Gate (`studio/pipeline/rights_audit.py`)

Create `docs/rights_manifest.json` conforming to `studio/schemas/rights_manifest.schema.json`
and run the automated pre-publish audit:

```bash
python3 studio/pipeline/rights_audit.py productions/<ep>/docs/rights_manifest.json \
  --json-out productions/<ep>/output/rights_audit.json
```

Or via `just rights-audit <episode>`. The auditor verifies:
- **Fonts:** every declared font family matches `assets/fonts/MANIFEST.json` (SIL OFL) or
  supplies explicit `commercial_receipt` / `license_receipt` proof.
- **Cartography / Datasets:** every map dataset matches `assets/maps/CREDITS.json` and records
  required on-screen credits (`credit_on_screen`).
- **Music & SFX:** `sync_cleared`, `master_cleared`, and `content_id_status` clearance.
- **Archival & Footage:** `license_type` (`public_domain`, `creative_commons`, `licensed`,
  `fair_use`) and mandatory `attribution` text.
- **Compliance:** `chain_of_title_owner`, `pii_and_trademark_cleared`, and `fact_checks`
  citations (`verified`, `source_url`, and `geopolitical_borders_verified` when present).

## 2. Multi-Format Reframing & Safe Zones (`fframes_studio_kit::layout`)

Author layout coordinates normalized to composition safe zones rather than hard-coding pixel
offsets for a single canvas:

- `AspectProfile::{Landscape16x9, Portrait9x16, Square1x1, Portrait4x5}` resolves target
  canvas safe margins via `SafeZone::for_aspect(profile, width, height)`.
- `ModularGrid` computes consistent column/gutter/baseline coordinates across aspect ratios.
- `reframe_normalized_point(nx, ny, safe)` keeps focal subjects inside the active safe zone
  when exporting 16:9, 9:16, 4:5, and 1:1 derivatives from one Rust crate.
- `FrameTrace` + `LabelTrace` emit per-frame JSONL telemetry for automated safe-zone and
  overlap verification.

## 3. Localization, Clean Feeds & Typography Accessibility (`fframes_studio_kit::typography`)

- **Clean-feed (textless) masters:** wire `RenderPass::from_env()` so `clean_plate` suppresses
  burned-in titles/subtitles and `overlay_alpha` isolates text/graphics onto Straight Alpha
  ProRes 4444 — enabling rapid translation without re-rendering heavy 3D/map layers.
- **i18n text expansion buffer:** size title boxes and lower-thirds with
  `i18n_expanded_width(base_width_px)` (+30% width margin for German/French/Indonesian copy).
- **Balanced line wrapping & contrast:**
  - `rag_wrap_lines(text, max_chars, max_lines)` avoids single-word orphan lines.
  - `contrast_ratio(fg, bg)` enforces WCAG 2.1 contrast (`>= 4.5:1` body, `>= 3.0:1` large
    display text); pair light type over busy video with `render_gradient_scrim(...)`.
  - `is_palette_colorblind_safe(&palette, min_delta_e)` runs Viénot CVD simulation
    (`CvdKind::{Protanopia, Deuteranopia, Tritanopia}`) to ensure categorical chart/map colors
    remain distinguishable for color-vision-deficient viewers.
- **Broadcast subtitles & SDH:** validate localized `.vtt`/`.srt` tracks with
  `voice_align.py --broadcast-mode` (17–20 CPS reading speed, 2-line limit, shot-change snap,
  and `[SFX]` / `[music]` SDH cues).
