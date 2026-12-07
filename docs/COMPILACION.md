# Compilación y empaquetado

Esta guía cubre la compilación local, la AppImage de Linux, el EXE de Windows y
la validación. Todos los comandos se ejecutan desde la raíz del repositorio.

## Requisitos generales

- Rust estable. La versión mínima soportada (MSRV) es **1.88**; se recomienda la
  última estable.
- `cargo`, `rustup` y, para las comprobaciones, `rustfmt` y `clippy`.
- Git.

```bash
rustup update stable
rustup component add rustfmt clippy
```

## Linux

### Dependencias del sistema

En Arch Linux:

```bash
sudo pacman -S --needed base-devel pkgconf libx11 libxkbcommon mesa \
  wayland wayland-protocols libxcb libxcursor libxrandr libxi
```

En Debian/Ubuntu:

```bash
sudo apt install build-essential pkg-config libx11-dev libxkbcommon-dev \
  libgl1-mesa-dev libwayland-dev libxcb1-dev libxcursor-dev libxrandr-dev \
  libxi-dev
```

En Fedora:

```bash
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config libX11-devel \
  libxkbcommon-devel mesa-libGL-devel wayland-devel libxcb-devel \
  libXcursor-devel libXrandr-devel libXi-devel
```

La aplicación usa `glow` (OpenGL). En entornos sin GPU funciona el renderizador
por software de Mesa (`LIBGL_ALWAYS_SOFTWARE=1`).

### Compilar y ejecutar

```bash
cargo build --release
./target/release/sysdynamicraft
```

Para desarrollo:

```bash
cargo run
cargo run -- --lab neumatico
cargo run -- --check
```

### AppImage

```bash
packaging/appimage/build.sh
```

El script:

1. Compila en modo release con `--locked`.
2. Crea `packaging/appimage/build/AppDir`.
3. Copia el binario, el archivo `.desktop`, el icono y el metadato AppStream.
4. Si `linuxdeploy` está disponible (o se descarga), despliega las bibliotecas
   compartidas y parchea el binario.
5. Genera `dist/SysDynamiCraft-<versión>-x86_64.AppImage`.

Herramientas:

- `appimagetool` y `linuxdeploy` se descargan a
  `packaging/appimage/tools/` si no están en `PATH`.
- Para usar una copia local:

  ```bash
  APPIMAGETOOL=/ruta/appimagetool LINUXDEPLOY=/ruta/linuxdeploy \
    packaging/appimage/build.sh
  ```

- Para un AppDir mínimo sin despliegue de bibliotecas:

  ```bash
  USE_LINUXDEPLOY=0 packaging/appimage/build.sh
  ```

El resultado se puede ejecutar directamente:

```bash
chmod +x dist/SysDynamiCraft-0.4.2-x86_64.AppImage
./dist/SysDynamiCraft-0.4.2-x86_64.AppImage
```

Si el sistema no tiene FUSE:

```bash
./dist/SysDynamiCraft-0.4.2-x86_64.AppImage --appimage-extract-and-run
```

## Windows

### Compilación nativa

En Windows 10/11 con Visual Studio Build Tools (carga de trabajo «Desarrollo de
escritorio con C++») y Rust estable:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

El binario queda en
`target/x86_64-pc-windows-msvc/release/sysdynamicraft.exe`.

### Compilación cruzada desde Linux

```bash
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin --locked
scripts/build-windows.sh
```

`cargo-xwin` descarga las bibliotecas MSVC y usa `clang`/`lld`. En Arch Linux:

```bash
sudo pacman -S --needed clang lld
```

El script copia el resultado a
`dist/SysDynamiCraft-<versión>-windows-x86_64.exe`.

> El binario no está firmado. Para distribuirlo fuera de GitHub Releases,
> considere firmarlo con un certificado de código.

## Android

La compilación del APK para Android 14 (API 34) tiene su guía propia:
[`COMPILACION_ANDROID.md`](COMPILACION_ANDROID.md).

## Pruebas y validación

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- --check
```

`--check` construye los cinco modelos, comprueba que son estables, que la
ganancia DC es la esperada y que añadir un componente eleva el orden de la TF de
forma coherente. No abre ventana.

### Validación Julia

Julia es opcional:

```bash
julia --project=julia julia/validacion.jl
```

Comprueba ganancias DC, estabilidad y frecuencias naturales de los modelos
básicos. No se usa en tiempo de ejecución.

## CI y releases

- `.github/workflows/ci.yml`: formato, clippy, pruebas y `--check` en Linux.
- `.github/workflows/release.yml`: al publicar una etiqueta `v*`, compila la
  AppImage y el EXE y los adjunta a la release.

Para crear una release manualmente:

```bash
git tag v0.4.2
git push origin v0.4.2
```

## Solución de problemas

**`error: linker cc not found`**  
Falta `build-essential`/`base-devel` o el compilador de C.

**`Package xkbcommon was not found`**  
Instala `libxkbcommon-dev` (Debian/Ubuntu) o `libxkbcommon` (Arch).

**La AppImage falla con `FUSE`**  
Usa `--appimage-extract-and-run` o instala `fuse2`.

**`cargo xwin` no encuentra el SDK**  
Borra la caché (`~/.cache/cargo-xwin`) y vuelve a ejecutar; necesita conexión la
primera vez.

**El binario pesa demasiado**  
El perfil release ya usa LTO fino, `codegen-units = 1` y `strip = "symbols"`.
Para reducir aún más, prueba `lto = "fat"` (compilación más lenta).
