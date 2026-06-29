#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=ensure-rust.sh
source "${ROOT}/scripts/ensure-rust.sh"

cd "${ROOT}/apps/desktop"

if [[ ! -d node_modules ]]; then
  npm install
fi

exec npx tauri build "$@"