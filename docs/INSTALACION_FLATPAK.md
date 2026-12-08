# Flatpak local de SysDynamiCraft

Esta guía explica cómo compilar, instalar y ejecutar SysDynamiCraft como
Flatpak local en Linux. No es una guía para publicar en Flathub: el manifiesto
de Flathub debe escribirlo una persona y el proyecto todavía no cumple los
requisitos de historial y release estable.

## Identidad

- **App ID:** `io.github.fernandezangjesus2908.SysDynamiCraft`
- **Runtime:** `org.freedesktop.Platform` `26.08`
- **SDK:** `org.freedesktop.Sdk` `26.08`
- **Extensión Rust:** `org.freedesktop.Sdk.Extension.rust-stable`
- **Comando:** `sysdynamicraft`
- **Versión:** `0.5.1`

## Requisitos

- Linux x86_64.
- `flatpak` y `flatpak-builder`.
- El remoto `flathub`.
- Runtime, SDK y extensión Rust `26.08`.

```bash
flatpak remote-add --if-not-exists flathub \
  https://flathub.org/repo/flathub.flatpakrepo

flatpak install flathub \
  org.freedesktop.Platform//26.08 \
  org.freedesktop.Sdk//26.08 \
  org.freedesktop.Sdk.Extension.rust-stable//26.08
```

## Compilar e instalar

Desde la raíz del repositorio:

```bash
packaging/flatpak/build.sh build
```

Equivale a:

```bash
flatpak-builder --user --install --force-clean build-dir \
  packaging/flatpak/io.github.fernandezangjesus2908.SysDynamiCraft.yml
```

El primer build compila las dependencias de Rust y puede tardar varios minutos.
El resultado se instala en la instalación de usuario de Flatpak.

## Ejecutar

```bash
flatpak run io.github.fernandezangjesus2908.SysDynamiCraft
```

Comprobación sin abrir la ventana:

```bash
packaging/flatpak/build.sh check
```

o directamente:

```bash
flatpak run io.github.fernandezangjesus2908.SysDynamiCraft --check
```

## Limpiar y desinstalar

```bash
packaging/flatpak/build.sh clean
flatpak uninstall --user io.github.fernandezangjesus2908.SysDynamiCraft
```

## Permisos

El manifiesto usa permisos mínimos:

- `--share=ipc`
- `--socket=wayland`
- `--socket=fallback-x11`
- `--device=dri`

No concede red ni acceso directo a `$HOME`. Los diálogos de archivo usan el
portal de XDG. En Flatpak no se impone una carpeta de exportación por defecto:
el portal decide la ubicación.

## Archivos instalados

```text
/app/bin/sysdynamicraft
/app/share/applications/io.github.fernandezangjesus2908.SysDynamiCraft.desktop
/app/share/metainfo/io.github.fernandezangjesus2908.SysDynamiCraft.metainfo.xml
/app/share/icons/hicolor/scalable/apps/io.github.fernandezangjesus2908.SysDynamiCraft.svg
/app/share/icons/hicolor/512x512/apps/io.github.fernandezangjesus2908.SysDynamiCraft.png
/app/share/licenses/io.github.fernandezangjesus2908.SysDynamiCraft/LICENSE
```

## Regenerar `cargo-sources.json`

El manifiesto usa `packaging/flatpak/cargo-sources.json`, generado desde
`Cargo.lock` con la herramienta oficial de `flatpak-builder-tools`. Si cambia
`Cargo.lock`, hay que regenerarlo antes de compilar:

```bash
git clone https://github.com/flatpak/flatpak-builder-tools.git \
  /tmp/flatpak-builder-tools

python3 -m venv /tmp/flatpak-cargo-venv
. /tmp/flatpak-cargo-venv/bin/activate
pip install aiohttp toml

python3 /tmp/flatpak-builder-tools/cargo/flatpak-cargo-generator.py \
  Cargo.lock -o packaging/flatpak/cargo-sources.json
```

El manifiesto compila con `cargo build --release --locked --offline`, así que
no debe intentar descargar crates durante el build.

## Solución de problemas

| Problema | Solución |
|---|---|
| `flatpak-builder: command not found` | Instala `flatpak-builder` con el gestor de paquetes. |
| Runtime o SDK no encontrado | Instala `org.freedesktop.Platform//26.08` y `org.freedesktop.Sdk//26.08`. |
| Extensión Rust no encontrada | Instala `org.freedesktop.Sdk.Extension.rust-stable//26.08`. |
| Falta `cargo-sources.json` | Regénralo con el generador oficial desde `Cargo.lock`. |
| El build intenta usar red | Comprueba que `cargo-sources.json` está actualizado y que el build usa `--offline`. |
| La app no arranca | Ejecuta `flatpak run --command=sh <app-id>` y revisa librerías; usa `flatpak info <app-id>`. |
| El diálogo de exportación no abre | Comprueba que `xdg-desktop-portal` está activo en el host. |
| `Text file busy` al regenerar el AppImage | Cierra la instancia del AppImage que esté en ejecución; no afecta al Flatpak. |
| Quiero empezar de cero | `packaging/flatpak/build.sh clean` y vuelve a compilar. |

## Flatpak local y Flathub

Este manifiesto es para uso local y no se envía a Flathub. Para Flathub hacen
falta, entre otras cosas:

- Un manifiesto escrito por una persona.
- Más historial del proyecto y una release estable con tag.
- Metadatos y README en inglés.
- Capturas, notas de versión y licencia instalada.
- Pasar las validaciones de Flathub.

La política de Flathub prohíbe manifiestos generados o asistidos por IA, y
tampoco permite que una IA abra el PR ni redacte el mensaje del commit o la
descripción. La fase de Flathub queda pendiente.

## Enlaces

- [README](../README.md)
- [Compilación general](COMPILACION.md)
- [Bitácora de agentes](BITACORA_IA.md)
