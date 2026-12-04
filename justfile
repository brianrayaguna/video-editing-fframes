clippy *ARGS:
    cargo clippy {{ARGS}} -- -D warnings

clippy-fix *ARGS:
    @just clippy --fix {{ARGS}}

# Check all workspace crates without unifying macOS Metal and Vulkan features.
[macos]
check:
    cargo check --workspace --exclude fframes_native_player
    cargo check -p fframes_native_player --no-default-features --features metal,audio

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
    cargo run --release -p {{episode}} -- preview {{ARGS}}

render episode *ARGS:
    cargo run --release -p {{episode}} -- render {{ARGS}}

inspect episode *ARGS:
    cargo run --release -p {{episode}} -- inspect {{ARGS}}

strip episode *ARGS:
    cargo run --release -p {{episode}} -- strip {{ARGS}}
