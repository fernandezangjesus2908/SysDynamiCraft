#!/usr/bin/env bash
# Atajo para construir la AppImage desde la raíz del repositorio.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec "$ROOT/packaging/appimage/build.sh" "$@"
