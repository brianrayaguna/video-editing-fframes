clippy *ARGS:
    cargo clippy {{ARGS}} -- -D warnings

clippy-fix *ARGS:
    @just clippy --fix {{ARGS}}

# Check all workspace crates without unifying macOS Metal and Vulkan features.
[macos]
check:
    cargo check --workspace --exclude fframes_native_player --exclude fframes_skia_renderer --features fframes/videotoolbox
    cargo check -p fframes_skia_renderer --features metal,fframes/videotoolbox
    cargo check -p fframes_native_player --no-default-features --features metal,audio,fframes/videotoolbox

[linux]
check:
    cargo check --workspace

[windows]
check:
    cargo check --workspace

[macos]
test *ARGS:
    cargo test -p webvtt-parser {{ARGS}}
    cargo test -p fframes --features videotoolbox --lib {{ARGS}}
    cargo test -p fframes_test_utils --no-default-features {{ARGS}}
    cargo test -p fframes-geoverum-kit --lib {{ARGS}}

[linux]
test *ARGS:
    cargo test -p webvtt-parser {{ARGS}}
    cargo test -p fframes --lib {{ARGS}}
    cargo test -p fframes_test_utils --no-default-features {{ARGS}}
    cargo test -p fframes-geoverum-kit --lib {{ARGS}}

[windows]
test *ARGS:
    cargo test -p webvtt-parser {{ARGS}}
    cargo test -p fframes --lib {{ARGS}}
    cargo test -p fframes_test_utils --no-default-features {{ARGS}}
    cargo test -p fframes-geoverum-kit --lib {{ARGS}}

preview episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- preview {{ARGS}}

render episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- render {{ARGS}}

inspect episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- inspect {{ARGS}}

strip episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- strip {{ARGS}}
