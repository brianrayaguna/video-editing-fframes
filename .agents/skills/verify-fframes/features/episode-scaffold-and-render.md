# Episode scaffolding, frame inspection & video rendering

Episode authoring lets a creator scaffold a standalone Rust video crate via `cargo-fframes`, build it offline against the local engine, inspect its timeline and frame diagnostics, render PNG frames, SVGs, and contact strips, and encode an `.mp4` video verified via `ffprobe`.

## Sub-features

- `scaffold-episode` generates a runnable standalone video crate outside the root workspace without modifying root `Cargo.toml`.
- `build-episode-offline` compiles the scaffolded crate into `target/release/verify-<run_id>` using the shared Cargo cache.
- `cli-timeline` prints scene structure, FPS, resolution, and frame count as JSON.
- `cli-inspect` checks frames for missing media, missing fonts, clipped text, invalid SVG, and panics with zero findings.
- `cli-frame-and-svg` renders a full-resolution PNG frame and its resolved SVG sidecar.
- `cli-strip` generates a labelled multi-frame contact sheet (`strip.png`).
- `cli-render-draft` encodes a half-resolution draft `.mp4` clip and confirms stream metadata with `ffprobe`.

## How to get to it (user POV)

- Run `./target/debug/cargo-fframes new <name> [options] --yes` (or `cargo fframes new` when installed on `PATH`).
- Build and run episode CLI commands (`timeline`, `inspect`, `frame`, `strip`, `onion`, `svg`, `audio`, `render`) directly against `./target/release/<bin>` or via `just preview / render / inspect / strip <episode>`.
- Open the live GPU playback window with `./target/release/<bin> preview` on GPU-enabled Skia crates (interactive GUI surface; skipped in headless verification).

## Driving it with control-fframes

Preconditions:

- `.agents/skills/verify-fframes/scripts/control-fframes doctor --run-id v1` exits `0` with `"ok": true`.
- No directory exists at `/tmp/fframes-verify-v1/work/verify-v1`.

- **Scaffold standalone episode crate.** Create a portrait 30 fps CPU-backend crate pointing at the local checkout (`--fframes-path .`) without touching root `Cargo.toml`. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature episode-scaffold-and-render --step scaffold --expect-exit 0 -- ./target/debug/cargo-fframes new verify-v1 --title "Verify Render" --template single-scene --backend cpu --format portrait --fps 30 --dir /tmp/fframes-verify-v1/work/verify-v1 --fframes-path . --yes`. Exit code `0`, stdout prints `Created /tmp/fframes-verify-v1/work/verify-v1 (1080x1920 @ 30 fps, built-in CPU)`, and `git status` shows root `Cargo.toml` unchanged.
- **Register temporary release binary for teardown.** Register `verify-v1` so cleanup removes it from `target/release/`. Run `.agents/skills/verify-fframes/scripts/control-fframes register-bin --run-id v1 --name verify-v1`. Exit code `0` and JSON output lists `"verify-v1"` in `"owned_binaries"`.
- **Build episode binary offline.** Seed `Cargo.lock` from the workspace and build using the shared `target/` directory with `fframes/videotoolbox` on macOS (reuses cached prebuilt FFmpeg). Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature episode-scaffold-and-render --step build-release --expect-exit 0 -- sh -c "cp Cargo.lock /tmp/fframes-verify-v1/work/verify-v1/Cargo.lock && cargo build --release --offline --manifest-path /tmp/fframes-verify-v1/work/verify-v1/Cargo.toml --target-dir target --features fframes/videotoolbox"`. Exit code `0` and `./target/release/verify-v1` is created.
- **Query timeline JSON.** Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature episode-scaffold-and-render --step timeline --expect-exit 0 -- ./target/release/verify-v1 timeline --json`. Exit code `0` and stdout JSON report `"fps": 30`, `"width": 1080`, `"height": 1920`, `"duration_frames": 180`.
- **Inspect frames for defects.** Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature episode-scaffold-and-render --step inspect --expect-exit 0 -- ./target/release/verify-v1 inspect --json`. Exit code `0` and stdout JSON report `"checked_frames": 27`, `"findings": []`.
- **Render single frame and resolved SVG.** Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature episode-scaffold-and-render --step frame-and-svg --expect-exit 0 --artifact /tmp/fframes-verify-v1/work/frames -- ./target/release/verify-v1 frame 1s --svg -o /tmp/fframes-verify-v1/work/frames`. Exit code `0` and `/tmp/fframes-verify-v1/work/frames/` contains non-empty `1s.png` and `1s.svg`.
- **Render contact sheet strip.** Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature episode-scaffold-and-render --step strip --expect-exit 0 --artifact /tmp/fframes-verify-v1/work/strip.png -- ./target/release/verify-v1 strip -n 4 -o /tmp/fframes-verify-v1/work/strip.png`. Exit code `0`, stdout lists 4 sampled frame indices, and `strip.png` is non-empty and visually readable.
- **Render draft `.mp4` clip.** Encode the first second at draft resolution. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature episode-scaffold-and-render --step render-draft --expect-exit 0 --artifact /tmp/fframes-verify-v1/work/draft.mp4 -- ./target/release/verify-v1 render 0..1s --draft -o /tmp/fframes-verify-v1/work/draft.mp4`. Exit code `0` and `/tmp/fframes-verify-v1/work/draft.mp4` is written while intermediate segment files stay inside `/tmp/fframes-verify-v1/tmp/fframes-*`.
- **Verify encoded video streams with `ffprobe`.** Inspect the rendered `.mp4`. Run `.agents/skills/verify-fframes/scripts/control-fframes run --run-id v1 --feature episode-scaffold-and-render --step ffprobe-draft --expect-exit 0 -- ffprobe -v error -print_format json -show_streams -show_format /tmp/fframes-verify-v1/work/draft.mp4`. Exit code `0` and JSON output confirm `codec_name: "h264"`, `width: 540`, `height: 960`, `r_frame_rate: "30/1"`, `nb_frames: "30"`.

## Gotchas

- On macOS inside offline sandboxes, `cargo-fframes new` generates `fframes` features `["h264", "libav-agree-gpl"]` without `"videotoolbox"`. Omitting `--features fframes/videotoolbox` forces `ffmpeg-sys-fframes` to download a non-videotoolbox archive from GitHub and fails offline. Always pass `--features fframes/videotoolbox` on macOS (or add `"videotoolbox"` to the crate's `Cargo.toml`).
- Scaffolding a crate inside the repository tree causes `cargo-fframes` to register it in root `Cargo.toml` `members`. Always pass `--dir /tmp/fframes-verify-<run_id>/work/<name>` so the checkout stays clean.
- Always inspect the copied `strip.png` and `frames/1s.png` visually (for example, via `read_file`) rather than trusting non-zero byte size alone.
- `preview` opens a blocking native GPU window (`fframes_native_player`) and is not available with `--backend cpu`. Report `preview` as skipped/unreachable in headless runs; never claim `strip` or `render` verified the interactive window.
