# Brands (`brands/`)

Each recurring channel lives in its own isolated subfolder under `brands/<brand-id>/` as a governed **Show Package** so multiple channels coexist cleanly without modifying `studio/` or core `fframes*` crates. See [ADR-0002](../docs/adr/0002-governed-brand-show-package.md) and [GLOSSARY.md](../GLOSSARY.md).

## Standard Layout

```text
brands/
└── <brand-id>/
    ├── brand.json           # Machine-enforced contract (schema_version: 1, studio/schemas/brand.schema.json)
    ├── DIRECTING.md         # Human & agent Directing Guide (voice, visual worlds, rhythm, anti-slop rules)
    ├── visual_ledger.jsonl  # Append-only Visual Ledger of released Episode choices
    ├── README.md            # Channel overview & Show Package inventory
    └── kit/                 # OPTIONAL: modular Rust Show Package crate (tested by `just studio-test`)
```

## Common Commands

```bash
just brands                                         # List & validate all registered Brands + ledger counts
just new-brand <brand-id>                           # Scaffold brand.json, DIRECTING.md, visual_ledger.jsonl, README.md
just new-brand <brand-id> --aspect 16:9 --width 1920 --height 1080 --fps 60
just ledger-check <brand>/<ep001-topic> <brand-id>  # Soft pre-production variety check
just ledger-record <brand-id> <entry.json>          # Record a released Episode to visual_ledger.jsonl
```

## Seam Rules

- **In `brand.json`:** Machine-enforced technical and governance contracts only (format, loudness, narration WPM, lead/prelap, concise editorial metadata, kit reference, and **Visual Ledger** config including optional `tracked_facets`).
- **In `DIRECTING.md`:** Narrative voice, visual worlds, retention archetypes, camera/pacing rhythm principles, and anti-slop boundaries in clean Markdown (no Rust symbol names or single-**Episode** spoilers).
- **In `kit/`:** Reusable **Show Package** graphics organized in submodules (`theme`, `typography`, `callouts`, `data`, `stages`) using typed config structs. Promote an **Episode** graphic into `kit/` only after 2+ **Episodes** genuinely reuse it.
- **Forbidden in `brands/<brand-id>/`:** Exemplar screenshot libraries, per-**Brand** Python validator scripts, **Domain Tools**, or single-**Episode** props/copy.
