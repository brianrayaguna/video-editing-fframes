#!/usr/bin/env bash
set -euo pipefail

# One-command Modal.com auth check + fframes cloud GPU render helper
# Usage:
#   ./infra/modal/setup_and_render.sh gpu 1 <package> <bin_name>
#   ./infra/modal/setup_and_render.sh parallel 8 <package> <bin_name>

MODE="${1:-gpu}"
CHUNKS="${2:-8}"
PACKAGE="${3:?usage: $0 <gpu|parallel> <chunks> <package> <bin_name>}"
BIN_NAME="${4:?usage: $0 <gpu|parallel> <chunks> <package> <bin_name>}"

if ! command -v modal >/dev/null 2>&1; then
  echo "Installing modal CLI via uv..."
  uv tool install modal
fi

echo "==> Checking Modal.com authentication..."
if ! modal volume list >/dev/null 2>&1; then
  echo "==> Token missing or expired. Opening browser for Modal.com login..."
  modal token new
fi

echo "==> Authenticated! Launching Modal cloud render (mode=${MODE}, package=${PACKAGE})..."
if [ "${MODE}" = "parallel" ]; then
  modal run infra/modal/render_fframes.py \
    --package "${PACKAGE}" \
    --bin-name "${BIN_NAME}" \
    --mode parallel \
    --chunks "${CHUNKS}"
else
  modal run infra/modal/render_fframes.py \
    --package "${PACKAGE}" \
    --bin-name "${BIN_NAME}" \
    --mode gpu
fi
