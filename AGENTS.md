# AGENTS.md — `video-editing-fframes`

This repository combines the brand-neutral `fframes` Rust video rendering engine with an isolated multi-brand registry under `brands/`.

## Architectural Boundary

- **Core Engine Neutrality:** Crates under `fframes*`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, and `cargo-fframes` remain strictly brand-agnostic, stay 1:1 with upstream `dmtrKovalenko/fframes`, and never import or reference anything inside `brands/` or `productions/`. Episode or brand tuning (such as encoder presets or `SkiaPipelineConfig`) belongs in `brands/` or `productions/`, not in core engine defaults.
- **Multi-Brand Isolation:** Brand rules, tokens, shaders, overlays, and linters live exclusively inside `brands/<brand-id>/`. Adding a new brand creates a new sibling folder under `brands/<brand-id>/` without altering existing brands or engine crates.
- **Production Coupling:** Crates under `productions/<episode>/` opt into a brand by depending on its kit crate, or render directly on `fframes` alone for unbranded work.

## Video Authoring Skill

- **Workspace Skill (`.agents/skills/fframes-video/`):** Antigravity automatically discovers [SKILL.md](.agents/skills/fframes-video/SKILL.md) and its references (`references/design.md`, `references/api.md`, `references/audio.md`, `references/captions.md`, `references/3d.md`) for all video production, scene animation, audio mixing, 3D shots, preview, and inspection loops. Layer a registered brand profile from `brands/<brand-id>/` on top of it when producing a branded episode.

## Registered Brand Profiles

- **`geoverum` (`brands/geoverum/`):** 1080×1920 @ 30 FPS cartographic short-form storytelling brand (calibrated from 20-sample 30 FPS corpus / 43,744 frames + 1:1 Skia Metal benchmark). Before creating or editing any Geoverum episode, read `brands/geoverum/QUICKREF.md` and `brands/geoverum/memory/lessons.json` first, and consult individual playbooks under `brands/geoverum/playbooks/` selectively (or via a `research` subagent) so main context stays lean. Define every new episode's 6-axis `uniqueness_signature` and `psychology_architecture`, prefer `strip --width 420` for multi-frame visual audits (opening full `1080×1920` frames only on specific defects), and pass `python3 brands/geoverum/analysis/lint_anti_slop.py productions/<episode>` and `python3 brands/geoverum/analysis/verify_craft.py` (zero boxed neon pills, zero fake telemetry HUD bars, zero dashboard square grids, zero clipart overlays, zero thick cartoon text outlines, zero dark blur smudge ovals or decorative horizontal rules behind titles). Contains `QUICKREF.md`, W3C DTCG tokens (`tokens/`), 9 calibrated playbooks (`playbooks/`), 14 visual exemplars (`exemplars/`), scoped craft lessons (`memory/`), schemas (`schemas/`), incremental 30 FPS analyzer (`analysis/`), HD map tile fetcher (`tools/`), and Rust kit crate (`brands/geoverum/kit`, `fframes-geoverum-kit`). Add other brands as sibling folders under `brands/<brand-id>/` without modifying core engine crates.

## Production Conventions

- **Flat Naming:** Create each episode 1 level deep as `productions/ep001-<topic>/` (or `productions/<brand>-ep001-<topic>/` for multi-brand), matching `package.name` and `[[bin]].name` to the folder name and `[lib].name` to its `snake_case` form.
- **Layout & Output Naming:** Follow the episode directory structure (`docs/`, `src/scenes/`, `media/`, `output/preview/`) and output file pattern (`<episode>-<resolution>-<fps>fps-<stage>.mp4`) in `README.md` (`Production Conventions`) whenever scaffolding or reorganizing a local crate under `productions/`.
- **Asset & Component Hygiene:** Reference shared `assets/fonts/` and `assets/maps/` in place, keep all preview/QC/video artifacts inside `productions/<episode>/output/`, and promote components reused across 2+ episodes of a brand into `brands/<brand-id>/kit`.

## Shared Assets and Engineering Invariants

- Shared static SIL OFL fonts reside in `assets/fonts/MANIFEST.json`; shared cartographic datasets reside in `assets/maps/CREDITS.json`.
- `render_frame` remains pure, deterministic, panic-free, and free of runtime I/O.
- `productions/` holds local episode outputs of the engine, excluded from Git via `.gitignore` and from the root Cargo workspace via `exclude = ["productions"]`. Local episode crates use relative `path` dependencies and run via `just` or `--manifest-path productions/<episode>/Cargo.toml --target-dir target`.
