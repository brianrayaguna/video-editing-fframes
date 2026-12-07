# Episode Blueprint, Director IR & Resolve OTIO handoff

The Director pipeline compiles an Episode Blueprint into a rational-time `DirectorTimeline` IR, validates narrative value shifts and continuity invariants, inspects compiled act and beat windows, exports DaVinci Resolve OpenTimelineIO (`.otio`), and packages a portable `.otiod` directory and `.otioz` archive with probed video media.

## Sub-features

- `director-from-spec` compiles a valid `episode_blueprint.json` into `director_ir.json`.
- `director-validate` checks compiled IR acts, beats, McKee value shifts, and continuity rules.
- `director-inspect` outputs compiled frame windows in human-readable and `--json` formats.
- `director-reject-invalid` fails fast on a blueprint violating structural rules (fewer than 3 styleframes).
- `director-export-otio` generates a Resolve-compatible `.otio` timeline with `SMPTE_Dissolve` transitions.
- `resolve-handoff-bundle` probes video media with `ffprobe` and packages a portable `.otiod` directory and `.otioz` archive.

## How to get to it (user POV)

- Run `./target/debug/fframes-director from-spec <episode_blueprint.json> --out <director_ir.json>` (or `just from-spec <episode>`).
- Run `./target/debug/fframes-director validate <director_ir.json>` (or `just director-validate <ir>`).
- Run `./target/debug/fframes-director inspect <director_ir.json> [--json]`.
- Run `./target/debug/fframes-director export-otio <director_ir.json> --out <out.otio> [options]` (or `just export-otio <ir> <out>`).
- Run `python3 studio/pipeline/resolve_handoff.py --ir <director_ir.json> --out-dir <dir> [options]` (or `just resolve-handoff <episode>`).

## Driving it with control-fframes

Preconditions:

- `.agents/skills/verify-fframes/scripts/control-fframes doctor --run-id v1` exits `0` with `"ok": true`.
- `/tmp/fframes-verify-v1/fixtures/episode_blueprint_valid.json` (4.0s / 120 frames, 1080×1920 @ 30 fps) and `/tmp/fframes-verify-v1/fixtures/sample_bt709_9x16.mp4` exist.

- **Compile valid Episode Blueprint.** Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature blueprint-director-otio --step from-spec --expect-exit 0 --artifact /tmp/fframes-verify-v1/work/director_ir.json -- ./target/debug/fframes-director from-spec /tmp/fframes-verify-v1/fixtures/episode_blueprint_valid.json --out /tmp/fframes-verify-v1/work/director_ir.json`. Exit code `0`, stdout JSON reports `"status": "PASS"`, `"acts": 2`, `"beats": 2`, and `director_ir.json` is written.
- **Validate compiled IR.** Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature blueprint-director-otio --step validate-ir --expect-exit 0 -- ./target/debug/fframes-director validate /tmp/fframes-verify-v1/work/director_ir.json`. Exit code `0` and stdout JSON report `"status": "PASS"`, `"total_frames": 120`, `"errors": []`.
- **Inspect compiled windows.** Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature blueprint-director-otio --step inspect-ir-json --expect-exit 0 -- ./target/debug/fframes-director inspect /tmp/fframes-verify-v1/work/director_ir.json --json`. Exit code `0` and stdout JSON list `act1` `[0..60)` and `act2` `[60..120)` along with `b1` and `b2`.
- **Reject malformed blueprint.** Feed the 2-styleframe blueprint to `from-spec`. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature blueprint-director-otio --step reject-invalid-spec --expect-exit 1 -- ./target/debug/fframes-director from-spec /tmp/fframes-verify-v1/fixtures/episode_blueprint_invalid.json --out /tmp/fframes-verify-v1/work/should_not_exist.json`. Exit code `1`, stderr explains the styleframe count violation (`3..=5`), and `should_not_exist.json` is not created.
- **Export Resolve OTIO directly.** Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature blueprint-director-otio --step export-otio --expect-exit 0 --artifact /tmp/fframes-verify-v1/work/timeline.otio -- ./target/debug/fframes-director export-otio /tmp/fframes-verify-v1/work/director_ir.json --out /tmp/fframes-verify-v1/work/timeline.otio --split-by act --video-master /tmp/fframes-verify-v1/fixtures/sample_bt709_9x16.mp4 --media-frames 120 --emit-transitions`. Exit code `0`, stdout reports `"status": "OK"`, `"total_frames": 120`, and `timeline.otio` contains `Timeline.1` with `SMPTE_Dissolve`.
- **Package `.otiod` and `.otioz` handoff bundle.** Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature blueprint-director-otio --step resolve-handoff --expect-exit 0 --artifact /tmp/fframes-verify-v1/work/resolve_handoff -- python3 studio/pipeline/resolve_handoff.py --ir /tmp/fframes-verify-v1/work/director_ir.json --out-dir /tmp/fframes-verify-v1/work/resolve_handoff --video-master /tmp/fframes-verify-v1/fixtures/sample_bt709_9x16.mp4 --emit-transitions --otioz --copy-media --json`. Exit code `0`, stdout JSON reports `"status": "OK"`, and `/tmp/fframes-verify-v1/work/resolve_handoff/` contains both the `.otiod` directory and the `.otioz` archive.
- **Verify archive side effects.** Inspect the `.otioz` zip contents without mutating it. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature blueprint-director-otio --step verify-otioz-contents --expect-exit 0 -- python3 -c "import json, pathlib, zipfile; z = next(pathlib.Path('/tmp/fframes-verify-v1/work/resolve_handoff').glob('*.otioz')); names = zipfile.ZipFile(z).namelist(); print(json.dumps({'archive': z.name, 'entries': names}, indent=2)); assert 'content.otio' in names and 'version.json' in names"`. Exit code `0` and stdout confirm `content.otio`, `version.json`, and `media/sample_bt709_9x16.mp4` inside the archive.

## Gotchas

- `resolve_handoff.py` invokes `cargo run --quiet -p fframes-director -- export-otio` internally unless `fframes-director` is already compiled in `target/debug/`; running `launch` first keeps the binary warm and offline-ready.
- If `--video-master` frame count or FPS disagrees with `director_ir.json` (for example, a 2s clip for a 4s IR), `resolve_handoff.py` fails intentionally. Seeded `sample_bt709_9x16.mp4` is 4.0s @ 30 fps (120 frames) to match `episode_blueprint_valid.json`.
- Always pass `--copy-media` when packaging across filesystems (e.g., `/tmp` vs home directory) so hardlinking does not fail with `EXDEV`.
