#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/../.."

APP_ID="io.github.fernandezangjesus2908.SysDynamiCraft"
MANIFEST="packaging/flatpak/${APP_ID}.yml"
BUILD_DIR="build-dir"

if ! command -v flatpak-builder >/dev/null 2>&1; then
    echo "Falta flatpak-builder. Instálalo con tu gestor de paquetes." >&2
    exit 1
fi

if [[ ! -f "packaging/flatpak/cargo-sources.json" ]]; then
    echo "Falta packaging/flatpak/cargo-sources.json." >&2
    echo "Genéralo con flatpak-cargo-generator.py a partir de Cargo.lock." >&2
    exit 1
fi

case "${1:-build}" in
    build)
        flatpak-builder --user --install --force-clean "$BUILD_DIR" "$MANIFEST"
        echo "Instalado. Ejecuta: flatpak run ${APP_ID}"
        ;;
    check)
        flatpak-builder --user --install --force-clean "$BUILD_DIR" "$MANIFEST"
        flatpak run "${APP_ID}" --check
        ;;
    run)
        flatpak run "${APP_ID}"
        ;;
    clean)
        rm -rf "$BUILD_DIR"
        echo "Eliminado ${BUILD_DIR}."
        ;;
    *)
        echo "Uso: $0 [build|check|run|clean]" >&2
        exit 2
        ;;
esac
