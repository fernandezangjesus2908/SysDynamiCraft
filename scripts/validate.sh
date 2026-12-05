#!/usr/bin/env bash
# Comprobaciones locales antes de abrir un pull request.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "· Formato"
cargo fmt --check

echo "· Clippy"
cargo clippy --all-targets -- -D warnings

echo "· Pruebas"
cargo test

echo "· Verificación de modelos"
cargo run --quiet -- --check

echo "· Validación Julia (opcional)"
if command -v julia >/dev/null 2>&1; then
  julia --project=julia julia/validacion.jl
else
  echo "  Julia no está instalado; se omite."
fi

echo "Todo correcto."
