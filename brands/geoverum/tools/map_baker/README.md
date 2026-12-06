# `geoverum-map-baker`

Offline GPU-accelerated editorial vector basemap baker powered by `maplibre_native` (macOS Metal / Linux Vulkan) and OpenFreeMap OpenMapTiles vector tiles (MIT + ODbL + CC BY 4.0, no API key required).

Outputs conformal Web Mercator PNG mosaics aligned 1:1 with `brands/geoverum/tools/fetch_hd_map.py` (`map_bounds.json`) and `fframes_geoverum_kit::hd_terrain::MercSlabBounds`, plus a `<name>_<style>.credits.json` attribution manifest.

## Build

```bash
cargo build --release --manifest-path brands/geoverum/tools/map_baker/Cargo.toml
```

`.cargo/config.toml` sets `MLN_PRECOMPILE=1` so Cargo links the precompiled MapLibre Native static archive without requiring `cmake`.

## Usage

### 1. Match an existing `fetch_hd_map.py` mosaic 1:1 (for combining with Mapterhorn DEM)

```bash
brands/geoverum/tools/map_baker/target/release/geoverum-map-baker \
  --from-bounds productions/<episode>/media/images/map_bounds.json \
  --name java_z7 \
  --preset editorial_paper \
  --out-dir productions/<episode>/media/images
```

### 2. Bake directly from coordinates

```bash
brands/geoverum/tools/map_baker/target/release/geoverum-map-baker \
  --name java_z7 \
  --lon-min 105.0 --lon-max 114.6 --lat-min -8.8 --lat-max -5.8 \
  --zoom 7 --preset editorial_dark --pixel-ratio 2.0 \
  --out-dir productions/<episode>/media/images
```

## Built-in Presets (Label-Free for Clean Typography Overlay)

- `editorial_paper` — Warm matte alabaster land, deep muted teal ocean, crisp coastlines, rivers, highways, and admin borders.
- `editorial_dark` — Dark analytical charcoal-slate land, deep navy ocean, subtle cyan-steel coastlines and borders.
- `editorial_night` — Midnight obsidian cartography with glowing warm-amber highway arteries.

Custom styles are supported via `--style-file <path.json>` or `--style-url <url>`.

## Self-Test

```bash
brands/geoverum/tools/map_baker/target/release/geoverum-map-baker --self-test
```
