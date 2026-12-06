# P5: AI Video Authoring Skill Upgrade, Workspace Docs & Brand Drift Cleanup Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Upgrade `.agents/skills/fframes-video/` with progressive-disclosure studio references covering all undocumented native `fframes` capabilities and all 18 studio domains, wire new studio recipes into `justfile` / `README.md` / `AGENTS.md`, and fix every concrete metadata/schema/linter drift found across `brands/geoverum/` and `assets/maps/`.

**Architecture:** Keep `.agents/skills/fframes-video/SKILL.md` concise as a fast routing index that points agents selectively to focused `references/*.md` files (preventing context bloat). Fix all 4 brand/asset drifts cleanly without breaking existing `just studio-test` or `brands/geoverum/` schemas.

**Tech Stack:** Markdown skill documentation, W3C DTCG JSON, JSON Schema Draft 2020-12, `justfile`, Python verification scripts.

**Spec:** `docs/research/2026-12-06-studio-architecture-18-domains.md` (Domain 18 + full 18-domain discoverability).

## Global Constraints

- Zero edits to core `fframes*` crates.
- All deliverables follow Clean Craft Standards (standalone published prose, zero conversational chat traces).
- Every file path, CLI flag, and API symbol cited in `.agents/skills/fframes-video/` MUST exist verbatim in the repository after P1–P4.
- `just check`, `just test`, and `just studio-test` must all pass after cleanup.

## Review Focus

- **Context bloat in `SKILL.md`:** `SKILL.md` must stay lean (`<= 450` lines) by routing deep domain specs (editorial grammar, SkSL/color science, broadcast QC, rights/localization) into dedicated `references/*.md` files.
- **Broken references in `brands/geoverum/tokens/audio.tokens.json`:** Converting `geoverum.audio.layers` entries into W3C DTCG `{$type, $value}` objects must update any Python/Rust parser reading `audio.tokens.json` so `tokens_match_dtcg_json_single_source_of_truth` and `analyze_samples.py --self-test` continue passing.
- **Missing schema for `exemplars/manifest.json`:** Pointing `brands/geoverum/exemplars/manifest.json` away from `sample_analysis.schema.json` requires creating a matching `brands/geoverum/schemas/exemplars_manifest.schema.json` and validating against it.
- **Unlisted map asset in `CREDITS.json`:** Adding `ne_10m_admin_0_map_subunits.geojson` to `assets/maps/CREDITS.json` must match the exact relative path and license metadata of sibling `vector/10m/` entries.
- **Dead or mismatched `justfile` recipes:** Every new `just` recipe (`studio-qc`, `rights-audit`, `audio-features`, `media-prep`, `from-spec`) must match exact CLI flags implemented in P2–P4.

---

## File Structure

- Modify: `.agents/skills/fframes-video/references/audio.md` — Document native `fframes` `AudioTrack` DSP methods (`highpass`, `lowpass`, `low_shelf`, `high_shelf`, `peak`, `compress`, `normalize_lufs`, `width`, `rate`), `fframes-studio-kit::audio` stem/loudness presets (Netflix/ATSC/EBU/Social), and `audio_features.py`.
- Modify: `.agents/skills/fframes-video/references/api.md` — Document `YuvMatrix::Bt709` explicit requirement (default is `Bt601`), `sample_rate = 48_000`, `uBackdrop` SkSL uniform, `prores_ks`, and `fframes-studio-kit` + `fframes-director` integration.
- Modify: `.agents/skills/fframes-video/references/3d.md` — Document `Camera::focus_on` DoF, `Renderer::render_motion_blur`, `ToneMapping::{Aces, Neutral, Linear}`, and `fframes-studio-kit::drone3d` 3-point lighting ratios + `Quat::slerp`.
- Modify: `.agents/skills/fframes-video/references/captions.md` — Document `voice_align.py` `--subtitle`, `--broadcast-mode` (17–20 CPS, 2-line cap, shot-change snapping, SDH).
- Create: `.agents/skills/fframes-video/references/editorial-and-story.md` — Concise studio reference for pre-production blueprints, McKee value shifts, Walter Murch's Rule of Six, continuity (180°/30°/J-L/match cuts), and `fframes-director` IR.
- Create: `.agents/skills/fframes-video/references/shaders-and-color.md` — Concise studio reference for `fframes-studio-kit::shaders` (`uBackdrop` IGN dithering, grain, halation, CA, directional blur, ACES/AgX primary grade, `.cube` 3D LUTs, chroma key) and `media_prep.py`.
- Create: `.agents/skills/fframes-video/references/mastering-and-qc.md` — Concise studio reference for `delivery.rs`, `studio_qc.py` (ITU-R BT.1702 PSE, visual defects, scopes, SSIM/PSNR/VMAF), `resolve_handoff.py` (`.otiod`/`.otioz`), and `critic_loop.py` + `orchestrator.py`.
- Create: `.agents/skills/fframes-video/references/rights-and-localization.md` — Concise studio reference for `rights_audit.py`, `AspectProfile` reframing, clean-feed textless passes, i18n +30% buffer, and CVD palette safety.
- Modify: `.agents/skills/fframes-video/SKILL.md` — Update routing table and workflow loop to reference the new studio layer and references cleanly.
- Create: `brands/geoverum/schemas/exemplars_manifest.schema.json` — Proper Draft 2020-12 schema for `exemplars/manifest.json`.
- Modify: `brands/geoverum/exemplars/manifest.json:1-5` — Point `"$schema"` to `../schemas/exemplars_manifest.schema.json`.
- Modify: `brands/geoverum/memory/lessons.json` — Align `L007.compiled_rule` from `"no_floating_card_overlay"` to `"NO_FLOATING_PAPER_CARDS"`.
- Modify: `brands/geoverum/tokens/audio.tokens.json` — Convert `geoverum.audio.layers` entries to valid W3C DTCG `{$type: "number", $value: ...}` objects (updating any consumer that reads `layers` directly).
- Modify: `assets/maps/CREDITS.json` — Register `vector/10m/ne_10m_admin_0_map_subunits.geojson`.
- Modify: `justfile`, `README.md`, `AGENTS.md` — Document `studio/fframes-studio-kit`, `studio/schemas/`, and new `just` recipes.

---

### Task 1: Fix Concrete Asset, Token, Schema & Lesson Drifts

**Files:**
- Create: `brands/geoverum/schemas/exemplars_manifest.schema.json`
- Modify: `brands/geoverum/exemplars/manifest.json:1-5`
- Modify: `brands/geoverum/memory/lessons.json`
- Modify: `brands/geoverum/tokens/audio.tokens.json`
- Modify: `assets/maps/CREDITS.json`

**Interfaces:**
- Consumes: `brands/geoverum/analysis/{lint_anti_slop,analyze_samples}.py`, `brands/geoverum/kit/src/lib.rs` token parity test, `studio/pipeline/rights_audit.py`.
- Produces: 100% consistent DTCG tokens, aligned `L007` rule ID, valid exemplar schema, and complete `assets/maps/CREDITS.json`.

- [ ] **Step 1: Write a verification check confirming current drifts exist**

Run:
```bash
python3 -c '
import json
from pathlib import Path
lessons = json.loads(Path("brands/geoverum/memory/lessons.json").read_text())["lessons"]
l007 = [l for l in lessons if l["id"] == "L007"][0]
assert l007["compiled_rule"] == "NO_FLOATING_PAPER_CARDS", l007["compiled_rule"]
credits = json.loads(Path("assets/maps/CREDITS.json").read_text())
files = [f if isinstance(f, str) else f.get("path", "") for f in credits.get("files", [])]
assert any("ne_10m_admin_0_map_subunits.geojson" in f for f in files), "subunits missing"
audio = json.loads(Path("brands/geoverum/tokens/audio.tokens.json").read_text())["geoverum"]["audio"]["layers"]
assert all(isinstance(v, dict) and "$value" in v for v in audio.values()), audio
ex = json.loads(Path("brands/geoverum/exemplars/manifest.json").read_text())
assert ex["$schema"].endswith("exemplars_manifest.schema.json"), ex["$schema"]
'
```
Expected: FAIL on `L007`, `subunits missing`, `audio.layers`, and `exemplars_manifest.schema.json`.

- [ ] **Step 2: Apply the 4 drift fixes cleanly**

Create `brands/geoverum/schemas/exemplars_manifest.schema.json`, update `exemplars/manifest.json` `"$schema"`, align `L007` in `lessons.json` to `"NO_FLOATING_PAPER_CARDS"`, normalize `geoverum.audio.layers` in `audio.tokens.json` to `{"$type": "number", "$value": ...}` (inspecting `brands/geoverum/analysis/` and `kit/src/lib.rs` to ensure any reader unwraps `$value`), and add `vector/10m/ne_10m_admin_0_map_subunits.geojson` to `assets/maps/CREDITS.json`.

- [ ] **Step 3: Re-run the drift assertion and `just studio-test`**

Run the Step 1 Python assertion followed by `just studio-test`.
Expected: PASS with zero failures.

- [ ] **Step 4: Commit**

```bash
git add brands/geoverum assets/maps/CREDITS.json
git commit -m "fix(geoverum): resolve token DTCG, L007 rule ID, exemplar schema, and map credits drift"
```

---

### Task 2: Upgrade `.agents/skills/fframes-video/` & Workspace Docs (`justfile`, `README.md`, `AGENTS.md`)

**Files:**
- Modify: `.agents/skills/fframes-video/SKILL.md`
- Modify: `.agents/skills/fframes-video/references/{api,audio,3d,captions}.md`
- Create: `.agents/skills/fframes-video/references/{editorial-and-story,shaders-and-color,mastering-and-qc,rights-and-localization}.md`
- Modify: `justfile`
- Modify: `README.md`
- Modify: `AGENTS.md`

**Interfaces:**
- Consumes: Final CLI flags & Rust module names produced by P1–P4.
- Produces: Complete progressive-disclosure AI authoring skill + documented `just` recipes (`studio-qc`, `rights-audit`, `audio-features`, `media-prep`, `from-spec`).

- [ ] **Step 1: Update existing skill references (`api.md`, `audio.md`, `3d.md`, `captions.md`)**

Document every previously omitted native `fframes` capability (`AudioTrack` DSP `Effect` methods, SkSL `uBackdrop`, `YuvMatrix::Bt709` vs `Bt601` default, `48_000` Hz sample rate, `prores_ks`, 3D DoF & motion blur) and point to `fframes-studio-kit` & `voice_align.py --broadcast-mode`.

- [ ] **Step 2: Author the 4 focused studio references and update `SKILL.md`**

Create `editorial-and-story.md`, `shaders-and-color.md`, `mastering-and-qc.md`, and `rights-and-localization.md` (each concise, `< 150` lines, exact symbols & CLI examples), and update `SKILL.md` routing table keeping `SKILL.md <= 450` lines.

- [ ] **Step 3: Add new `justfile` studio recipes and update `README.md` + `AGENTS.md`**

Add `from-spec`, `audio-features`, `media-prep`, `studio-qc`, and `rights-audit` recipes to `justfile`, and update the layer diagram & repository table in `README.md` and `AGENTS.md` to reflect `studio/fframes-studio-kit`, `studio/fframes-director`, `studio/pipeline/`, and `studio/schemas/`.

- [ ] **Step 4: Verify skill links, line budgets, and full workspace health**

Run:
```bash
wc -l .agents/skills/fframes-video/SKILL.md .agents/skills/fframes-video/references/*.md
just check && just test && just studio-test
```
Expected: `SKILL.md <= 450` lines, all references present, `just check`, `just test`, and `just studio-test` all PASS.

- [ ] **Step 5: Commit**

```bash
git add .agents/skills/fframes-video justfile README.md AGENTS.md
git commit -m "docs(studio): upgrade fframes-video skill for 18-domain studio architecture and update workspace recipes"
```
