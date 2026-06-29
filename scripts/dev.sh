#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=ensure-rust.sh
source "${ROOT}/scripts/ensure-rust.sh"

cd "${ROOT}/apps/desktop"

if [[ ! -d node_modules ]]; then
  echo "==> Installing npm dependencies..."
  npm install
fi

echo "==> Starting PuMClone (Tauri dev)..."
exec npx tauri dev "$@"