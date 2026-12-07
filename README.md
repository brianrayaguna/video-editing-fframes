# video-editing-fframes

Programmatic video production workspace built on top of the brand-neutral [`fframes`](https://github.com/dmtrKovalenko/fframes) Rust rendering **Engine**, paired with a shared brand-neutral **Studio** layer (`studio/`) and governed multi-**Brand** **Show Packages** (`brands/`).

Each **Brand** separates its machine-enforced delivery contract (`brand.json`), human/agent creative **Directing Guide** (`DIRECTING.md`), facet-configurable **Visual Ledger** (`visual_ledger.jsonl`), and modular **Show Package** Rust crate (`kit/`), while every **Episode** drives its own topic art direction and one-off props through its **Episode Blueprint** and scene modules.

See [GLOSSARY.md](GLOSSARY.md) for canonical terminology and [ADR-0002](docs/adr/0002-governed-brand-show-package.md) for the architectural rationale.

---

## Architecture

Dependency direction is strictly unidirectional across four layers:

```text
productions/<episode>  ->  brands/<brand-id>/kit (optional)  ->  studio/*  ->  fframes* (upstream Engine)
```

| Layer | Directory | Responsibility |
| --- | --- | --- |
| **1. Engine** | `fframes*`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, `cargo-fframes` | Brand-neutral Rust rendering **Engine**, Skia GPU backend, 3D scene graph, native preview player, and CLI scaffolding. Stays 1:1 with upstream [`dmtrKovalenko/fframes`](https://github.com/dmtrKovalenko/fframes) with zero studio or brand coupling. |
| **2. Studio** | `studio/` | Brand-neutral production capabilities shared across all channels and standalone videos: **Craft Primitives** (`fframes-studio-kit`), **Episode Blueprint** → `DirectorTimeline` IR & OTIO compiler (`fframes-director`), strict JSON Schema 2020-12 contracts (`schemas/`), uniform declarative QC/variety/orchestration pipeline (`pipeline/`), and neutral **Domain Tools** (`tools/`). |
| **3. Brand** | `brands/<brand-id>/` | Governed channel **Show Package**: machine-enforced `brand.json`, Markdown `DIRECTING.md` (**Directing Guide**), append-only `visual_ledger.jsonl`, `README.md`, and an optional modular Rust `kit/` **Show Package** crate (tested by `just studio-test`)—never exemplar screenshot banks, per-**Brand** Python validator scripts, or single-**Episode** props. |
| **4. Episode** | `productions/<episode>/` | Local, topic-driven video crates (gitignored and excluded from the root Cargo workspace). Each **Episode** defines its own art direction in `docs/episode_blueprint.json` and `src/scenes/`, optionally constrained by one **Brand** or running unbranded on `studio-default`. |

---

## Prerequisites & Quickstart

### Requirements

- **Rust toolchain** (edition 2024)
- **[`just`](https://github.com/casey/just)** task runner
- **Python 3.10+** (standard library for the Studio pipeline; NumPy for telemetry analysis)
- **FFmpeg / ffprobe** (for mastering QC, media prep, and audio feature extraction)

### Verify the Workspace

```bash
just check        # Workspace cargo check (macOS uses Metal + VideoToolbox cleanly)
just studio-test  # Rust Director + Studio Kit tests, Domain Tool self-tests, and Python pipeline suite
```

On macOS, `just check` separates `fframes_skia_renderer` and `fframes_native_player` with explicit `metal` features so Cargo never pulls `vulkan` alongside `metal` (which has no prebuilt Skia archive and would trigger a full source build):

```bash
cargo check --workspace --exclude fframes_native_player --exclude fframes_skia_renderer --features fframes/videotoolbox
cargo check -p fframes_skia_renderer --features metal,fframes/videotoolbox
cargo check -p fframes_native_player --no-default-features --features metal,audio,fframes/videotoolbox
```

---

## Episode Production Workflow

1. **Author the Episode Blueprint** in `productions/<brand>/<ep001-topic>/docs/episode_blueprint.json` (or `productions/standalone/<ep001-topic>/docs/episode_blueprint.json` for unbranded **Episodes**). Include `color_script`, `styleframes`, `motion_language`, `av_script`, `acts`, `beats`, optional `brand`, and optional `visual_signature` / `visual_variety_rationale`.
2. **Check Visual Variety (soft pre-production guardrail):**
   ```bash
   just ledger-check <brand>/<ep001-topic> <brand-id>
   ```
   Compares the candidate against the last N released **Episodes** using perceptual Oklab color distance and recency-weighted Gower similarity. Always exits `0` on valid inputs (`PASS`, `ADVISORY`, or `ACKNOWLEDGED` when `visual_variety_rationale` is provided).
3. **Compile & Validate the Director Timeline IR:**
   ```bash
   just from-spec <brand>/<ep001-topic>
   just director-validate productions/<brand>/<ep001-topic>/output/director_ir.json
   ```
4. **Prepare Domain Assets & Audio Features (as needed):**
   ```bash
   just fetch-map --help
   just analyze-reference --help
   just audio-features productions/<brand>/<ep001-topic>/media/audio/narration.wav productions/<brand>/<ep001-topic>/output/audio_features.json
   ```
5. **Preview, Inspect & Render:**
   ```bash
   just strip <brand>/<ep001-topic> --width 420
   just preview <brand>/<ep001-topic>
   just render <brand>/<ep001-topic>
   ```
6. **Verify Mastering QC, Rights & Critic Loop (or run the full DAG):**
   ```bash
   just studio-qc productions/<brand>/<ep001-topic>/output/<episode>-1080p-30fps-final.mp4 --brand <brand-id>
   just rights-audit <brand>/<ep001-topic>
   just resolve-handoff <brand>/<ep001-topic>
   ```
   Or run the uniform multi-stage orchestrator (`python3 studio/pipeline/orchestrator.py --help`).
7. **Record Released Episode to the Brand's Visual Ledger:**
   ```bash
   just ledger-record <brand-id> productions/<brand>/<ep001-topic>/output/ledger_entry.json
   ```

---

## Adding a Brand

All **Brands** live together under `brands/` (one isolated subfolder per channel), requiring zero Rust or Python changes in `studio/` or core `fframes*`:

```bash
just new-brand <brand-id>     # Scaffold brand.json, DIRECTING.md, visual_ledger.jsonl, and README.md
just brands                   # List & validate all registered Brands + Visual Ledger episode counts
```

```text
brands/<brand-id>/
├── brand.json           # Machine-enforced contract (schema_version: 1, validated by studio/schemas/brand.schema.json)
├── DIRECTING.md         # Human & agent Directing Guide (voice, visual worlds, rhythm, anti-slop rules)
├── visual_ledger.jsonl  # Append-only log of released Episode visual choices
├── README.md            # Channel overview & Show Package inventory
└── kit/                 # OPTIONAL: modular Rust Show Package crate (theme, typography, callouts, data, stages)
```

`brand.json` declares only machine-enforced contracts: `format` (`aspect_ratio`, `width`, `height`, `fps`), `audio` (either a named loudness preset or a `custom_loudness` corridor, `visual_lead_f`, `audio_prelap_f`), `pacing` (`wpm_range`, optional `subtitle_mode` in `kinetic_short | broadcast_standard`), concise `editorial` metadata (`audience`, `voice`, `anti_slop_rules`), optional `show_package` (disk-verified `kit_crate` & hints), and optional `variety` thresholds (including `tracked_facets` for **Show Package** vs anthology channels). Long-form creative direction lives in `DIRECTING.md`; legacy dump keys (`tokens`, `playbooks`, `exemplars`, `schemas`, `analysis`, `tools`) are rejected directly against `studio/schemas/brand.schema.json`.

See [brands/README.md](brands/README.md) and [brands/geoverum/README.md](brands/geoverum/README.md).

---

## Repository Layout

| Path | Responsibility |
| --- | --- |
| `fframes*`, `svgr-macro`, `media-dir-macro`, `webvtt-parser`, `cargo-fframes` | Upstream brand-neutral `fframes` rendering **Engine** crates. |
| `studio/fframes-studio-kit/` | Reusable **Craft Primitives**: camera & optics, 3D rig/lighting, springs & Bezier motion, transitions, multi-aspect safe zones, WCAG/CVD typography, SkSL post-FX & `.cube` LUTs, audio DSP & reactive tracks, deterministic particles, cartography LOD, and BT.709/ProRes delivery presets. |
| `studio/fframes-director/` | **Episode Blueprint** compiler (`from-spec`), `DirectorTimeline` IR validator (McKee value shifts, continuity, cadence), and DaVinci Resolve OTIO exporter (`export-otio`). |
| `studio/schemas/` | Strict JSON Schema 2020-12 contracts: `brand`, `episode_blueprint`, `visual_ledger_entry`, `director_ir`, and `rights_manifest`. |
| `studio/pipeline/` | Uniform declarative pipeline: `schema_validator`, `brand`, `visual_ledger`, `voice_align`, `studio_qc`, `rights_audit`, `critic_loop`, `orchestrator`, `resolve_handoff`, `audio_features`, `media_prep`, and unittest suite (`tests/`). |
| `studio/tools/` | Brand-neutral **Domain Tools**: `cartography/fetch_hd_map.py`, standalone excluded `cartography/map_baker/` (`fframes-map-baker`), and `telemetry/analyze_samples.py`. |
| `brands/` | Isolated governed **Brand** **Show Package** registry (`brands/geoverum/`). |
| `assets/fonts/` | Shared static SIL OFL font library and OpenType-verified `MANIFEST.json`. |
| `assets/maps/` | Shared Natural Earth 1:10m / 1:50m GeoJSON vectors, 16200×8100 relief rasters, and `CREDITS.json`. |
| `productions/` | Local **Episode** crates (gitignored via `/productions`, supporting either a local directory or an external symlink). |
| `infra/modal/` | Cloud GPU render pipeline scripts for Modal ([README](infra/modal/README.md)). |
| `.agents/skills/fframes-video/` | Video-authoring Agent skill (`SKILL.md` + 9 progressive-disclosure references). |
| `GLOSSARY.md`, `docs/` | Domain glossary, ADRs (`docs/adr/`), and agent workflow config (`docs/agents/`). |

---

## Production Conventions (`productions/`)

### Naming & Brand Grouping

- **Episode folder (grouped by Brand):** Keep **Episodes** organized by channel so scaling to 10+ **Brands** and 100+ **Episodes** stays cleanly browsable:
  - Branded **Episode**: `productions/<brand>/ep001-<short-topic>/`
  - Unbranded **Episode**: `productions/standalone/ep001-<short-topic>/`
- **Cargo crate & binary:** Prefix `package.name` and `[[bin]].name` with the **Brand** slug (`<brand>-ep001-<short-topic>`, or `ep001-<short-topic>` for standalone) so compiled binaries never collide in shared `target/`, and set `[lib].name` to its `snake_case` form. Because `/productions` is excluded from Git and the root Cargo workspace (`exclude = ["productions", "studio/tools/cartography/map_baker"]`), local **Episode** crates declare `path` dependencies (use absolute repo-root paths when `productions` is symlinked outside the repository, as Cargo canonicalizes manifest paths) and run via `just` (passing `<brand>/ep001-<short-topic>`) or `cargo run --manifest-path productions/<brand>/ep001-<short-topic>/Cargo.toml --target-dir target`.
- **Rendered outputs (`output/`):** Name video artifacts `<episode>-<resolution>-<fps>fps-<stage>.mp4` (for example, `ep001-coffee-history-1080p-60fps-draft.mp4`, `ep001-coffee-history-1080p-60fps-final.mp4`, or `ep001-coffee-history-modal.mp4`).

### Episode Directory Structure

```text
productions/<brand>/ep001-<topic>/   (or productions/standalone/ep001-<topic>/)
├── Cargo.toml                  # Dependencies on fframes + fframes-studio-kit (+ optional brands/<brand-id>/kit)
├── build.rs                    # Shared engine/runtime linking (from cargo-fframes/templates/build.rs)
├── README.md                   # Episode metadata: brand, duration, aspect ratio, render commands
├── docs/                       # Pre-production documents
│   ├── episode_blueprint.json  # Per-Episode art direction, color script, styleframes, motion, acts & beats
│   ├── rights_manifest.json    # Font, music, archival media, and cartographic dataset clearances
│   ├── brief.md                # Concept, target audience, creative notes
│   └── script.md               # Narration script, scene breakdown, timecodes
├── src/
│   ├── main.rs                 # CLI entrypoint (fframes::cli)
│   ├── lib.rs                  # Video struct, scene timeline, and AudioMap
│   ├── scenes/                 # Per-scene modules (mod.rs, s01_hook.rs, s02_main.rs, ...)
│   ├── components.rs           # Episode-specific visual helpers (free to be single-use)
│   └── audio.rs                # Audio tracks, ducking, and SFX timing
├── media/                      # Episode-unique assets only (prepared via studio/tools/ & studio/pipeline/)
│   ├── audio/                  # Narration, music, SFX
│   ├── images/                 # Local images, illustrations, fetched/baked maps
│   └── captions/               # Subtitle files (.vtt / captions.json)
└── output/                     # All render, IR, & QC artifacts (gitignored)
    ├── preview/                # Frame PNGs, animatic strips, onion skins, audio waveforms
    └── <episode>-<resolution>-<fps>fps-<stage>.mp4
```

### Hygiene Rules

- **Reference shared assets in place:** Load shared fonts from `assets/fonts/` (`MANIFEST.json`) and cartographic data from `assets/maps/` (`CREDITS.json`) directly rather than copying them into **Episode** `media/` folders.
- **Follow layer-appropriate code reuse:** Graduate reusable brand-neutral **Craft Primitives** to `studio/fframes-studio-kit`; keep one-off topic props local to `productions/<episode>/src/` where they are free to be single-use; promote **Brand**-specific graphics into `brands/<brand-id>/kit` (**Show Package**) once reused across 2+ **Episodes** in parameterized form.
- **Keep transient renders inside `output/`:** Route all preview frames, strips, waveforms, IR/QC JSONs, and `.mp4` encodes into `productions/<episode>/output/`.

---

## Common Task Runner Recipes (`justfile`)

| Command | Purpose |
| --- | --- |
| `just check` / `just test` | Type-check and unit-test workspace crates (`webvtt-parser`, `fframes`, `fframes-studio-kit`, `fframes-director`). |
| `just studio-test` | Run Director tests, Studio Kit 3D/Skia tests, Domain Tool `--self-test`s, and the full Python pipeline test suite. |
| `just clippy` | Run Clippy with `-D warnings`. |
| `just brands` / `just new-brand <id>` | List & validate all registered **Brands** (with ledger counts) or scaffold a new governed **Brand**. |
| `just ledger-check <episode> <brand>` | Run soft pre-production **Visual Ledger** variety check (`PASS` / `ADVISORY` / `ACKNOWLEDGED`). |
| `just ledger-record <brand> <entry>` | Validate and append a released **Episode** to the **Brand**'s `visual_ledger.jsonl`. |
| `just from-spec <episode>` | Compile `episode_blueprint.json` into `output/director_ir.json`. |
| `just director-validate <ir>` | Validate a compiled `DirectorTimeline` IR against McKee, continuity, and cadence invariants. |
| `just export-otio <ir> <out>` | Export a validated `DirectorTimeline` IR to DaVinci Resolve OTIO. |
| `just fetch-map ...` | Fetch commercial-safe HD map tiles with automatic license credit sidecars. |
| `just analyze-reference ...` | Extract 30 FPS camera, pacing, luminance, and audio telemetry from reference clips. |
| `just audio-features <audio> <out>` | Extract frame-accurate amplitude/FFT/onset features for audio-reactive scenes. |
| `just media-prep ...` | Normalize archival media to CFR and safe aspect fits. |
| `just studio-qc <video>` | Run broadcast & declarative **Brand** format/loudness QC (`--brand <id>`). |
| `just rights-audit <episode>` | Verify font, music, archival, and map clearances against `rights_manifest.json`. |
| `just resolve-handoff <episode>` | Package OTIO timeline, video master, and audio stems for DaVinci Resolve. |
| `just preview / render / inspect / strip <episode>` | Run the local **Episode** crate CLI in release mode using the shared `target/` cache. |
| `just clean-stale` / `just clean` | Clean stale debug/incremental artifacts or full Cargo targets (preserving MapLibre `.mln_cache`). |

---

## Documentation

- [GLOSSARY.md](GLOSSARY.md) — Canonical domain vocabulary
- [docs/adr/0002-governed-brand-show-package.md](docs/adr/0002-governed-brand-show-package.md) — ADR-0002: Governed Brand Show Package
- [AGENTS.md](AGENTS.md) — Agent workspace contract and conventions
- [brands/README.md](brands/README.md) — Governed **Brand** registry conventions and CLI shortcuts
- [brands/geoverum/README.md](brands/geoverum/README.md) — Registered `geoverum` **Brand** **Show Package**
- [studio/tools/cartography/map_baker/README.md](studio/tools/cartography/map_baker/README.md) — Standalone `fframes-map-baker` cartography tool
- [infra/modal/README.md](infra/modal/README.md) — Cloud GPU rendering on Modal

## License

See [LICENSE.txt](LICENSE.txt). Core engine crates follow upstream [`dmtrKovalenko/fframes`](https://github.com/dmtrKovalenko/fframes); shared fonts and Natural Earth cartographic assets carry their respective manifests in `assets/fonts/MANIFEST.json` and `assets/maps/CREDITS.json`.
