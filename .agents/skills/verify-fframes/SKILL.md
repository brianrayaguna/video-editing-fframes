---
name: verify-fframes
description: >-
  Drive and prove real user-facing behavior of video-editing-fframes across its multi-CLI surface:
  Studio pipeline CLIs (brand, visual_ledger, voice_align, studio_qc, rights_audit, critic_loop,
  resolve_handoff, orchestrator), fframes-director (from-spec, validate, inspect, export-otio),
  cargo-fframes + fframes::cli video rendering (timeline, inspect, frame, strip, render), and
  Studio Domain Tools (fetch_hd_map, analyze_samples). Reach for this skill whenever verifying
  changes, proving CLI or rendering behavior end to end, or capturing reproducible verification
  evidence without mutating real brands/ or productions/.
---

# Verify `video-editing-fframes`

Drive the real `video-editing-fframes` binaries and Python pipeline scripts in an isolated per-run workspace, capture command transcripts and media artifacts as proof, and tear down scratch state without deleting the proof.

## Surface & Isolation

- **Primary surface (multi-CLI, short-lived processes):**
  1. **Studio Pipeline CLIs** (`studio/pipeline/*.py`): `brand.py`, `visual_ledger.py`, `voice_align.py`, `studio_qc.py`, `rights_audit.py`, `critic_loop.py`, `resolve_handoff.py`, `audio_features.py`, `media_prep.py`, and `orchestrator.py`.
  2. **Director CLI** (`target/debug/fframes-director`): `from-spec`, `validate`, `inspect`, and `export-otio`.
  3. **Episode Video CLI** (`target/debug/cargo-fframes` + compiled `fframes::cli` video binaries): `new`, `timeline`, `inspect`, `frame`, `strip`, `onion`, `svg`, `audio`, and `render`.
  4. **Studio Domain Tools** (`studio/tools/`): `cartography/fetch_hd_map.py` and `telemetry/analyze_samples.py`.
- **Secondary surface (interactive GUI, not headlessly drivable):** `fframes::cli` `preview` (`fframes_native_player`) opens a live Metal/Vulkan playback window and blocks until `q` is pressed. Verify headless rendering via `timeline`, `inspect`, `frame`, `strip`, `render`, and `ffprobe`; do not attempt to drive `preview` headlessly.
- **No `just` dependency:** `justfile` recipes are convenience aliases, but `just` is not guaranteed on `PATH`. Always invoke `cargo`, `target/debug/*`, and `python3` directly through `control-fframes`.
- **Concurrent run isolation:** Two runs can execute side by side with distinct `--run-id <id>` values. Each run owns:
  - Scratch root `/tmp/fframes-verify-<run_id>/` (`shadow_root/brands/`, `fixtures/`, `work/`, and `tmp/` assigned to `TMPDIR` so `fframes render` intermediate `fframes-<uuid>` folders stay contained).
  - Separate evidence directory `/tmp/fframes-verify-evidence-<run_id>/` (or custom `--evidence-dir` outside `run_dir`).
- **Shared-resource caveats:**
  - Never mutate the repository's real `brands/` or `productions/` during verification. Pass `--repo-root /tmp/fframes-verify-<run_id>/shadow_root` for any mutating `brand.py` or `visual_ledger.py` command.
  - Cargo builds sharing `<repo>/target/` serialize on Cargo's advisory `.cargo-lock`. Name every temporary verification episode crate `verify-<run_id>` (always prefixed with `verify-`) and register it with `control-fframes register-bin` so concurrent runs never collide in `target/release/` and teardown removes only that run's binary.

## Launch

There is no background server to keep alive. Launch builds the workspace Rust CLIs once, initializes an isolated disposable workspace from an empty directory, seeds a shadow Brand (`verify-atlas` with 1 historical Visual Ledger episode) through the real `brand.py` and `visual_ledger.py` CLIs, and generates all verification fixtures (including a 4.0s 1080×1920 @ 30 fps BT.709 48 kHz synthetic clip `sample_bt709_9x16.mp4`).

Run from the repository root:

```bash
.agents/skills/verify-fframes/scripts/control-fframes launch --run-id v1
```

Optional flags:

- `--evidence-dir <path>` — write proof transcripts and artifacts to a custom directory outside `/tmp/fframes-verify-<run_id>/`.
- `--skip-build` — reuse already-built `target/debug/fframes-director` and `target/debug/cargo-fframes` when iterating on Python scripts.

**Ready signal:** Exit code `0` and JSON output containing `"status": "READY"`, `"run_dir"`, `"evidence_dir"`, `"binaries"`, and `"paths"`. The workspace is not usable until `sample_bt709_9x16.mp4` and `shadow_root/brands/verify-atlas/visual_ledger.jsonl` are seeded and printed in `"paths"`.

Inspect all resolved paths for a run at any time:

```bash
.agents/skills/verify-fframes/scripts/control-fframes env --run-id v1
```

Teardown always uses `control-fframes cleanup --run-id <id>` (see **Cleanup**).

## Doctor

Run this read-only check before driving any feature and whenever behavior looks off:

```bash
.agents/skills/verify-fframes/scripts/control-fframes doctor --run-id v1
```

Doctor verifies, without mutating state:

- `state.json` exists and belongs to `--run-id v1`.
- Current `git rev-parse --short HEAD` matches the revision recorded at launch (detects stale binaries after a checkout or commit).
- `target/debug/fframes-director` and `target/debug/cargo-fframes` exist and are executable.
- `python3`, `ffmpeg`, `ffprobe`, and `cargo` are on `PATH` and prints their version lines.
- `shadow_root/brands/verify-atlas/brand.json` exists and is isolated from `<repo>/brands/`.
- `sample_bt709_9x16.mp4` exists and is non-empty.
- `evidence_dir` is writable and lives strictly outside `run_dir`.

Require exit code `0` and `"ok": true` before proceeding.

## Drive

Drive every user-facing command through `control-fframes run` so `TMPDIR` is isolated and every step's exact command, exit code, stdout, stderr, and copied artifacts are recorded automatically:

```bash
.agents/skills/verify-fframes/scripts/control-fframes run \
  --run-id v1 \
  --feature <feature-id> \
  --step <step-name> \
  --expect-exit 0 \
  --artifact <optional-output-path> \
  -- <real-command-and-args>
```

Driving handles (prefer structured CLI JSON outputs and real exit codes over fragile line scraping):

- **Brand & Ledger:** `python3 studio/pipeline/brand.py list --json --repo-root <shadow_root>`, `brand.py init`, `visual_ledger.py check`, `visual_ledger.py record`.
- **Director & Resolve:** `./target/debug/fframes-director from-spec|validate|inspect --json|export-otio` and `python3 studio/pipeline/resolve_handoff.py --json`.
- **Episode scaffolding & rendering:** `./target/debug/cargo-fframes new <verify-name> --backend cpu --fframes-path <repo> --dir <work_dir>/<verify-name> --yes`, `cargo build --release --offline --manifest-path ... --target-dir target --features fframes/videotoolbox`, then `./target/release/<verify-name> timeline --json`, `inspect --json`, `frame`, `strip`, and `render --draft`.
- **QC, Voice, Rights, Critic, Orchestrator & Domain Tools:** `python3 studio/pipeline/{voice_align,studio_qc,rights_audit,critic_loop,orchestrator}.py` and `python3 studio/tools/{cartography/fetch_hd_map,telemetry/analyze_samples}.py`.

Follow the exact per-feature recipes in [`features/README.md`](./features/README.md).

## Evidence

All proof lives in `/tmp/fframes-verify-evidence-<run_id>/` (or the `--evidence-dir` passed to `launch`), strictly outside the disposable scratch `run_dir`:

```text
/tmp/fframes-verify-evidence-<run_id>/
└── <feature-id>/
    ├── <step-name>.proof.json   # command, cwd, exit_code, expected_exit, stdout, stderr, recorded_at
    ├── artifacts.jsonl          # sha256, byte size, and destination paths for copied proof artifacts
    └── <copied artifacts>       # .png strips/frames/scopes, .mp4 renders, .json reports, .otio/.otiod/.otioz
```

**Proof standards:**

- Exercise the real user CLI path end to end — never import internal Python helpers or bypass schema/validation checks to fabricate a pass.
- Capture both the action and the resulting state: for mutations (e.g., `brand.py init`, `visual_ledger.py record`), run a second read-only command (`brand.py list --json`, `visual_ledger.py check`) to prove persistence.
- Verify side effects alongside stdout/exit code:
  - Encoded `.mp4` files: verify stream metadata with `ffprobe -v error -print_format json -show_streams -show_format`.
  - Visual outputs (`strip.png`, `frames/*.png`, `scopes.png`): confirm non-empty file size and inspect the rendered image directly before claiming visual success.
  - Archives (`.otioz`, `.otiod`): verify expected timeline and media entries inside the bundle.
- **Dry-run verification:** Whenever a safe path uses `--dry-run` (such as `fetch_hd_map.py --dry-run` or `orchestrator.py --dry-run`), observe what it actually writes or skips:
  - `fetch_hd_map.py --dry-run` computes the Mercator tile grid and license credits to stdout, makes zero network calls, and does **not** create `--out-dir`.
  - `orchestrator.py --dry-run` executes zero subprocesses and writes only `<out_dir>/pipeline_summary.json` with `"status": "DRY_RUN"`.

## Cleanup

Tear down after every verification run — including failed iterations — so scratch crates, temporary binaries, and `TMPDIR` render directories never accumulate:

```bash
.agents/skills/verify-fframes/scripts/control-fframes cleanup --run-id v1
```

Cleanup guarantees:

- Deletes only `verify-*` binaries registered in `state.json` (`owned_binaries`) from `target/release/` (along with matching `.d` and `lib<snake>.*` files). Real episode binaries in `target/release/` are never touched.
- Deletes `/tmp/fframes-verify-<run_id>/` (shadow `brands/`, fixtures, scaffolded scratch crates, and `tmp/fframes-*`).
- Never kills processes by name; all CLI drives are synchronous and exit before returning.
- Never removes `evidence_dir`; exits `0` only if `evidence_dir` still exists and prints `"evidence_preserved": true` with the full list of surviving proof files.

## Helpers

The skill ships one executable stdlib-only helper script:

- **Path:** `.agents/skills/verify-fframes/scripts/control-fframes`
- **Invocations:**
  - `launch [--run-id <id>] [--evidence-dir <path>] [--skip-build]` — build CLI binaries and seed isolated scratch workspace + fixtures.
  - `doctor --run-id <id>` — read-only health and isolation check.
  - `env --run-id <id> [--json]` — print resolved paths for the run.
  - `run --run-id <id> --feature <feature> --step <step> [--expect-exit <n>] [--cwd <dir>] [--artifact <path>]... -- <cmd...>` — execute a real CLI command with isolated `TMPDIR`, capture `<step>.proof.json`, and copy any `--artifact` files into `evidence_dir`.
  - `record-artifact --run-id <id> --feature <feature> --src <path> [--name <dest>]` — copy an existing file or directory into `evidence_dir/<feature>/` and append its SHA-256 record to `artifacts.jsonl`.
  - `register-bin --run-id <id> --name <verify-bin>` — register a temporary `verify-*` crate binary built in `target/release/` so `cleanup` deletes it.
  - `cleanup --run-id <id>` — remove scratch workspace and registered temp binaries while preserving and verifying `evidence_dir`.

## Feature Map

Read [`features/README.md`](./features/README.md) before driving features, then follow the matching feature recipe:

- [`features/brand-and-visual-ledger.md`](./features/brand-and-visual-ledger.md) — Governed Brand discovery, scaffolding, legacy-key rejection, and Visual Ledger variety checks/recording.
- [`features/blueprint-director-otio.md`](./features/blueprint-director-otio.md) — Episode Blueprint compilation, Director IR validation/inspection, OTIO export, and DaVinci Resolve `.otiod`/`.otioz` handoff packaging.
- [`features/episode-scaffold-and-render.md`](./features/episode-scaffold-and-render.md) — `cargo-fframes new` episode scaffolding, offline build, `timeline`, `inspect`, `frame`, `strip`, and `render --draft` verified with `ffprobe`.
- [`features/voice-qc-rights-and-critic.md`](./features/voice-qc-rights-and-critic.md) — `voice_align.py`, `studio_qc.py` (with Brand format/loudness corridors and `scopes.png`), `rights_audit.py`, and multi-iteration `critic_loop.py` beat freezing & fault routing.
- [`features/studio-orchestrator-and-tools.md`](./features/studio-orchestrator-and-tools.md) — Uniform `orchestrator.py` DAG (`--dry-run` and live episode execution), `fetch_hd_map.py --dry-run`, and `analyze_samples.py --gate-mp4`.
