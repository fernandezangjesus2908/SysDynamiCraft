#!/usr/bin/env bash
# Compila el EXE de Windows desde Linux (o desde Windows con MSVC).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
TARGET="x86_64-pc-windows-msvc"
OUT="dist/SysDynamincsCraft-${VERSION}-windows-x86_64.exe"
mkdir -p dist

if ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
  echo "· Añadiendo objetivo $TARGET…"
  rustup target add "$TARGET"
fi

if command -v cargo-xwin >/dev/null 2>&1; then
  echo "· Compilando con cargo-xwin…"
  cargo xwin build --release --locked --target "$TARGET"
elif command -v cargo >/dev/null 2>&1 && [[ "$(uname -s)" == "MINGW"* || "$(uname -s)" == "MSYS"* ]]; then
  echo "· Compilando con el toolchain MSVC local…"
  cargo build --release --locked --target "$TARGET"
else
  cat >&2 <<'EOF'
No se encontró cargo-xwin.

Instálalo con:
    cargo install cargo-xwin --locked
y vuelve a ejecutar este script. En Windows nativo, compila con:
    cargo build --release --target x86_64-pc-windows-msvc
EOF
  exit 1
fi

BIN="target/$TARGET/release/sysdynamincs-craft.exe"
if [[ ! -f "$BIN" ]]; then
  echo "No se generó $BIN" >&2
  exit 1
fi
cp "$BIN" "$OUT"
echo
echo "EXE creado: $OUT"
ls -lh "$OUT"
