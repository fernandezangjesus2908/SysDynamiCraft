# Bitácora de agentes de IA

Registro cronológico de sesiones de IA sobre el repositorio. La entrada más
reciente va arriba. Instrucciones para agentes: [`AGENTS.md`](../AGENTS.md).

---

## 2026-12-07 · AppImage y EXE de v0.4.2 generados

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (artefactos generados y commit incluido)
**Versión:** 0.4.2
**Resumen:** Se generó la AppImage x86_64 de v0.4.2 en `dist/`, se obtuvo
el EXE oficial de Windows desde el artefacto de CI del commit actual y se
corrigió el bug de `packaging/appimage/build.sh` que rompía el job de AppImage.
No se versionaron binarios.

### Objetivo

- Generar AppImage y EXE de la versión 0.4.2.
- Corregir el empaquetado AppImage para que CI no falle.
- Hacer un commit pequeño, sin binarios pesados.

### Cambios

- `packaging/appimage/build.sh`: `download_tool()` ahora escribe el mensaje de
  descarga en `stderr`; antes contaminaba la ruta capturada con `$(...)` y hacía
  fallar linuxdeploy/appimagetool.
- `docs/BITACORA_IA.md`: nueva entrada.
- `docs/INSTALACION_ANDROID_DOCKER.md`: se incluye en el commit (documentación
  del toolchain Android en Docker).

### Comandos y resultados

- `bash packaging/appimage/build.sh` → compila release en 4m13s, ejecuta
  linuxdeploy y appimagetool. Genera
  `dist/SysDynamiCraft-0.4.2-x86_64.AppImage` (5.9 MB).
- `APPIMAGE_EXTRACT_AND_RUN=1 ./dist/SysDynamiCraft-0.4.2-x86_64.AppImage --check`
  → `OK · simulación, TF, control y análisis coherentes`.
- `sha256sum` AppImage →
  `eb5cb54c79218a07bb29b5957265302582ba50940ea6162d9a4cadd3ffbc7363`.
- `gh run download 47738712153 -n SysDynamiCraft-Windows -D /tmp/opencode/exe-artifact`
  → descarga `SysDynamiCraft-0.4.2-windows-x86_64.exe` (7,458,304 bytes) del job
  Windows exitoso.
- `file` EXE → `PE32+ executable for MS Windows 6.00 (console), x86-64`.
- `strings` EXE → `SysDynamiCraft 0.4.2`.
- `sha256sum` EXE →
  `5506a35e77e5829df89e699766482e354cb514054d267f4b68cdde109e0ae236`.
- Commit único y push a `origin/main`; solo se añadieron `build.sh`,
  `docs/BITACORA_IA.md` y `docs/INSTALACION_ANDROID_DOCKER.md`.

### Decisiones

- El EXE se tomó del artefacto oficial de CI del run `47738712153` porque el
  código es el mismo que HEAD y evita un cross-compile MSVC local largo. La
  versión se verificó con `strings`.
- No se commitearon `dist/*.AppImage` ni `dist/*.exe`: están en `.gitignore` y
  el push debía quedar ligero.
- Se corrigió `build.sh` para que el job de AppImage de CI pueda pasar en el
  próximo push.

### Pendiente / siguiente paso

1. Si se quiere publicación formal, crear tag `v0.4.2` y release con AppImage +
   EXE.
2. Probar la AppImage abriendo la GUI en un escritorio real (aquí solo se
   ejecutó `--check`).
3. Probar el EXE en Windows (no se puede ejecutar en Linux).
4. El APK release sigue pendiente de keystore; el debug ya está en
   `target/debug/apk/`.

### Notas

- `flathub.wiki/` sigue sin trackear y no se tocó.
- Los binarios quedaron solo en `dist/` (ignorados por git).

---

## 2026-12-07 · APK debug compilado correctamente

**Agente:** DeepSeek V4 Pro (OpenCode)
**Estado:** completado (compilación debug); APK release pendiente de firma
**Versión:** 0.4.2 (sin cambios de código)
**Resumen:** Se compiló el APK Android en modo debug dentro del contenedor
`sysdynamicraft-android`. Quedó en `target/debug/apk/SysDynamiCraft.apk`
(172 MB) con ABIs `arm64-v8a` y `armeabi-v7a`. El build release compila bien,
pero `cargo-apk` exige configurar un keystore de firma, así que quedó sin
empaquetar.

### Objetivo

- Compilar el APK del proyecto (solo compilación, sin emulador ni cambios de UI).

### Comandos y resultados

- `cargo apk build --lib --release` → compila los dos targets (1m50s y 1m12s),
  pero falla al firmar: `Error: Configure a release keystore via
  '[package.metadata.android.signing.release]'`.
- `cargo apk build --lib` → OK. Genera y firma (debug.keystore)
  `target/debug/apk/SysDynamiCraft.apk`.
- `aapt2 dump badging` → package `io.github.fernandezangjesus2908.sysdynamicraft`,
  versionName `0.4.2`, versionCode `16778242`, minSdk `23`, targetSdk `34`,
  native-code `arm64-v8a` + `armeabi-v7a`, activity `NativeActivity`.
- `sha256sum` → `2e1a315f2f417bcc11a7b1be26527eaa6d748adcbecffb31dcf78629f0651dc8`
  (172 MB).

### Decisiones

- Se compiló debug porque el release exige un keystore (secreto) y no se pidió
  configurarlo; el APK debug es instalable y suficiente para probar.

### Pendiente / siguiente paso

1. Configurar firma release en `Cargo.toml`
   (`[package.metadata.android.signing.release]`) si se quiere un APK para
   distribución.
2. Probar en el emulador x86_64 (compilar con `--target x86_64-linux-android`)
   o en un teléfono ARM.
3. Revisar la interfaz móvil y los tamaños táctiles.
4. Copiar el APK a `dist/` si procede.

### Notas

- Aviso (no bloqueante) en `src/lib.rs:299`: `extern fn` con `AndroidApp` no es
  FFI-safe (`improper_ctypes_definitions`). No impide compilar.
- `git status`: `M docs/BITACORA_IA.md`, `?? docs/INSTALACION_ANDROID_DOCKER.md`,
  `?? flathub.wiki/` (este último preexistente, no tocado). Sin commit.

---

## 2026-12-07 · Dependencias Android instaladas en Docker

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (dependencias); APK no compilado
**Versión:** 0.4.2 (sin cambios de código)
**Resumen:** Se creó el contenedor Docker `sysdynamicraft-android` con JDK 17,
Rust 1.100.1, `cargo-apk` 0.10.0, SDK Android 34, Build-Tools 34.0.0, NDK
29.0.14206865 y los targets aarch64/armv7/x86_64. Los pasos quedaron en
`docs/INSTALACION_ANDROID_DOCKER.md`.

### Objetivo

- Instalar las dependencias que faltaban para compilar el APK, aisladas en
  Docker.
- Dejar los pasos reproducibles en un Markdown del sistema.

### Cambios

- `docs/INSTALACION_ANDROID_DOCKER.md` (nuevo): uso del contenedor,
  compilación, prueba en emulador x86_64, recreación desde cero y problemas
  comunes.
- `docs/BITACORA_IA.md`: esta entrada.
- No se modificó `Cargo.toml`, código fuente ni `docs/COMPILACION_ANDROID.md`.
- No se instaló nada en el host ni en `arch-lab`; el SDK/NDK y el toolchain
  viven en el volumen Docker `sysdynamicraft-android-toolchain`.

### Comandos y resultados

- `docker run ... archlinux:latest sleep infinity` → contenedor
  `sysdynamicraft-android`.
- `pacman -Syu ... jdk17-openjdk` → JDK 17.0.21.1. Apareció un aviso de
  `pacman-key` («no secret key available to sign with»), no bloqueante; los
  paquetes se instalaron.
- `rustup` con toolchain 1.100.1 + `rustup target add` para
  `aarch64-linux-android`, `armv7-linux-androideabi` y
  `x86_64-linux-android` → ok. También `rustup component add rustfmt clippy`
  → rustfmt 1.11.0 / clippy 0.1.100.
- `cargo install cargo-apk --locked --version 0.10.0` → `cargo-apk 0.10.0`.
- `sdkmanager` 19.0: instalados `platform-tools` 37.0.3,
  `platforms;android-34` (rev 3), `build-tools;34.0.0` y
  `ndk;29.0.14206865`.
- Verificación dentro del contenedor: `java -version` (17.0.21.1),
  `rustc --version` (1.100.1), `cargo apk version` (0.10.0),
  `sdkmanager --version` (19.0) → ok.
- `du -sh /opt/android-build` → ~3.9 GB.
- No se ejecutó `cargo apk build`; el APK sigue pendiente.

### Decisiones

- Usar un contenedor dedicado (`sysdynamicraft-android`) en vez de `arch-lab`
  para no alterar el laboratorio existente.
- SDK/NDK propios en `/opt/android-build/sdk` para no tocar
  `~/Android/Sdk` del host.
- Rust y `cargo-apk` en `/opt/android-build` para no tocar `~/.cargo` ni
  `~/.rustup`.
- Incluir `x86_64-linux-android` porque el único AVD es x86_64; el APK de
  distribución sigue siendo arm64/armv7.

### Pendiente / siguiente paso

1. Compilar el APK release dentro del contenedor.
2. Probarlo en el emulador x86_64 o en un teléfono ARM.
3. Revisar la interfaz móvil y los tamaños táctiles.
4. Copiar el APK a `dist/` y documentar la ruta final.

### Bloqueos

- Ninguno para instalar dependencias. Para probar en el emulador hay que
  compilar x86_64, porque `Cargo.toml` solo declara arm64/armv7.

### Estado de git

- Sin commit. Quedan `docs/INSTALACION_ANDROID_DOCKER.md` (nuevo) y
  `docs/BITACORA_IA.md` (modificado). Ya existía `flathub.wiki/` sin
  trackear; no se tocó.

---

## 2026-12-06 · Guía de compilación Android 14

**Agente:** SubQ Savant 1.4 (OpenCode)
**Estado:** completado
**Versión:** 0.4.2 (sin cambios de código)
**Resumen:** Nuevo `docs/COMPILACION_ANDROID.md` con los pasos para compilar el
APK (Android 14, API 34), enlazado desde `docs/COMPILACION.md`.

### Objetivo

- Dejar instrucciones reproducibles para que otro agente (p. ej. DeepSeek
  Free) compile el APK en otra máquina.

### Cambios

- `docs/COMPILACION_ANDROID.md` (nuevo): requisitos (JDK 17, SDK 34, NDK r29
  `29.0.14206865`, `cargo-apk 0.10.0`, targets aarch64/armv7), instalación,
  variables de entorno, compilación, `adb install`, problemas comunes y
  handoff.
- `docs/COMPILACION.md`: sección «Android» que enlaza la guía.

### Comandos y resultados

- Comprobado en esta máquina: NDK `29.0.14206865` (r29),
  `platforms/android-35`, `build-tools/36.0.0`, targets Rust de Android
  instalados y `cargo-apk` presente.
- `Cargo.toml`: `targetSdkVersion 34` (Android 14) y `minSdkVersion 23`.
- No se compiló el APK en esta sesión: solo documentación.

### Decisiones

- Guía aparte en vez de una sección enorme dentro de `COMPILACION.md`.
- El NDK/SDK sigue fuera de git (`Androidsdk/` ignorado).

### Pendiente / siguiente paso

1. Compilar el APK y probarlo en un dispositivo Android 14.
2. Copiar el artefacto a `dist/` y documentar la ruta.

---

## 2026-12-06 · Push desbloqueado: NDK fuera de git y v0.4.2 reescrito

**Agente:** SubQ Savant 1.4 (OpenCode)
**Estado:** completado
**Versión:** 0.4.2 (commit reescrito y publicado)
**Resumen:** GitHub rechazó el push de `v0.4.2` por binarios del Android NDK
>100 MB; se dejó de trackear `Androidsdk/`, se ignoró y se reescribió el
commit antes de subirlo.

### Objetivo

- Desbloquear el push a `origin/main` sin versionar el Android SDK/NDK.

### Cambios

- `Androidsdk/`: `git rm -r --cached` (20.125 archivos; siguen en disco).
- `.gitignore`: nueva regla `Androidsdk/`.
- Commit `v0.4.2` reescrito con `git commit --amend`: pasó de ~778 MiB a
  30 archivos (+3603/−1154).
- `docs/BITACORA_IA.md`: esta entrada.

### Comandos y resultados

- `git push origin main` (intento previo) → rechazado:
  `GH001: Large files detected`; `clang.exe` 120.95 MB y
  `liblldb.dll`/`_lldb.exe` 123.84 MB superan el límite duro de 100 MB
  (los avisos empiezan en 50 MB).
- `git log --oneline origin/main..HEAD -- Androidsdk` → solo `4d9356be v0.4.2`
  (1 commit pendiente, así que no hizo falta reescribir historia más antigua).
- `git rm -r --cached --quiet Androidsdk` → ok;
  `git ls-files Androidsdk | wc -l` → 0.
- `git commit --amend --no-edit` → `669b2bd9 v0.4.2`, 30 archivos.
- `git push origin main` → `629ff809..669b2bd9 main -> main` (exitoso).
- Sin compilación ni tests: solo se tocó el índice, `.gitignore` y
  documentación.

### Decisiones

- Reescribir el commit en vez de crear uno que borre los archivos: GitHub
  valida todos los commits del push, así que el commit original con los
  binarios habría seguido bloqueándolo.
- No usar Git LFS para el NDK: es toolchain instalable con
  `sdkmanager "ndk;29.0.14206865"`.
- `--cached` para conservar el NDK en disco (se sigue usando para compilar
  Android).

### Pendiente / siguiente paso

1. En otra máquina que compile Android, instalar el NDK con el SDK Manager.
2. Opcional: recuperar ~800 MB locales con
   `git reflog expire --expire=now --all && git gc --prune=now`
   (commit viejo `4d9356be`).

---

## 2026-12-06 · Documentación de memoria entre agentes

**Agente:** SubQ Savant (OpenCode)
**Estado:** completado
**Versión:** 0.4.2 (sin cambios)
**Resumen:** Se añadieron `AGENTS.md` con las reglas de registro y esta bitácora
con la entrada del último trabajo de Gemini.

### Objetivo

- Que cada IA deje un rastro reutilizable por el siguiente modelo.

### Cambios

- `AGENTS.md`: regla obligatoria de registrar la sesión, plantilla de entrada,
  reglas (más reciente arriba, sin borrar historial, registrar fallos, sin
  secretos…) y checklist de cierre.
- `docs/BITACORA_IA.md`: cabecera y entrada de v0.4.2 (Gemini) con cambios,
  verificación, decisiones y pendientes.

### Comandos y resultados

- `git status --short` → cambios de 0.4.2 sin commitear sobre `629ff80 v0.4.1`;
  `AGENTS.md`, `docs/BITACORA_IA.md`, `src/lib.rs`, `packaging/android/` y
  `Androidsdk/` sin seguimiento.
- Sin compilación: esta sesión solo tocó documentación.

### Pendiente / siguiente paso

1. Hereda los pendientes de la entrada de v0.4.2: APK, prueba manual del
   diálogo de guardado y verificación final.
2. Confirmar que `README.md`, `CHANGELOG.md` y `docs/` (ya modificados en git)
   reflejen los últimos cambios de exportación y Android.
3. Decidir qué hacer con `Androidsdk/` (ignorarlo o documentarlo).

---

## 2026-12-06 · v0.4.2 · Exportación con diálogo nativo, empaquetado Android y corrección de layouts

**Agente:** Gemini
**Estado:** parcial
**Versión:** 0.4.2 (mantener; no subir)
**Resumen:** exportación CSV/Julia con diálogo nativo en escritorio, preparación
del APK de Android y corrección de bugs visuales en escritorio y móvil.

### Objetivo

- Exportar CSV y `.jl` abriendo el diálogo del sistema («Guardar como») en vez de
  escribir en silencio en `./exports/`.
- Preparar el empaquetado real del APK de Android.
- Corregir bugs visuales en layouts de escritorio y móvil.
- Sin subir la versión (sigue en 0.4.2).

### Cambios

#### Exportación

- `src/export.rs`: API de guardado con diálogo; los escritores se dividen en
  `save_*` (elige ruta con diálogo) y `write_*_to` (ruta explícita) para tests y
  fallback de Android; helpers `default_file_name`, `with_extension`,
  `filter_name`, `dialog_title`; base de exportación configurable
  (`EXPORT_BASE` / `set_export_base`); la figura PNG de Julia se nombra a partir
  del archivo exportado; tests de extensión y de ruta CSV.
- `Cargo.toml`: `rfd = "0.15"` solo para objetivos no Android.
- `src/ui/analysis_panel.rs`: texto de ayuda actualizado (diálogo «Guardar
  como»; en Android se guarda en la carpeta privada `exports/` de la app).

#### Android

- `src/lib.rs`: nuevo crate de biblioteca con `HELP`, `lab_from_cli`, `launch`,
  `run_gui` y `run_checks`; `android_main` (solo Android) configura la base de
  exportación y arranca eframe con `android-native-activity`.
- `src/main.rs`: reducido a una CLI de escritorio delgada.
- `Cargo.toml`: `[lib] crate-type = ["cdylib", "lib"]`; metadatos Android
  (paquete `io.github.fernandezangjesus2908.sysdynamicraft`, APK
  `SysDynamiCraft`, objetivos aarch64/armv7, minSdk 23, targetSdk 34,
  icono/tema/orientación).
- `packaging/android/res/mipmap-*`: iconos del lanzador.
- Herramientas del equipo: JDK 17, `cargo-apk 0.10.0`, objetivos Rust de Android
  y SDK/NDK instalados.

#### Correcciones visuales

- `src/app.rs`: eliminado el subencabezado `VISTA` redundante en escritorio;
  `diagram_visit` reinicia el scroll del Diagrama en cada entrada (escritorio y
  móvil).
- `src/ui/block_diagram.rs`:
  - cabecera con badges que bajan a una fila aparte si el ancho es < 640 px;
  - biblioteca de sensores en 3/2/1 columnas según ancho, sin ancho mínimo que
    recortara el panel;
  - tarjetas y chips con tamaño calculado (sin filas horizontales que no se
    parten);
  - bloques del lazo abierto con anchos reducidos en paneles estrechos;
  - lienzo del lazo cerrado con ancho lógico de 720 px dentro de un
    `ScrollArea` horizontal (arrastre táctil);
  - los nodos se trasladan cuando cambia el origen del lienzo por el scroll.
- `src/ui/animation.rs`: etiqueta `v_s` del RLC movida a la derecha de la fuente.
- `src/ui/plotting.rs`: eliminada la etiqueta del eje Y del retrato de fase.
- `src/theme.rs`: `badge` con tamaño calculado.

### Comandos y resultados

- Antes de los últimos ajustes: `cargo fmt --check`, clippy `-D warnings`,
  45 tests y `cargo run -- --check` en verde.
- Después de los ajustes finales: `cargo fmt` y `cargo build` en verde; capturas
  revisadas a 1280×700, 1382×736, 430×720 y 860×420.

### Decisiones

- Escritorio: diálogo nativo (`rfd`). Android: carpeta privada `exports/` de la
  app, porque el directorio de trabajo de Android no es accesible al usuario.
- Separar `save_*` de `write_*_to` para poder testear sin diálogo y para el
  fallback de Android.
- En móvil se mantiene la misma UI adaptativa, no una UI exclusiva de Android.

### Pendiente / siguiente paso

1. Compilar el APK (`cargo apk build --lib`) con `JAVA_HOME`, `ANDROID_HOME` y
   `NDK_HOME`; copiar el artefacto a `dist/` y documentar la ruta.
2. Probar manualmente el diálogo de guardado en escritorio (CSV y Julia): abrir,
   cancelar (toast) y extensión añadida automáticamente.
3. Revisar de nuevo el Diagrama en móvil tras los últimos cambios y el escritorio
   a 1280×700.
4. Actualizar `README.md`, `docs/COMPILACION.md`, `docs/GUIA_USUARIO.md` y
   `CHANGELOG.md`.
5. Reejecutar `cargo fmt --check`, clippy `-D warnings`, tests y
   `cargo run -- --check`.

### Notas

- Todo lo de 0.4.2 está sin commitear; el último commit es `629ff80 v0.4.1`.
- Los últimos ajustes de layout se hicieron en una sesión posterior sobre los
  mismos cambios sin commitear; no hay commits intermedios.
