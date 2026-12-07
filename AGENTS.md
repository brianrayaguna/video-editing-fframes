# AGENTS.md — `video-editing-fframes`

This repository combines the brand-neutral `fframes` Rust video rendering **Engine** with a shared brand-neutral **Studio** layer (`studio/`) and an isolated multi-**Brand** registry (`brands/`). Canonical domain terms are defined in [GLOSSARY.md](GLOSSARY.md), and the governed **Brand** **Show Package** architecture is governed by [ADR-0002](docs/adr/0002-governed-brand-show-package.md).

## Architectural Boundary

- **Unidirectional 4-Layer Dependency Flow:** `productions/<episode> -> brands/<brand-id>/kit (optional) -> studio/{fframes-studio-kit, fframes-director, pipeline, schemas, tools} -> fframes*`.
- **Core Engine Neutrality:** Crates under `fframes*`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, and `cargo-fframes` remain strictly brand-agnostic, stay 1:1 with upstream `dmtrKovalenko/fframes`, and never import or reference anything inside `studio/`, `brands/`, or `productions/`. **Episode**, **Studio**, or **Brand** tuning (such as encoder presets or `SkiaPipelineConfig`) belongs in `studio/`, `brands/`, or `productions/`, not in core **Engine** defaults.
- **Brand-Neutral Studio Layer (`studio/`):** Houses:
  - `studio/fframes-studio-kit` — reusable **Craft Primitives** (camera, 3D rig/lighting, motion, transitions, layout/safe-zones, typography/WCAG/CVD, SkSL post-FX & `.cube` LUT shaders, audio DSP presets, deterministic particles, BT.709/ProRes/48 kHz delivery).
  - `studio/fframes-director` — **Episode Blueprint** compiler, `DirectorTimeline` IR validator, and DaVinci Resolve OTIO exporter.
  - `studio/schemas/` — strict JSON Schema 2020-12 contracts (`brand.schema.json`, `episode_blueprint.schema.json`, `visual_ledger_entry.schema.json`, `director_ir.schema.json`, `rights_manifest.schema.json`).
  - `studio/pipeline/` — uniform declarative verification and orchestration (`schema_validator`, `brand`, `visual_ledger`, `audio_features`, `media_prep`, `voice_align`, `studio_qc`, `rights_audit`, `resolve_handoff`, `critic_loop`, `orchestrator`).
  - `studio/tools/` — brand-neutral **Domain Tools** (`cartography/fetch_hd_map.py`, standalone excluded `cartography/map_baker/` crate `fframes-map-baker`, and `telemetry/analyze_samples.py`).
  Keep `studio/` brand-neutral; parameterize channel behavior declaratively through `studio/pipeline/brand.py` (`BrandGuardrails`).
- **Multi-Brand Isolation (Governed Show Packages):** Each **Brand** under `brands/<brand-id>/` is an isolated channel folder split across four clean seams: `brand.json` (100% machine-enforced contracts: format, loudness, narration pacing, concise editorial metadata, kit reference, and **Visual Ledger** config including optional `tracked_facets`), `DIRECTING.md` (human- and agent-readable **Directing Guide** in Markdown), `visual_ledger.jsonl` (soft pre-production **Visual Ledger**), `README.md`, and an optional modular Rust `kit/` **Show Package** crate (`theme`, `typography`, `callouts`, `data`, `stages`, tested by `just studio-test`)—never exemplar screenshot banks, per-**Brand** Python validator scripts, **Domain Tools**, or single-**Episode** props. Adding a new **Brand** creates a sibling folder under `brands/<brand-id>/` without altering existing **Brands**, **Studio** crates, or **Engine** crates.
- **Production Coupling:** Each **Episode** crate under `productions/<episode>/` owns its topic-driven art direction, narration, scene choreography, and one-off props in `docs/episode_blueprint.json` and `src/scenes/`. An **Episode** may depend on `studio/fframes-studio-kit`, optionally add `brands/<brand-id>/kit` for its **Show Package**, or render directly on `fframes` alone (`studio-default`).

## Video Authoring Skill

- **Workspace Skill (`.agents/skills/fframes-video/`):** Antigravity automatically discovers [SKILL.md](.agents/skills/fframes-video/SKILL.md) and its progressive-disclosure references (`design.md`, `api.md`, `audio.md`, `captions.md`, `3d.md`, `editorial-and-story.md`, `shaders-and-color.md`, `mastering-and-qc.md`, `rights-and-localization.md`) for video production, **Episode Blueprints**, **Visual Ledger** checks, **Domain Tools**, shaders, color grading, audio mixing, 3D shots, broadcast QC, rights clearance, preview, and inspection loops. Apply a registered **Brand**'s machine guardrails from `brands/<brand-id>/brand.json`, read its creative **Directing Guide** from `brands/<brand-id>/DIRECTING.md`, and consult its `visual_ledger.jsonl` when producing a branded **Episode**.
- **Mandatory Pre-Code Directing & Verification Sequence:** Never jump straight from narration into Rust scene code for a branded **Episode**. Always lock `docs/episode_blueprint.json` with per-beat `visual_metaphor`, `camera_move`, `typography_role`, and `asset_refs` (`just from-spec`, enforcing `max_hero_title_beats`), keep text strictly horizontal (`0°`) unless aligned to a diagonal vector arc, represent cities as pinpoints and bespoke props rather than shading entire provinces, store `.geojson`/caption JSON in `data/` and renderable assets in `media/`, pass `just asset-gate` before coding scenes, and pass `just telemetry-gate`, `inspect`, and `studio-qc` on the rendered master.
- **Single Source of Truth Across Brand Files:** Keep all machine-enforced **Brand** thresholds (`format`, `audio`, `pacing`, `directing`, `telemetry`, `variety`) in `brands/<brand-id>/brand.json`, verify zero drift via `just studio-test`, and keep `DIRECTING.md` free of fragile Rust symbol paths per [ADR-0002](docs/adr/0002-governed-brand-show-package.md).

## Registered Brands

- Discover all registered **Brands** dynamically via `just brands` or `brands/*/brand.json` (see [brands/README.md](brands/README.md)), and scaffold new channels via `just new-brand <brand-id>`. Each `brands/<brand-id>/` directory follows the governed **Show Package** layout (`brand.json`, `DIRECTING.md`, `visual_ledger.jsonl`, `README.md`, and optional modular `kit/` crate) per [ADR-0002](docs/adr/0002-governed-brand-show-package.md).

## Production Conventions

- **Brand-Grouped Layout & Naming:** Organize branded **Episodes** under `productions/<brand>/<ep001-topic>/` and unbranded **Episodes** under `productions/standalone/<ep001-topic>/` (so 10+ **Brands** and 100+ **Episodes** stay cleanly separated). Name Cargo `package.name` and `[[bin]].name` as `<brand>-ep001-<topic>` (or `ep001-<topic>` for standalone) so binaries never collide in shared `target/`, and set `[lib].name` to its `snake_case` form. Pass the relative path (e.g., `geoverum/ep001-topic`) to `just` recipes (`just preview`, `just render`, `just from-spec`, `just ledger-check`).
- **Layout & Output Naming:** Follow the **Episode** directory structure (`docs/`, `src/scenes/`, `media/`, `output/preview/`) and output file pattern (`<episode>-<resolution>-<fps>fps-<stage>.mp4`) in `README.md` (`Production Conventions`) whenever scaffolding or reorganizing a local crate under `productions/`.
- **Asset & Code-Reuse Hygiene:** Reference shared `assets/fonts/` and `assets/maps/` in place, and keep all preview/QC/video artifacts inside `productions/<episode-path>/output/`. Graduate reusable brand-neutral **Craft Primitives** to `studio/fframes-studio-kit`, keep one-off topic props local to `productions/<episode-path>/src/` (free to be single-use), and graduate **Brand**-specific graphics into `brands/<brand-id>/kit` (**Show Package**) only once reused across two or more **Episodes** in parameterized form.

## Shared Assets and Engineering Invariants

- Shared static SIL OFL fonts reside in `assets/fonts/MANIFEST.json`; shared cartographic datasets reside in `assets/maps/CREDITS.json`.
- `render_frame` remains pure, deterministic, panic-free, and free of runtime I/O.
- `productions` holds local **Episode** crates excluded from Git via `.gitignore` (`/productions`, supporting both a local directory and a symlink outside the repo) and from the root Cargo workspace alongside `studio/tools/cartography/map_baker` (`exclude = ["productions", "studio/tools/cartography/map_baker"]`). Local **Episode** crates run via `just` or `--manifest-path productions/<episode>/Cargo.toml --target-dir target`; when `productions` is symlinked outside the repository, declare crate dependencies and shared `assets/` lookups with the repository root path (rather than `../../`), because Cargo canonicalizes manifest paths through symlinks.

## Agent skills

### Issue tracker

Issues and specs live as GitHub Issues in `brianrayaguna/video-editing-fframes` (via the `gh` CLI). See `docs/agents/issue-tracker.md`.

### Triage labels

Uses the five default canonical triage labels (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout (`GLOSSARY.md` and `docs/adr/` at the repo root). See `docs/agents/domain.md`.
