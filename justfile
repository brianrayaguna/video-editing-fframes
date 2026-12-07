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
    cargo test -p fframes-studio-kit --lib {{ARGS}}
    cargo test -p fframes-director {{ARGS}}

[linux]
test *ARGS:
    cargo test -p webvtt-parser {{ARGS}}
    cargo test -p fframes --lib {{ARGS}}
    cargo test -p fframes_test_utils --no-default-features {{ARGS}}
    cargo test -p fframes-studio-kit --lib {{ARGS}}
    cargo test -p fframes-director {{ARGS}}

[windows]
test *ARGS:
    cargo test -p webvtt-parser {{ARGS}}
    cargo test -p fframes --lib {{ARGS}}
    cargo test -p fframes_test_utils --no-default-features {{ARGS}}
    cargo test -p fframes-studio-kit --lib {{ARGS}}
    cargo test -p fframes-director {{ARGS}}

from-spec episode:
    cargo run --quiet -p fframes-director -- from-spec productions/{{episode}}/docs/episode_blueprint.json --out productions/{{episode}}/output/director_ir.json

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

asset-gate episode brand='studio-default' *ARGS:
    python3 studio/pipeline/asset_gate.py --blueprint productions/{{episode}}/docs/episode_blueprint.json --target-dir productions/{{episode}} --brand {{brand}} {{ARGS}}

telemetry-gate video *ARGS:
    python3 studio/pipeline/telemetry_gate.py {{video}} {{ARGS}}

rights-audit episode *ARGS:
    python3 studio/pipeline/rights_audit.py productions/{{episode}}/docs/rights_manifest.json --json-out productions/{{episode}}/output/rights_audit.json {{ARGS}}

fetch-map *ARGS:
    python3 studio/tools/cartography/fetch_hd_map.py {{ARGS}}

analyze-reference *ARGS:
    python3 studio/tools/telemetry/analyze_samples.py {{ARGS}}

brands *ARGS:
    python3 studio/pipeline/brand.py list {{ARGS}}

new-brand brand_id *ARGS:
    python3 studio/pipeline/brand.py init {{brand_id}} {{ARGS}}

ledger-check episode brand *ARGS:
    python3 studio/pipeline/visual_ledger.py check --blueprint productions/{{episode}}/docs/episode_blueprint.json --brand {{brand}} {{ARGS}}

ledger-record brand entry_json *ARGS:
    python3 studio/pipeline/visual_ledger.py record --brand {{brand}} --entry-json {{entry_json}} {{ARGS}}

studio-test:
    cargo test -p fframes-director
    cargo test -p fframes-studio-kit --lib --features three_d,skia_tests
    for kit in brands/*/kit/Cargo.toml; do [ -f "$kit" ] && cargo test --manifest-path "$kit" --target-dir target; done
    python3 studio/tools/telemetry/analyze_samples.py --self-test
    python3 studio/tools/cartography/fetch_hd_map.py --self-test
    python3 -m unittest discover -s studio/pipeline/tests -p "test_*.py" -v

preview episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- preview {{ARGS}}

render episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- render {{ARGS}}

inspect episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- inspect {{ARGS}}

strip episode *ARGS:
    cargo run --release --manifest-path productions/{{episode}}/Cargo.toml --target-dir target -- strip {{ARGS}}

# Clean debug artifacts and release incremental caches while keeping release deps warm.
clean-stale:
    cargo clean --profile dev
    rm -rf target/release/incremental
    if [ -f studio/tools/cartography/map_baker/Cargo.toml ]; then cargo clean --manifest-path studio/tools/cartography/map_baker/Cargo.toml --profile dev; fi
    find brands studio -type d -name __pycache__ -prune -exec rm -rf {} +

# Clean all Cargo build targets (workspace and standalone tools) while preserving .mln_cache.
clean:
    cargo clean
    if [ -f studio/tools/cartography/map_baker/Cargo.toml ]; then cargo clean --manifest-path studio/tools/cartography/map_baker/Cargo.toml; fi
    find brands studio -type d -name __pycache__ -prune -exec rm -rf {} +
