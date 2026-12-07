# Governed Brand registry & Visual Ledger

Brand management lets a creator list and validate registered channels, scaffold a new governed declarative Brand without touching `studio/` or engine code, reject forbidden legacy template keys, check a candidate Episode Blueprint against recent Visual Ledger history (`PASS`, `ADVISORY`, or `ACKNOWLEDGED`), and append released episodes atomically.

## Sub-features

- `brand-list-real` lists and validates the repository's real registered Brands (`geoverum`) read-only.
- `brand-init` scaffolds a schema-valid governed Brand (`brand.json`, `DIRECTING.md`, `visual_ledger.jsonl`, `README.md`) in the shadow repo.
- `brand-reject-legacy` rejects a Brand manifest containing forbidden template keys (`tokens`, `playbooks`, `exemplars`, `schemas`, `analysis`, `tools`).
- `ledger-check-pass` passes a visually distinct candidate Episode Blueprint with exit code `0`.
- `ledger-check-advisory` emits non-blocking advisories (`status: "ADVISORY"`, exit code `0`) when a candidate echoes recent palette/facets.
- `ledger-check-acknowledged` downgrades advisories to `status: "ACKNOWLEDGED"` (exit code `0`) when `visual_variety_rationale` is supplied.
- `ledger-record-persist` appends a released episode to `visual_ledger.jsonl`, confirms persistence via read-back, and rejects duplicate `episode_id`.

## How to get to it (user POV)

- Run `python3 studio/pipeline/brand.py list [--json]` (or `just brands` when `just` is installed).
- Run `python3 studio/pipeline/brand.py init <brand-id> [format/loudness flags]` (or `just new-brand <brand-id>`).
- Run `python3 studio/pipeline/visual_ledger.py check --blueprint <path> --brand <id>` (or `just ledger-check <episode> <brand>`).
- Run `python3 studio/pipeline/visual_ledger.py record --brand <id> --entry-json <path>` (or `just ledger-record <brand> <entry>`).

## Driving it with control-fframes

Preconditions:

- `.agents/skills/verify-fframes/scripts/control-fframes doctor --run-id v1` exits `0` with `"ok": true`.
- Shadow root `/tmp/fframes-verify-v1/shadow_root` contains Brand `verify-atlas` with 1 seeded entry (`verify-ep001-baseline`) and no Brand named `history-brief`.

- **List real Brands (read-only).** Query the real repository's Brand registry without mutating it. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step list-real --expect-exit 0 -- python3 studio/pipeline/brand.py list --json`. Exit code `0` and stdout contain a JSON array including `"brand_id": "geoverum"` with `"format": "1080x1920 (9:16) @ 30fps"`.
- **Scaffold a new Brand in shadow root.** Create `history-brief` in the isolated shadow directory. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step init-brand --expect-exit 0 -- python3 studio/pipeline/brand.py init history-brief --display-name "History Brief" --aspect 16:9 --width 1920 --height 1080 --fps 60 --repo-root /tmp/fframes-verify-v1/shadow_root`. Exit code `0` and stdout confirm scaffold creation under `/tmp/fframes-verify-v1/shadow_root/brands/history-brief`.
- **Confirm Brand persistence via read-back.** List Brands from the shadow root. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step list-shadow-after-init --expect-exit 0 --artifact /tmp/fframes-verify-v1/shadow_root/brands/history-brief/brand.json -- python3 studio/pipeline/brand.py list --json --repo-root /tmp/fframes-verify-v1/shadow_root`. Exit code `0` and stdout list both `history-brief` (`status: "uncalibrated"`, `1920x1080 @ 60fps (16:9)`, `ledger_episodes: 0`) and `verify-atlas` (`ledger_episodes: 1`).
- **Reject forbidden legacy template key.** Write a shadow Brand containing `"tokens": {}` and verify `brand.py list` fails fast. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step reject-legacy --expect-exit 2 -- python3 -c "import json, pathlib, subprocess, sys; d=pathlib.Path('/tmp/fframes-verify-v1/work/bad_root/brands/bad-brand'); d.mkdir(parents=True, exist_ok=True); (d/'brand.json').write_text(json.dumps({'schema_version':1,'brand_id':'bad-brand','display_name':'Bad','format':{'aspect_ratio':'9:16','width':1080,'height':1920,'fps':30},'audio':{'loudness_profile':'social_youtube'},'pacing':{'wpm_range':[140,200]},'editorial':{'voice':'x','anti_slop_rules':[]},'tokens':{}})); sys.exit(subprocess.run([sys.executable,'studio/pipeline/brand.py','list','--repo-root','/tmp/fframes-verify-v1/work/bad_root']).returncode)"`. Exit code `2` and stderr name the forbidden `tokens` key.
- **Check distinct blueprint (`PASS`).** Compare the seeded emerald-ochre candidate against `verify-atlas`. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step ledger-check-pass --expect-exit 0 --artifact /tmp/fframes-verify-v1/work/ledger_pass.json -- python3 studio/pipeline/visual_ledger.py check --blueprint /tmp/fframes-verify-v1/fixtures/episode_blueprint_valid.json --brand verify-atlas --repo-root /tmp/fframes-verify-v1/shadow_root --out /tmp/fframes-verify-v1/work/ledger_pass.json`. Exit code `0` and JSON output report `"status": "PASS"` with `"advisories": []`.
- **Check echoing blueprint (`ADVISORY`).** Compare the color/motif-echoing candidate against `verify-atlas`. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step ledger-check-advisory --expect-exit 0 --artifact /tmp/fframes-verify-v1/work/ledger_advisory.json -- python3 studio/pipeline/visual_ledger.py check --blueprint /tmp/fframes-verify-v1/fixtures/episode_blueprint_echo.json --brand verify-atlas --repo-root /tmp/fframes-verify-v1/shadow_root --out /tmp/fframes-verify-v1/work/ledger_advisory.json`. Exit code `0` (non-blocking) and JSON report `"status": "ADVISORY"` with `LEDGER_BACK_TO_BACK_PALETTE` and `LEDGER_HIGH_RECENT_SIMILARITY`.
- **Check echoing blueprint with rationale (`ACKNOWLEDGED`).** Run the same signature with `visual_variety_rationale`. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step ledger-check-ack --expect-exit 0 --artifact /tmp/fframes-verify-v1/work/ledger_ack.json -- python3 studio/pipeline/visual_ledger.py check --blueprint /tmp/fframes-verify-v1/fixtures/episode_blueprint_acknowledged.json --brand verify-atlas --repo-root /tmp/fframes-verify-v1/shadow_root --out /tmp/fframes-verify-v1/work/ledger_ack.json`. Exit code `0` and JSON report `"status": "ACKNOWLEDGED"` with the rationale preserved.
- **Record released episode and confirm persistence.** Append `verify-ep002-coastal-shift` to `verify-atlas`. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step ledger-record --expect-exit 0 --artifact /tmp/fframes-verify-v1/shadow_root/brands/verify-atlas/visual_ledger.jsonl -- python3 studio/pipeline/visual_ledger.py record --brand verify-atlas --entry-json /tmp/fframes-verify-v1/fixtures/ledger_entry_new.json --repo-root /tmp/fframes-verify-v1/shadow_root`, then re-run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step list-shadow-after-record --expect-exit 0 -- python3 studio/pipeline/brand.py list --json --repo-root /tmp/fframes-verify-v1/shadow_root`. The second read-only listing shows `verify-atlas` with `"ledger_episodes": 2`.
- **Reject duplicate episode ID.** Re-submit the same entry file. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature brand-and-visual-ledger --step ledger-record-duplicate --expect-exit 2 -- python3 studio/pipeline/visual_ledger.py record --brand verify-atlas --entry-json /tmp/fframes-verify-v1/fixtures/ledger_entry_new.json --repo-root /tmp/fframes-verify-v1/shadow_root`. Exit code `2` and stderr report `Duplicate episode_id 'verify-ep002-coastal-shift'`.

## Gotchas

- Never omit `--repo-root /tmp/fframes-verify-v1/shadow_root` on `brand.py init` or `visual_ledger.py record`; omitting it writes into the real repository's `brands/` directory.
- `visual_ledger.py check` intentionally exits `0` on `ADVISORY` and `ACKNOWLEDGED` because the Visual Ledger is a soft guardrail. Always assert the JSON `"status"` field, not only the exit code.
- `brand.py init` sets `"status": "uncalibrated"` by default; active Brands are switched to `"active"` after editorial calibration.
