# Instalación de dependencias Android en Docker

**Fecha:** 2026-12-07
**Contenedor:** `sysdynamicraft-android`
**Volumen:** `sysdynamicraft-android-toolchain`
**Estado:** dependencias instaladas y verificadas. **El APK todavía no se compiló.**

Esta guía deja el entorno de compilación Android dentro de Docker para no
instalar JDK 17, NDK ni `cargo-apk` en el sistema anfitrión.

## Qué se instaló

| Componente | Versión | Ruta dentro del contenedor |
|---|---|---|
| Java (JDK) | 17.0.21.1 | `/usr/lib/jvm/java-17-openjdk` |
| Rust | 1.100.1 | `/opt/android-build/rustup` |
| Cargo | 1.100.1 | `/opt/android-build/cargo` |
| `cargo-apk` | 0.10.0 | `/opt/android-build/cargo/bin/cargo-apk` |
| Android cmdline-tools | 19.0 | `/opt/android-build/sdk/cmdline-tools/latest` |
| Android Platform-Tools | 37.0.3 | `/opt/android-build/sdk/platform-tools` |
| Android Platform | 34 (rev 3) | `/opt/android-build/sdk/platforms/android-34` |
| Android Build-Tools | 34.0.0 | `/opt/android-build/sdk/build-tools/34.0.0` |
| Android NDK | 29.0.14206865 | `/opt/android-build/sdk/ndk/29.0.14206865` |
| Targets Rust | `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android` | `/opt/android-build/rustup` |
| rustfmt / clippy | 1.11.0 / 0.1.100 | `/opt/android-build/rustup` |

También se instalaron en el contenedor: `base-devel`, `clang`, `lld`,
`pkgconf`, `unzip`, `wget`, `curl`, `git` y `openssl`.

El contenedor tiene su **propio SDK/NDK** en `/opt/android-build/sdk`. No se
modificó el SDK del anfitrión (`~/Android/Sdk`), ni `~/.cargo`, ni `~/.rustup`,
ni el contenedor `arch-lab`.

## Uso diario

Arrancar el contenedor si está parado:

```bash
docker start sysdynamicraft-android
```

Entrar como el usuario de compilación:

```bash
docker exec -it -u builder sysdynamicraft-android bash
```

Dentro del contenedor:

```bash
source /opt/android-build/env.sh
cd /work
```

Comprobar que todo está disponible:

```bash
java -version
rustc --version
cargo apk version
sdkmanager --version
cargo fmt --version
cargo clippy --version
cargo apk build --help
```

Salida esperada, resumida:

```text
openjdk version "17.0.21.1" 2026-11-17
rustc 1.100.1
cargo-apk 0.10.0
19.0
```

> `cargo apk --version` no funciona en `cargo-apk 0.10.0`; el comando correcto
> es `cargo apk version`.

## Compilar el APK

Dentro del contenedor, con el entorno cargado:

```bash
source /opt/android-build/env.sh
cd /work

# Debug
cargo apk build --lib

# Release
cargo apk build --lib --release
```

Rutas habituales del APK:

```text
target/debug/apk/SysDynamiCraft.apk
target/release/apk/SysDynamiCraft.apk
```

Si no aparece exactamente ahí:

```bash
find target -iname '*.apk'
```

Verificar el APK:

```bash
source /opt/android-build/env.sh
"$ANDROID_HOME/build-tools/34.0.0/aapt2" dump badging target/release/apk/SysDynamiCraft.apk
"$ANDROID_HOME/build-tools/34.0.0/apksigner" verify --print-certs target/release/apk/SysDynamiCraft.apk
```

## Probar en el emulador x86_64

El AVD disponible en el anfitrión es `Medium_Phone_API_36.1` y es **x86_64**.
El `Cargo.toml` del proyecto compila por defecto `aarch64` y `armv7`, así que
un APK normal **no instala** en ese emulador (`INSTALL_FAILED_NO_MATCHING_ABIS`).

Para probar en el emulador, compila también x86_64:

```bash
source /opt/android-build/env.sh
cd /work

# Opción A: pedir el target directamente
cargo apk build --lib --target x86_64-linux-android

# Opción B: añadir temporalmente "x86_64-linux-android" a build_targets
# en Cargo.toml, compilar y luego revertir el cambio.
```

Localiza el APK:

```bash
find target -iname '*.apk'
```

En el anfitrión, con el emulador y `adb` del sistema:

```bash
"$HOME/Android/Sdk/emulator/emulator" -avd Medium_Phone_API_36.1 -no-snapshot &
adb wait-for-device
adb install -r <ruta-del-apk>
adb shell monkey -p io.github.fernandezangjesus2908.sysdynamicraft \
  -c android.intent.category.LAUNCHER 1
```

Revisar errores:

```bash
adb logcat -c
adb logcat -d | grep -iE "panic|fatal|AndroidRuntime|sysdynamicraft"
```

## Recrear el contenedor desde cero

Esto solo hace falta si se borra el contenedor o el volumen. Los comandos
reproducen el entorno instalado.

```bash
REPO="/home/PeridoritoSci726/Documentos/Archivos de terminal para automatizar./Proyectos/SysDynamincsCraft"

docker volume create sysdynamicraft-android-toolchain

docker run -d --name sysdynamicraft-android \
  --hostname sysdynamicraft-android \
  -v "$REPO:/work" \
  -v sysdynamicraft-android-toolchain:/opt/android-build \
  -w /work \
  archlinux:latest sleep infinity
```

Instalar paquetes del sistema:

```bash
docker exec sysdynamicraft-android pacman -Syu --noconfirm --needed \
  base-devel clang lld pkgconf unzip wget curl git jdk17-openjdk openssl
```

> Es posible que aparezca un aviso de `pacman-key` sobre una clave secreta.
> En esta instalación el aviso no impidió que los paquetes se instalaran.

Crear el usuario `builder` (UID 1000, igual que el dueño del repositorio) y las
carpetas del toolchain:

```bash
docker exec sysdynamicraft-android bash -lc '
  id -u builder >/dev/null 2>&1 || useradd -m -u 1000 -s /bin/bash builder
  mkdir -p /opt/android-build/rustup /opt/android-build/cargo /opt/android-build/sdk
  chown -R builder:builder /opt/android-build
'
```

Instalar Rust 1.100.1:

```bash
docker exec -u builder -e HOME=/home/builder \
  -e RUSTUP_HOME=/opt/android-build/rustup \
  -e CARGO_HOME=/opt/android-build/cargo \
  sysdynamicraft-android bash -lc '
    curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs |
      sh -s -- -y --default-toolchain 1.100.1 --profile minimal --no-modify-path
  '
```

Añadir los targets Android:

```bash
docker exec -u builder -e HOME=/home/builder \
  -e RUSTUP_HOME=/opt/android-build/rustup \
  -e CARGO_HOME=/opt/android-build/cargo \
  sysdynamicraft-android bash -lc '
    source /opt/android-build/cargo/env
    rustup target add \
      aarch64-linux-android \
      armv7-linux-androideabi \
      x86_64-linux-android
    rustup component add rustfmt clippy
  '
```

Instalar `cargo-apk`:

```bash
docker exec -u builder -e HOME=/home/builder \
  -e RUSTUP_HOME=/opt/android-build/rustup \
  -e CARGO_HOME=/opt/android-build/cargo \
  sysdynamicraft-android bash -lc '
    source /opt/android-build/cargo/env
    cargo install cargo-apk --locked --version 0.10.0
  '
```

Instalar cmdline-tools, Platform 34, Build-Tools 34 y NDK 29:

```bash
docker exec -u builder -e HOME=/home/builder \
  -e ANDROID_HOME=/opt/android-build/sdk \
  -e JAVA_HOME=/usr/lib/jvm/java-17-openjdk \
  sysdynamicraft-android bash -lc '
    set -e
    mkdir -p "$ANDROID_HOME/cmdline-tools"

    curl -L --fail -o /tmp/commandlinetools.zip \
      https://dl.google.com/android/repository/commandlinetools-linux-13114758_latest.zip

    rm -rf /tmp/cmdline-tools-extract
    mkdir -p /tmp/cmdline-tools-extract
    unzip -q /tmp/commandlinetools.zip -d /tmp/cmdline-tools-extract

    rm -rf "$ANDROID_HOME/cmdline-tools/latest"
    mv /tmp/cmdline-tools-extract/cmdline-tools \
      "$ANDROID_HOME/cmdline-tools/latest"

    yes | "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" \
      --sdk_root="$ANDROID_HOME" --licenses >/dev/null

    "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" \
      --sdk_root="$ANDROID_HOME" \
      "platform-tools" \
      "platforms;android-34" \
      "build-tools;34.0.0" \
      "ndk;29.0.14206865"
  '
```

Crear el archivo de entorno. Entra al contenedor y pega:

```bash
docker exec -it -u builder sysdynamicraft-android bash
```

```bash
cat > /opt/android-build/env.sh <<'EOF'
# Entorno de compilación Android para SysDynamiCraft.
# Contenedor: sysdynamicraft-android
# Uso: source /opt/android-build/env.sh

export RUSTUP_HOME=/opt/android-build/rustup
export CARGO_HOME=/opt/android-build/cargo
export ANDROID_HOME=/opt/android-build/sdk
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export NDK_HOME="$ANDROID_HOME/ndk/29.0.14206865"
export JAVA_HOME=/usr/lib/jvm/java-17-openjdk
export PATH="$JAVA_HOME/bin:$CARGO_HOME/bin:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"
EOF
```

## Problemas comunes

| Síntoma | Causa / solución |
|---|---|
| `error: no such command: 'apk'` | No cargaste `source /opt/android-build/env.sh`; el binario está en `/opt/android-build/cargo/bin`. |
| `cargo apk --version` falla | Usa `cargo apk version`. |
| `NDK not found` | Comprueba `echo $NDK_HOME`; debe ser `/opt/android-build/sdk/ndk/29.0.14206865`. |
| `JAVA_HOME` incorrecto | Carga el entorno; el contenedor usa JDK 17, no el 27 del anfitrión. |
| `platform android-34 not found` | Ejecuta `sdkmanager --list_installed` y revisa `/opt/android-build/sdk/platforms/android-34`. |
| `INSTALL_FAILED_NO_MATCHING_ABIS` | El emulador es x86_64; compila con `--target x86_64-linux-android`. |
| `INSTALL_FAILED_UPDATE_INCOMPATIBLE` | Desinstala la versión anterior: `adb uninstall io.github.fernandezangjesus2908.sysdynamicraft`. |
| El APK release no está firmado para publicar | `cargo-apk` genera firma de depuración; para Play Store hay que configurar un keystore. |

## Alternativa sin Docker

No se ejecutó, pero si algún día se quiere compilar en el anfitrión, haría
falta:

```bash
sudo pacman -S --needed jdk17-openjdk
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-apk --locked --version 0.10.0
```

Y usar el SDK del anfitrión en `~/Android/Sdk`, instalando allí `platforms;android-34`,
`build-tools;34.0.0` y `ndk;29.0.14206865` con `sdkmanager`.

## Pendiente

1. Compilar el APK release dentro del contenedor.
2. Probarlo en el emulador x86_64 o en un teléfono ARM.
3. Revisar la interfaz móvil y los tamaños táctiles.
4. Copiar el APK a `dist/` y documentar la ruta final.
5. Actualizar `docs/BITACORA_IA.md` con el resultado real de la compilación.
