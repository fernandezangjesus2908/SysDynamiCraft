#!/usr/bin/env bash
# Construye una AppImage portable de SysDynamiCraft.
#
# Uso:
#   packaging/appimage/build.sh
#   ARCH=aarch64 packaging/appimage/build.sh
#   USE_LINUXDEPLOY=0 packaging/appimage/build.sh   # AppDir mínimo
#
# Variables:
#   APPIMAGETOOL   ruta a appimagetool (si no está, se descarga)
#   LINUXDEPLOY    ruta a linuxdeploy (si no está, se descarga)
#   USE_LINUXDEPLOY=1  despliega bibliotecas con linuxdeploy (por defecto)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
ARCH="${ARCH:-$(uname -m)}"
case "$ARCH" in
  x86_64|aarch64) ;;
  *) echo "Arquitectura no soportada: $ARCH" >&2; exit 1 ;;
esac

BUILD_DIR="$ROOT/packaging/appimage/build"
APPDIR="$BUILD_DIR/AppDir"
DIST="$ROOT/dist"
TOOLS="$ROOT/packaging/appimage/tools"
APPIMAGE_NAME="SysDynamiCraft-${VERSION}-${ARCH}.AppImage"
mkdir -p "$DIST" "$TOOLS" "$BUILD_DIR"

download_tool() {
  local name="$1" url="$2"
  local target="$TOOLS/$name"
  if [[ ! -x "$target" ]]; then
    echo "· Descargando $name…" >&2
    curl -L --fail --retry 3 --silent --show-error -o "$target" "$url"
    chmod +x "$target"
  fi
  printf '%s\n' "$target"
}

if [[ -z "${APPIMAGETOOL:-}" ]]; then
  if command -v appimagetool >/dev/null 2>&1; then
    APPIMAGETOOL="$(command -v appimagetool)"
  else
    APPIMAGETOOL="$(download_tool appimagetool \
      "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-${ARCH}.AppImage")"
  fi
fi

echo "· Compilando SysDynamiCraft $VERSION ($ARCH)…"
cargo build --release --locked

echo "· Preparando AppDir…"
rm -rf "$APPDIR"
mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/512x512/apps" \
  "$APPDIR/usr/share/icons/hicolor/128x128/apps" \
  "$APPDIR/usr/share/metainfo"

install -Dm755 target/release/sysdynamicraft \
  "$APPDIR/usr/bin/sysdynamicraft"
install -Dm644 packaging/appimage/io.github.fernandezangjesus2908.SysDynamiCraft.desktop \
  "$APPDIR/usr/share/applications/io.github.fernandezangjesus2908.SysDynamiCraft.desktop"
install -Dm644 packaging/appimage/io.github.fernandezangjesus2908.SysDynamiCraft.metainfo.xml \
  "$APPDIR/usr/share/metainfo/io.github.fernandezangjesus2908.SysDynamiCraft.metainfo.xml"
install -Dm644 assets/branding/sysdynamicraft-512.png \
  "$APPDIR/usr/share/icons/hicolor/512x512/apps/io.github.fernandezangjesus2908.SysDynamiCraft.png"
install -Dm644 assets/branding/sysdynamicraft-128.png \
  "$APPDIR/usr/share/icons/hicolor/128x128/apps/io.github.fernandezangjesus2908.SysDynamiCraft.png"
install -Dm755 packaging/appimage/AppRun "$APPDIR/AppRun"

# Enlaces que espera el estándar AppImage.
ln -sf usr/share/applications/io.github.fernandezangjesus2908.SysDynamiCraft.desktop "$APPDIR/io.github.fernandezangjesus2908.SysDynamiCraft.desktop"
ln -sf usr/share/icons/hicolor/512x512/apps/io.github.fernandezangjesus2908.SysDynamiCraft.png "$APPDIR/io.github.fernandezangjesus2908.SysDynamiCraft.png"
ln -sf usr/share/icons/hicolor/512x512/apps/io.github.fernandezangjesus2908.SysDynamiCraft.png "$APPDIR/.DirIcon"

USE_LINUXDEPLOY="${USE_LINUXDEPLOY:-1}"
if [[ "$USE_LINUXDEPLOY" == "1" ]]; then
  if [[ -z "${LINUXDEPLOY:-}" ]]; then
    if command -v linuxdeploy >/dev/null 2>&1; then
      LINUXDEPLOY="$(command -v linuxdeploy)"
    else
      LINUXDEPLOY="$(download_tool linuxdeploy \
        "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-${ARCH}.AppImage")"
    fi
  fi
  echo "· Desplegando bibliotecas con linuxdeploy…"
  if ! APPIMAGE_EXTRACT_AND_RUN=1 "$LINUXDEPLOY" \
      --appdir "$APPDIR" \
      --executable "$APPDIR/usr/bin/sysdynamicraft" \
      --desktop-file "$APPDIR/usr/share/applications/io.github.fernandezangjesus2908.SysDynamiCraft.desktop" \
      --icon-file "$APPDIR/usr/share/icons/hicolor/512x512/apps/io.github.fernandezangjesus2908.SysDynamiCraft.png"; then
    echo "Aviso: linuxdeploy falló; se usará un AppDir mínimo." >&2
  fi
fi

# linuxdeploy puede reemplazar AppRun; garantizamos uno válido.
if [[ ! -x "$APPDIR/AppRun" ]]; then
  install -Dm755 packaging/appimage/AppRun "$APPDIR/AppRun"
fi

echo "· Generando AppImage…"
APPIMAGE_EXTRACT_AND_RUN=1 ARCH="$ARCH" "$APPIMAGETOOL" \
  "$APPDIR" "$DIST/$APPIMAGE_NAME"

echo
echo "AppImage creada: dist/$APPIMAGE_NAME"
ls -lh "$DIST/$APPIMAGE_NAME"
