# Compilación Android (APK)

Instrucciones para compilar el APK de SysDynamiCraft para **Android 14
(API 34)** y para que otro agente o persona pueda continuar el trabajo.

- `targetSdkVersion = 34` (Android 14) y `minSdkVersion = 23` (Android 6.0) se
  declaran en `Cargo.toml` (`[package.metadata.android.sdk]`).
- Arquitecturas: `aarch64-linux-android` (arm64, la principal) y
  `armv7-linux-androideabi` (32 bits), según
  `[package.metadata.android] build_targets`.
- Paquete: `io.github.fernandezangjesus2908.sysdynamicraft`.
- La compilación de escritorio está en [`COMPILACION.md`](COMPILACION.md).

> El SDK y el NDK de Android **no se versionan** en este repositorio: son
> herramientas locales que pesan cientos de MB y GitHub rechaza archivos de más
> de 100 MB. La carpeta `Androidsdk/` está en `.gitignore` (ver
> `BITACORA_IA.md`, entrada del 2026-12-06).

## Requisitos

| Herramienta | Versión usada |
| --- | --- |
| Rust | estable (MSRV 1.88) |
| JDK | 17 (`JAVA_HOME`) |
| Android SDK | `platform-tools`, `platforms;android-34`, `build-tools;34.0.0` |
| NDK | r29 = `29.0.14206865` |
| `cargo-apk` | 0.10.0 |
| Targets Rust | `aarch64-linux-android`, `armv7-linux-androideabi` |

Se puede compilar contra un SDK más nuevo (por ejemplo `platforms;android-35`
y `build-tools;36.0.0`): el SDK instalado puede ser mayor que el
`targetSdkVersion`, pero no conviene bajar del 34.

## 1. Instalar el NDK y el SDK

Con Android Studio: *SDK Manager* → pestaña *SDK Tools* → marcar **NDK (Side by
side)** `29.0.14206865`, **Android SDK Platform 34** y **Build-Tools 34.0.0**.

O por línea de comandos, con `sdkmanager` en el `PATH`:

```bash
sdkmanager "platform-tools" "platforms;android-34" "build-tools;34.0.0" \
  "ndk;29.0.14206865"
```

El NDK queda en `<SDK>/ndk/29.0.14206865`. En esta máquina el SDK está dentro
del repositorio (`Androidsdk/`), pero en otra máquina puede estar en
`%LOCALAPPDATA%\Android\Sdk` (Windows) o `~/Android/Sdk` (Linux/macOS); lo
importante es apuntar `NDK_HOME` a la carpeta correcta.

## 2. Variables de entorno

Windows (PowerShell):

```powershell
$env:JAVA_HOME    = "C:\ruta\al\jdk-17"
$env:ANDROID_HOME = "C:\ruta\al\Android\Sdk"
$env:NDK_HOME     = "$env:ANDROID_HOME\ndk\29.0.14206865"
$env:Path = "$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:Path"
```

Linux/macOS:

```bash
export JAVA_HOME=/usr/lib/jvm/java-17-openjdk
export ANDROID_HOME=$HOME/Android/Sdk
export NDK_HOME=$ANDROID_HOME/ndk/29.0.14206865
export PATH=$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$PATH
```

Comprobar que quedaron bien:

```bash
java -version        # debe decir 17.x
adb version
ls "$NDK_HOME/toolchains/llvm/prebuilt"
```

## 3. Preparar Rust

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install cargo-apk --locked   # 0.10.0
```

## 4. Compilar el APK

```bash
# Desarrollo (rápido)
cargo apk build --lib

# Release (APK para distribuir)
cargo apk build --lib --release
```

`--lib` es necesario porque el crate declara `crate-type = ["cdylib", "lib"]`;
`android_main` vive en `src/lib.rs`.

El APK queda en:

- Debug: `target/debug/apk/SysDynamiCraft.apk`
- Release: `target/release/apk/SysDynamiCraft.apk`

Copiarlo a `dist/` si se va a distribuir:

```bash
cp target/release/apk/SysDynamiCraft.apk dist/
```

## 5. Instalar y probar en el dispositivo

```bash
adb devices
adb install -r dist/SysDynamiCraft.apk
```

Requisitos del dispositivo: Android 6.0 o superior; el objetivo es Android 14
(API 34). Para ver los registros durante la prueba:

```bash
adb logcat | grep -i sysdynamicraft
```

## Problemas comunes

**`error: NDK not found` / no encuentra `toolchains/llvm`**
`NDK_HOME` está mal o apunta a otra versión. Debe ser la carpeta que contiene
`toolchains/`, `build/` y `source.properties` (por ejemplo
`.../ndk/29.0.14206865`).

**`JAVA_HOME is not set` o error de versión de clase Java**
Se requiere JDK 17. Un JDK más nuevo puede fallar con `cargo-apk 0.10.0`.

**`error: can't find crate for 'std'` / target no instalado**
Falta `rustup target add aarch64-linux-android armv7-linux-androideabi`.

**`platform android-34 not found`**
Instalar `platforms;android-34` o ajustar el SDK. No usar una plataforma
anterior a la 34.

**`INSTALL_FAILED_UPDATE_INCOMPATIBLE` al instalar**
Hay otra versión firmada distinto: `adb uninstall io.github.fernandezangjesus2908.sysdynamicraft`.

**GitHub rechaza el push con `GH001: Large files detected`**
Se volvieron a añadir binarios del SDK/NDK al índice. Sacarlos con
`git rm -r --cached Androidsdk` (los archivos siguen en disco) y confirmar que
`Androidsdk/` está en `.gitignore`.

## Handoff para el siguiente agente

- Si cambia la versión del NDK, del SDK, de `cargo-apk` o de los targets,
  actualiza este archivo y anótalo en `BITACORA_IA.md`.
- APK de la v0.5.1 compilado en `target/debug/apk/SysDynamiCraft.apk` y copiado
  a `dist/SysDynamiCraft-0.5.1.apk`; pendiente probarlo en un dispositivo
  Android 14.
