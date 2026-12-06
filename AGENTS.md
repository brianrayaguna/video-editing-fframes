# AGENTS.md — `video-editing-fframes`

This repository combines the brand-neutral `fframes` Rust video rendering engine with a shared brand-neutral studio layer (`studio/`) and an isolated multi-brand registry (`brands/`).

## Architectural Boundary

- **Unidirectional 4-Layer Dependency Flow:** `productions/<episode> -> brands/<brand-id>/kit (optional) -> studio/{fframes-studio-kit, fframes-director, pipeline, schemas} -> fframes*`.
- **Core Engine Neutrality:** Crates under `fframes*`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, and `cargo-fframes` remain strictly brand-agnostic, stay 1:1 with upstream `dmtrKovalenko/fframes`, and never import or reference anything inside `studio/`, `brands/`, or `productions/`. Episode, studio, or brand tuning (such as encoder presets or `SkiaPipelineConfig`) belongs in `studio/`, `brands/`, or `productions/`, not in core engine defaults.
- **Brand-Neutral Studio Layer (`studio/`):** Houses `studio/fframes-studio-kit` (reusable camera, 3D rig/lighting, motion, transitions, layout/safe-zones, typography/WCAG/CVD, SkSL post-FX & `.cube` LUT shaders, audio DSP presets, deterministic particles, BT.709/ProRes/48 kHz delivery), `studio/fframes-director` (blueprint compiler, DirectorTimeline IR validator, DaVinci Resolve OTIO exporter), `studio/schemas/`, and `studio/pipeline/` (`brand_profile`, `audio_features`, `media_prep`, `voice_align`, `studio_qc`, `rights_audit`, `resolve_handoff`, `critic_loop`, `orchestrator`). Never hard-code single-brand rules inside `studio/`.
- **Multi-Brand Isolation:** Brand rules, tokens, shaders, overlays, and linters live exclusively inside `brands/<brand-id>/`. Adding a new brand creates a new sibling folder under `brands/<brand-id>/` without altering existing brands, studio crates, or engine crates.
- **Production Coupling:** Crates under `productions/<episode>/` opt into a brand by depending on its kit crate, depend directly on `studio/fframes-studio-kit`, or render directly on `fframes` alone for unbranded work.

## Video Authoring Skill

- **Workspace Skill (`.agents/skills/fframes-video/`):** Antigravity automatically discovers [SKILL.md](.agents/skills/fframes-video/SKILL.md) and its progressive-disclosure references (`design.md`, `api.md`, `audio.md`, `captions.md`, `3d.md`, `editorial-and-story.md`, `shaders-and-color.md`, `mastering-and-qc.md`, `rights-and-localization.md`) for all video production, scene animation, shaders, color grading, audio mixing, 3D shots, broadcast QC, rights clearance, preview, and inspection loops. Layer a registered brand profile from `brands/<brand-id>/` on top of it when producing a branded episode.

## Registered Brand Profiles

- **`geoverum` (`brands/geoverum/`):** 1080×1920 @ 30 FPS cartographic short-form storytelling brand. Before creating or editing any Geoverum episode, read `brands/geoverum/QUICKREF.md` and `brands/geoverum/memory/lessons.json` first, and consult individual playbooks under `brands/geoverum/playbooks/` selectively (or via a `research` subagent) so main context stays lean. Define every new episode's 6-axis `uniqueness_signature` and `psychology_architecture`, prefer `strip --width 420` for multi-frame visual audits (opening full `1080×1920` frames only on specific defects), and pass `python3 brands/geoverum/analysis/lint_anti_slop.py productions/<episode>` and `python3 brands/geoverum/analysis/verify_craft.py` (zero boxed neon pills, zero fake telemetry HUD bars, zero dashboard square grids, zero clipart overlays, zero thick cartoon text outlines, zero dark blur smudge ovals or decorative horizontal rules behind titles). Contains `QUICKREF.md`, W3C DTCG tokens (`tokens/`), 9 studio playbooks (`playbooks/`), 34 visual exemplars (`exemplars/`), 28 scoped craft lessons (`memory/`), schemas (`schemas/`), 30 FPS analyzer (`analysis/`), HD map tile fetcher (`tools/`), and Rust kit crate (`brands/geoverum/kit`, `fframes-geoverum-kit`). Add other brands as sibling folders under `brands/<brand-id>/` without modifying core engine crates.

## Production Conventions

- **Flat Naming:** Create each episode 1 level deep as `productions/ep001-<topic>/` (or `productions/<brand>-ep001-<topic>/` for multi-brand), matching `package.name` and `[[bin]].name` to the folder name and `[lib].name` to its `snake_case` form.
- **Layout & Output Naming:** Follow the episode directory structure (`docs/`, `src/scenes/`, `media/`, `output/preview/`) and output file pattern (`<episode>-<resolution>-<fps>fps-<stage>.mp4`) in `README.md` (`Production Conventions`) whenever scaffolding or reorganizing a local crate under `productions/`.
- **Asset & Component Hygiene:** Reference shared `assets/fonts/` and `assets/maps/` in place, keep all preview/QC/video artifacts inside `productions/<episode>/output/`, and promote components reused across 2+ episodes of a brand into `brands/<brand-id>/kit`.

## Shared Assets and Engineering Invariants

- Shared static SIL OFL fonts reside in `assets/fonts/MANIFEST.json`; shared cartographic datasets reside in `assets/maps/CREDITS.json`.
- `render_frame` remains pure, deterministic, panic-free, and free of runtime I/O.
- `productions/` holds local episode outputs of the engine, excluded from Git via `.gitignore` and from the root Cargo workspace via `exclude = ["productions"]`. Local episode crates use relative `path` dependencies and run via `just` or `--manifest-path productions/<episode>/Cargo.toml --target-dir target`.
