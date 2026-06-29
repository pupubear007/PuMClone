#!/usr/bin/env bash
# Ensure cargo/rustc are available. Safe to source from other scripts.
set -euo pipefail

_ensure_path() {
  case ":${PATH}:" in
    *":$1:"*) ;;
    *) export PATH="$1:${PATH}" ;;
  esac
}

_ensure_path "${HOME}/.cargo/bin"
_ensure_path "/opt/homebrew/opt/rustup/bin"
_ensure_path "/opt/homebrew/bin"
_ensure_path "/usr/local/opt/rustup/bin"

if command -v cargo >/dev/null 2>&1 && command -v rustc >/dev/null 2>&1; then
  return 0 2>/dev/null || exit 0
fi

echo "==> Rust toolchain not found. Installing stable Rust..."

if [[ "$(uname -s)" == "Darwin" ]] && command -v brew >/dev/null 2>&1; then
  if ! command -v rustup >/dev/null 2>&1; then
    brew install rustup
  fi
  _ensure_path "$(brew --prefix rustup 2>/dev/null)/bin"
  rustup default stable
else
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
  _ensure_path "${HOME}/.cargo/bin"
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo still not found after install." >&2
  echo "Add this to your ~/.zshrc:" >&2
  echo '  export PATH="$HOME/.cargo/bin:$PATH"' >&2
  return 1 2>/dev/null || exit 1
fi

echo "==> $(cargo --version)"