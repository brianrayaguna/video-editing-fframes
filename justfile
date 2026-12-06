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
    cargo test -p fframes_test_utils --no-default-features --features fframes/videotoolbox {{ARGS}}
    cargo test -p fframes-geoverum-kit --lib {{ARGS}}
    cargo test -p fframes-studio-kit --lib {{ARGS}}
    cargo test -p fframes-director {{ARGS}}

[linux]
test *ARGS:
    cargo test -p webvtt-parser {{ARGS}}
    cargo test -p fframes --lib {{ARGS}}
    cargo test -p fframes_test_utils --no-default-features {{ARGS}}
    cargo test -p fframes-geoverum-kit --lib {{ARGS}}
    cargo test -p fframes-studio-kit --lib {{ARGS}}
    cargo test -p fframes-director {{ARGS}}

[windows]
test *ARGS:
    cargo test -p webvtt-parser {{ARGS}}
    cargo test -p fframes --lib {{ARGS}}
    cargo test -p fframes_test_utils --no-default-features {{ARGS}}
    cargo test -p fframes-geoverum-kit --lib {{ARGS}}
    cargo test -p fframes-studio-kit --lib {{ARGS}}
    cargo test -p fframes-director {{ARGS}}

validate-spec episode:
    python3 brands/geoverum/analysis/validate_spec.py productions/{{episode}}/docs/episode_spec.json --siblings-dir productions --emit-ir productions/{{episode}}/output/director_ir.json

from-spec episode:
    cargo run --quiet -p fframes-director -- from-spec productions/{{episode}}/docs/studio_blueprint.json --out productions/{{episode}}/output/director_ir.json

director-validate ir_path:
    cargo run --quiet -p fframes-director -- validate {{ir_path}}

export-otio ir_path out_path *ARGS:
    cargo run --quiet -p fframes-director -- export-otio {{ir_path}} --out {{out_path}} {{ARGS}}

resolve-handoff episode *ARGS:
    python3 studio/pipeline/resolve_handoff.py --ir productions/{{episode}}/output/director_ir.json --out-dir productions/{{episode}}/output/resolve_handoff {{ARGS}}

audio-features audio out fps='30':
    python3 studio/pipeline/audio_features.py --audio {{audio}} --fps {{fps}} --out {{out}}

media-prep *ARGS:
    python3 studio/pipeline/media_prep.py {{ARGS}}

studio-qc video *ARGS:
    python3 studio/pipeline/studio_qc.py {{video}} {{ARGS}}

rights-audit episode *ARGS:
    python3 studio/pipeline/rights_audit.py productions/{{episode}}/docs/rights_manifest.json --json-out productions/{{episode}}/output/rights_audit.json {{ARGS}}

gate episode:
    python3 brands/geoverum/analysis/lint_anti_slop.py productions/{{episode}}
    python3 brands/geoverum/analysis/verify_craft.py --trace productions/{{episode}}/output/scene_trace.jsonl --spec productions/{{episode}}/docs/episode_spec.json

studio-test:
    cargo test -p fframes-director
    cargo test -p fframes-studio-kit --lib --features three_d,skia_tests
    cargo test -p fframes-geoverum-kit --lib
    python3 brands/geoverum/analysis/validate_spec.py --self-test
    python3 brands/geoverum/analysis/verify_craft.py --self-test
    python3 brands/geoverum/analysis/lint_anti_slop.py --self-test
    python3 brands/geoverum/analysis/analyze_samples.py --self-test
    python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v

preview episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- preview {{ARGS}}

render episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- render {{ARGS}}

inspect episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- inspect {{ARGS}}

strip episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- strip {{ARGS}}
