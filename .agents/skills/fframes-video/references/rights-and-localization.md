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
- **Fonts:** every declared font family/file matches `assets/fonts/MANIFEST.json` (SIL OFL /
  cleared license).
- **Cartography / Datasets:** every map file matches `assets/maps/CREDITS.json` and records
  required on-screen credits.
- **Music & SFX:** sync + master clearance status, license proof, and YouTube Content-ID
  whitelist IDs.
- **Archival & Footage:** license type (`public_domain`, `cc_by`, `licensed`, `fair_use`),
  mandatory attribution text, and expiration checks.
- **Compliance:** PII/face/brand-trademark clearance flags and fact-check citations for every
  numerical or historical claim (blocking publication on any unverified claim).

## 2. Multi-Format Reframing & Safe Zones (`fframes_studio_kit::layout`)

Author layout coordinates normalized to composition safe zones rather than hard-coding pixel
offsets for a single canvas:

- `AspectProfile::{Landscape16x9, Vertical9x16, Square1x1, Portrait4x5}` resolves target
  canvas dimensions and platform-safe margins (`SafeZone::for_profile(profile)`).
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
