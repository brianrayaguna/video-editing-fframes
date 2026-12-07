# `video-editing-fframes` verification map

This directory is the maintained source for verifying the user-facing behavior of `video-editing-fframes`. Read this index before driving the workspace, then use the matching feature file as the recipe.

## Baseline preconditions

- Launch an isolated verification run from the repository root with `.agents/skills/verify-fframes/scripts/control-fframes launch --run-id v1` (substitute any unique slug for `v1` when running concurrently).
- Verify `/tmp/fframes-verify-v1/` (scratch workspace + shadow `brands/`) and `/tmp/fframes-verify-evidence-v1/` (preserved proof directory) exist and are distinct.
- Confirm seeded fixtures exist in `/tmp/fframes-verify-v1/fixtures/` and shadow Brand `verify-atlas` (with 1 historical ledger entry `verify-ep001-baseline`) exists in `/tmp/fframes-verify-v1/shadow_root/brands/verify-atlas/`.
- Run `.agents/skills/verify-fframes/scripts/control-fframes doctor --run-id v1` and require exit code `0` and `"ok": true`.
- Never mutate the real repository's `brands/` or `productions/` directories during verification.

## Driving conventions

- Start every recipe from the baseline state unless its preconditions say otherwise.
- Invoke real workspace CLIs (`target/debug/fframes-director`, `target/debug/cargo-fframes`, `python3 studio/pipeline/*.py`, `python3 studio/tools/...`, and compiled episode binaries) directly through `control-fframes run` — never assume `just` is installed on `PATH`.
- Treat every command as literal (substituting only your chosen `--run-id` for `v1` if running concurrently). Keep quoted flags, JSON paths, and expected exit codes unchanged.
- Prefer structured JSON outputs (`--json`, `--out`, `--json-out`, `ffprobe -print_format json`) and exact exit codes over parsing prose.
- Register every temporary compiled episode binary (`verify-*`) via `control-fframes register-bin` before building it in `target/release/`.
- Always run `control-fframes cleanup --run-id v1` after finishing (including failed runs); cleanup removes scratch state and registered `verify-*` binaries while preserving `/tmp/fframes-verify-evidence-v1/`.

## Proof and skip reporting

- Capture the user action and the resulting state, not only the final output.
- CLI proof includes the command, stdout, stderr, and exit code recorded in `/tmp/fframes-verify-evidence-v1/<feature>/<step>.proof.json`.
- Mutation proof includes a second read-only command confirming the stored state persisted.
- Media proof includes copied `.png`, `.mp4`, or `.otio`/`.otioz` artifacts logged in `artifacts.jsonl`, verified via `ffprobe` for video streams or direct image inspection for PNG outputs.
- Record the feature ID and entry point used with every artifact.
- Report an unreachable entry point (such as the GUI-only native `preview` player in headless runs) with the attempted command and unmet precondition. Do not claim a skipped entry point was verified through another path.

## Feature entry contract

Each feature file starts with an H1 title and one paragraph describing the user-visible behavior. It then uses exactly four H2 sections in this order.

1. `Sub-features` lists short IDs with one line for each behavior.
2. `How to get to it (user POV)` lists every user entry point.
3. `Driving it with control-fframes` starts with `Preconditions:` and uses labeled bullets that pair each user action with an exact command and observable result.
4. `Gotchas` lists traps that can waste or invalidate a verification run.

Keep implementation details out of the map. Name only user paths, stable handles, required state, commands, and observable proof.

## Features

- [Governed Brand registry & Visual Ledger](./brand-and-visual-ledger.md) covers listing registered Brands, scaffolding a new Brand, rejecting forbidden legacy template keys, soft pre-production Visual Ledger variety checks (`PASS`/`ADVISORY`/`ACKNOWLEDGED`), and append-only episode recording.
- [Episode Blueprint, Director IR & Resolve OTIO handoff](./blueprint-director-otio.md) covers compiling an Episode Blueprint to Director IR, validating and inspecting acts/beats, exporting Resolve OTIO, packaging `.otiod`/`.otioz` bundles, and rejecting malformed blueprints.
- [Episode scaffolding, frame inspection & video rendering](./episode-scaffold-and-render.md) covers `cargo-fframes new`, offline release compilation, `timeline`, `inspect`, `frame`, `strip`, and `render --draft` verified with `ffprobe`.
- [Voice alignment, mastering QC, rights audit & Critic loop](./voice-qc-rights-and-critic.md) covers `voice_align.py`, `studio_qc.py` (with Brand format/loudness corridors and `scopes.png`), `rights_audit.py`, and multi-iteration `critic_loop.py` beat freezing and fault routing.
- [Uniform DAG orchestrator & Domain Tools](./studio-orchestrator-and-tools.md) covers `orchestrator.py` (`--dry-run` and live episode execution), `fetch_hd_map.py --dry-run` side-effect verification, and `analyze_samples.py --gate-mp4` telemetry gating.
