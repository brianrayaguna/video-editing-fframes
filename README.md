# video-editing-fframes

Programmatic video production workspace built on the neutral `fframes` Rust rendering engine with an isolated, pluggable multi-brand architecture under `brands/`.

## Architecture Separation

Dependency direction is strictly unidirectional:

```text
productions/<episode>  ->  brands/<brand-id>/kit (optional)  ->  studio/{fframes-studio-kit, fframes-director, pipeline, schemas}  ->  fframes (neutral core engine)
```

- **Neutral Core Engine:** `fframes`, `fframes-media`, `fframes-skia-renderer`, `fframes-native-player`, `fframes-three-d`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, and `cargo-fframes` carry zero brand-specific logic and support any aspect ratio, frame rate, or visual language.
- **Brand-Neutral Studio Layer (`studio/`):** Reusable studio primitives (`studio/fframes-studio-kit` for camera, 3D drone/lighting, motion, transitions, layout/safe-zones, WCAG/CVD typography, SkSL post-FX & `.cube` 3D LUTs, audio chains, deterministic particles, and BT.709/ProRes/48 kHz delivery), DirectorTimeline IR & OTIO compiler (`studio/fframes-director`), JSON schemas (`studio/schemas/`), and brand-neutral QC/rights/media/orchestration pipelines (`studio/pipeline/`).
- **Pluggable Brand Profiles (`brands/<brand-id>/`):** Each brand is a self-contained module holding its own W3C DTCG tokens, context resolver, playbooks, schemas, reference corpus, production history, and optional compiled Rust kit crate. Multiple independent brands can coexist under `brands/` without modifying the engine.
- **Standalone or Branded Productions (`productions/<episode>/`):** An episode crate may depend on a brand kit under `brands/<brand-id>/kit`, `studio/fframes-studio-kit`, or `fframes` directly with no brand coupling.

## Repository Layout

| Path | Responsibility |
| --- | --- |
| `.agents/skills/fframes-video/` | Official `fframes` video-authoring skill (`SKILL.md` + 9 progressive-disclosure `references/`) auto-discovered by Antigravity for all video production workflows. |
| `justfile` | Workspace task runner (`just check`, `just test`, `just studio-test`, `just clippy`, `just from-spec`, `just audio-features`, `just media-prep`, `just studio-qc`, `just rights-audit`, `just resolve-handoff`, `just preview`, `just render`, `just inspect`, `just strip`). |
| `fframes*`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, `cargo-fframes` | Brand-neutral `fframes` rendering engine, Skia GPU backend, 3D scene graph, native preview player, and scaffolding crates. |
| `studio/` | Brand-neutral studio layer: `fframes-studio-kit` (Rust primitives & SkSL shaders), `fframes-director` (IR validator, blueprint compiler, OTIO exporter), `schemas/` (`director_ir`, `studio_blueprint`, `rights_manifest`), and `pipeline/` (`audio_features`, `media_prep`, `voice_align`, `studio_qc`, `rights_audit`, `resolve_handoff`, `critic_loop`, `orchestrator`). |
| `brands/` | Isolated brand profile registry (`brands/geoverum/` registered; add new self-contained brand profiles as sibling folders under `brands/<brand-id>/`). |
| `assets/fonts/` | Shared static SIL OFL font library and OpenType-verified `MANIFEST.json`. |
| `assets/maps/` | Shared Natural Earth 1:10m and 1:50m GeoJSON vectors, 16200x8100 relief rasters, and `CREDITS.json`. |
| `productions/` | Local episode crates (`productions/<episode>/`, gitignored and excluded from root workspace via `exclude = ["productions"]`), using relative `path` dependencies and running via `just` or `--manifest-path`. |
| `infra/modal/` | Cloud GPU render pipeline scripts for Modal. |

## Production Conventions (`productions/<episode>/`)

### Naming

- **Episode folder (1 level under `productions/`):** Use letter-prefixed `kebab-case` so folders stay sorted and remain valid Rust crate names:
  - Single-brand: `productions/ep001-<short-topic>/`
  - Multi-brand: `productions/<brand>-ep001-<short-topic>/`
- **Cargo crate & binary:** Match `package.name` and `[[bin]].name` to the folder name (`ep001-<short-topic>`), and set `[lib].name` to its `snake_case` form (`ep001_<short_topic>`). Since `productions/` is excluded from Git (`.gitignore`) and the root Cargo workspace (`exclude = ["productions"]`), local episode crates declare relative `path` dependencies and run via `just` or `cargo run --manifest-path productions/<episode>/Cargo.toml --target-dir target`.
- **Rendered outputs (`output/`):** Name video artifacts `<episode>-<resolution>-<fps>fps-<stage>.mp4` (for example, `ep001-coffee-history-1080p-60fps-draft.mp4`, `ep001-coffee-history-1080p-60fps-final.mp4`, or `ep001-coffee-history-modal.mp4`).

### Episode Directory Structure

```text
productions/<episode>/
├── Cargo.toml            # Dependencies on fframes (+ optional brands/<brand-id>/kit)
├── build.rs              # Shared engine/runtime linking (from cargo-fframes/templates/build.rs)
├── README.md             # Episode metadata: brand, duration, aspect ratio, render commands
├── docs/                 # Non-code pre-production documents
│   ├── brief.md          # Concept, target audience, creative notes
│   └── script.md         # Narration script, scene breakdown, timecodes
├── src/
│   ├── main.rs           # CLI entrypoint (fframes::cli)
│   ├── lib.rs            # Video struct, scene timeline, and AudioMap
│   ├── scenes/           # Per-scene modules (mod.rs, s01_hook.rs, s02_main.rs, ...)
│   ├── components.rs     # Episode-specific visual helpers
│   └── audio.rs          # Audio tracks, ducking, and SFX timing
├── media/                # Episode-unique assets only
│   ├── audio/            # Narration, music, SFX
│   ├── images/           # Local images/illustrations
│   └── captions/         # Subtitle files (.vtt)
└── output/               # All render & QC artifacts (gitignored)
    ├── preview/          # Frame PNGs, animatic strips, onion skins, audio waveforms
    └── <episode>-<resolution>-<fps>fps-<stage>.mp4
```

### Hygiene Rules

- **Reference shared assets in place:** Load shared fonts from `assets/fonts/` (`MANIFEST.json`) and cartographic data from `assets/maps/` (`CREDITS.json`) directly rather than copying them into episode `media/` folders.
- **Promote repeated brand components:** Once a visual component, overlay, or shader is reused across two or more episodes of the same brand, move it from `src/components.rs` into `brands/<brand-id>/kit`.
- **Keep transient renders inside `output/`:** Route all preview frames, strips, waveforms, and `.mp4` encodes into `productions/<episode>/output/`.

## Verification Commands

```bash
just check
```

On macOS, `just check` checks the workspace with `fframes/videotoolbox` and checks `fframes_skia_renderer` and `fframes_native_player` with explicit `metal` features so Cargo does not pull `vulkan` alongside `metal` (which matches no prebuilt Skia archive and triggers a full source build):

```bash
cargo check --workspace --exclude fframes_native_player --exclude fframes_skia_renderer --features fframes/videotoolbox
cargo check -p fframes_skia_renderer --features metal,fframes/videotoolbox
cargo check -p fframes_native_player --no-default-features --features metal,audio,fframes/videotoolbox
```
