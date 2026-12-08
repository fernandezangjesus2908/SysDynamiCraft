# Bitácora de agentes de IA

Registro cronológico de sesiones de IA sobre el repositorio. La entrada más
reciente va arriba. Instrucciones para agentes: [`AGENTS.md`](../AGENTS.md).

---

## 2026-12-07 · v0.5.1: mejoras móviles, scope y comunidad

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (implementación, artefactos y commit)
**Versión:** 0.5.1
**Resumen:** Se implementaron los cambios de la 0.5.1: panel móvil único de control y scope, márgenes, historial con segundo exacto, paneo del scope, zoom de escritorio, menú de comunidad y plantillas de issues. Se generaron AppImage, EXE y APK.

### Objetivo
- Mejorar la experiencia móvil y el control del osciloscopio.
- Añadir un canal de errores y sugerencias vía GitHub.
- Publicar los artefactos de la 0.5.1.

### Cambios
- `src/app.rs`: `MobilePane` con 4 paneles; `draw_mobile_control_scope`; márgenes 12 dp y ancho máximo 560; `DragValue` para segundos exactos; arrastre del scope; menús Zoom y Ayuda/Comunidad en escritorio.
- `src/ui/scope_screen.rs`: input numérico de segundos y botón volver a vivo.
- `src/ui/block_diagram.rs`: `ScrollSource.drag = false` para arrastrar bloques con el dedo; el lienzo se desplaza con la barra.
- `.github/ISSUE_TEMPLATE/`: plantillas de bug, mejora y configuración.
- `README.md`: sección 0.5.1, enlaces de comunidad, corrección de `&amp;` y textos.
- `CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`, metainfo y guías: versión 0.5.1.
- Fuentes CJK y laboratorio de péndulo se mantienen de la 0.5.0.

### Comandos y resultados
- `cargo fmt --check` → OK; `cargo test --lib` → 52 passed; `cargo clippy --all-targets -- -D warnings` → limpio; `cargo run -- --check` → OK.
- AppImage: `dist/SysDynamiCraft-0.5.1-x86_64.AppImage`, 6.4 MB, SHA-256 `37a3511d85866e6f9fdae2ec4ff650e36939f387a76f9702abe040c1484bea7c`; `--check` OK.
- EXE: `dist/SysDynamiCraft-0.5.1-windows-x86_64.exe`, 7.9 MB, SHA-256 `30ad062650b5e6e856a33b1b4e2b2ee5759a7fc5f0ef2d2f8ba93b44ec1788d6`; PE32+ x86-64; strings 0.5.1.
- APK: `dist/SysDynamiCraft-0.5.1.apk`, 175 MB, SHA-256 `e5235a83a8a3acb7a21363d52344455e8ac31a20b1e0b526929d093bfac6edab`; versionName 0.5.1, ABIs arm64-v8a + armeabi-v7a.

### Decisiones
- El menú de comunidad se dejó en escritorio; en móvil se enlaza desde el README para no añadir un popup extra.
- El arrastre táctil de bloques usa `ScrollSource.drag = false`; el lienzo se mueve con la barra.
- Los binarios quedan en `dist/` y no se versionan.

### Pendiente / siguiente paso
1. Probar el APK en un dispositivo Android y revisar CJK en pantalla real.
2. Generador Julia ODE/Taylor propio (sigue usando la TF linealizada).
3. Flathub: manifiesto humano, historial y release estable.

### Bloqueos
- Ninguno. Commit `v0.5.1` y push ligero sin binarios.

## 2026-12-07 · Plan de la 0.5.1 documentado en README

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (documentación); implementación no iniciada
**Versión:** 0.5.0 (plan para 0.5.1)
**Resumen:** Se documentó en el README el alcance de la 0.5.1: unificación de
Control y Scope en móvil, márgenes, arrastre táctil de bloques, input numérico
de historial, paneo del scope, calibración de zoom y menú de comunidad/GitHub.
No se modificó código.

### Objetivo
- Dejar por escrito el plan de la 0.5.1 antes de implementarlo.

### Cambios
- `README.md`: nuevas secciones **Próxima versión 0.5.1** y **Comunidad y soporte**.
- `docs/BITACORA_IA.md`: esta entrada.

### Comandos y resultados
- `git diff --check` → sin errores.
- `git status --short` → solo `README.md` y `docs/BITACORA_IA.md` modificados;
  `flathub.wiki/` sigue sin tocar.

### Decisiones
- La 0.5.1 se limita a UI/UX; no cambia modelos físicos ni añade dependencias.
- Los reportes de error y sugerencias se abren en GitHub Issues; no hay
  telemetría ni envío automático.

### Pendiente / siguiente paso
1. Implementar la 0.5.1 en Build.
2. Crear `.github/ISSUE_TEMPLATE/` y el menú Ayuda / Comunidad.
3. Actualizar versión, CHANGELOG, metainfo y guías.

### Bloqueos
- Ninguno.

## 2026-12-07 · Artefactos de la 0.5.0 generados

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (AppImage, EXE y APK de 0.5.0 generados y verificados); commit pendiente
**Versión:** 0.5.0
**Resumen:** Se generaron los tres artefactos de la 0.5.0: AppImage en el host,
APK debug en el contenedor Android y EXE de Windows con `cargo-xwin`. Los tres
se verificaron y quedaron en `dist/`, fuera de git.

### Objetivo
- Producir binarios de la 0.5.0 para Linux, Windows y Android.
- Verificar versión, arquitectura y funcionamiento básico.
- Dejar el repositorio listo para un commit ligero sin binarios.

### Cambios
- `README.md`: tabla de descargas y comandos actualizados a `0.5.0`; tamaño del
  EXE (`7.9 MB`) y sección de novedades de la `0.5.0`.
- `docs/INSTALACION_FLATPAK.md`, `docs/GUIA_USUARIO.md`,
  `docs/COMPILACION.md` y `docs/COMPILACION_ANDROID.md`: referencias de versión
  y nombres de artefactos actualizados a `0.5.0`.
- Sin cambios de código adicionales; los binarios no se versionan.

### Comandos y resultados
- `bash packaging/appimage/build.sh` → `dist/SysDynamiCraft-0.5.0-x86_64.AppImage`
  (6.4 MB). `--check` terminó con
  `OK · simulación, TF, control y análisis coherentes`.
  SHA-256: `09a12d92be9f04c926f528a25cc0ee7e75ae0e431d6c84038306953a33919324`.
- Docker `sysdynamicraft-android`:
  `source /opt/android-build/env.sh && cd /work && cargo apk build --lib`
  → `target/debug/apk/SysDynamiCraft.apk`, copiado a
  `dist/SysDynamiCraft-0.5.0.apk` (174 MB). `aapt2` confirma
  `versionName='0.5.0'`, ABIs `arm64-v8a` + `armeabi-v7a`.
  SHA-256: `bdaa98aca051d81d2fe14c209a63f4bc35a7ca3992684ad7594b5219527ab45a`.
- `cargo xwin build --release --target x86_64-pc-windows-msvc` → EXE de 7.9 MB,
  copiado a `dist/SysDynamiCraft-0.5.0-windows-x86_64.exe`; `file` lo reconoce
  como `PE32+ x86-64` y `strings` confirma `SysDynamiCraft 0.5.0`.
  SHA-256: `0cbf9eb492ad41ace33f5b619660b6a5b071a2277d46ff83fbada4359a0fc4f6`.
- El target `x86_64-pc-windows-msvc` estaba obsoleto (rlibs de rustc 1.100.0
  frente a 1.100.1). Se eliminó el directorio/manifiesto viejo y se reinstaló
  con `rustup target add`.

### Decisiones
- El EXE se compiló localmente con `cargo-xwin` en vez de esperar a CI.
- Los tres binarios se quedan en `dist/` porque el repositorio los ignora; no se
  suben al remoto.
- No se creó tag ni release `v0.5.0`; la release pública sigue siendo `v0.4.1`.

### Pendiente / siguiente paso
1. Commit y push ligero de código, fuentes, docs y bitácora.
2. Generador Julia propio para el péndulo (ODE/Taylor); hoy exporta la TF
   linealizada.
3. Probar el APK en un dispositivo Android 14 y revisar CJK en pantalla.

### Bloqueos
- Ninguno.

---

## 2026-12-07 · v0.5.0: péndulo no lineal con Taylor, idiomas y fuentes CJK

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (compila, tests y clippy en verde); pendiente script Julia propio y commit
**Versión:** 0.5.0
**Resumen:** Se implementó el laboratorio de péndulo (simple e invertido) con planta
no lineal y comparación por serie de Taylor de orden 1/3/5/7, perturbaciones, control
de ángulo, export CSV, cuatro idiomas nuevos (finés, chino, alemán, coreano) y fuentes
CJK. Versión subida a 0.5.0.

### Objetivo
- Añadir el laboratorio `Péndulo` (simple e invertido) con linealización por Taylor.
- Selector discreto del orden de Taylor (sin slider), parámetros con slider y perturbaciones.
- Compatibilidad con exportación CSV/JL, control y scope del sistema.
- Idiomas finés, chino simplificado, alemán y coreano.

### Cambios
- `src/systems/pendulum.rs`: nuevo módulo con `PendulumMode`, `TaylorOrder`, `Perturbation`
  y `PendulumSystem` (estados `[θ,ω]` simple / `[x,ẋ,θ,θ̇]` invertido, RK4 no lineal,
  réplica Taylor paralela, perturbación impulso/escalón/seno, 5 tests).
- `src/math.rs`: `rk4_step_fn` para integración RK4 con cierre de derivadas genérico.
- `src/systems/mod.rs`: `Lab::Pendulum` y métodos asociados (6 laboratorios).
- `src/lib.rs`: alias CLI `pendulo`/`pendulum`.
- `src/app.rs`: campo `pendulum`, `ShadowPlant::Pendulum`, atajos (Num6), icono y color.
- `src/ui/controls.rs`, `animation.rs`, `mini.rs`: panel de péndulo, animación simple e
  invertida, escena del osciloscopio.
- `src/export.rs`, `sensors.rs`, `analysis_panel.rs`, `block_diagram.rs`, `dragdrop.rs`:
  soporte de laboratorio.
- `src/i18n.rs`: `Lang` a 8 idiomas, macro `translations_ext!` y tabla ext con ~100 claves.
- `assets/fonts/`: `NotoSansSC-Regular.otf`, `NotoSansKR-Regular.otf` (+ licencias OFL);
  `src/theme.rs` registra `sysd_cjk_sc`/`sysd_cjk_kr` como fallback.
- `Cargo.toml`/`Cargo.lock`, `CHANGELOG.md`, metainfo y `README.md` a 0.5.0.

### Comandos y resultados
- `cargo check --all-targets` → compila sin errores.
- `cargo test --lib` → 52 passed, 0 failed.
- `cargo clippy --all-targets -- -D warnings` → sin avisos.
- `cargo run -- --check` → `OK · simulación, TF, control y análisis coherentes`.
- `cargo fmt` aplicado.

### Decisiones
- La planta se mantiene no lineal; Taylor se usa para análisis/control (linealización de
  primer orden) y para una réplica paralela comparada en el scope (traza `aux`/θ_T).
- Péndulo invertido: control solo de ángulo (el carro puede derivar), como se acordó.
- Perturbaciones solo en este laboratorio; impulso como patada puntual de velocidad.

### Pendiente / siguiente paso
1. Generador Julia propio del péndulo (ODE/Taylor/control/perturbación); hoy exporta la TF linealizada.
2. Hacer commit (no hay commit de la 0.5.0 todavía).
3. Revisar visualmente las fuentes CJK y la UI móvil del péndulo.

### Bloqueos
- Ninguno.

---

## 2026-12-07 · Plan de la 0.5.0 documentado en README

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (documentación); implementación no iniciada
**Versión:** 0.4.2 (plan para 0.5.0)
**Resumen:** Se trasladó al README el plan del laboratorio de péndulo simple e
invertido con Taylor, control, exportación, perturbaciones y nuevos idiomas. No
se modificó código ni se inició la versión 0.5.0.

### Objetivo
- Dejar las instrucciones de la 0.5.0 en el Markdown principal.

### Cambios
- `README.md`: nueva sección «Próxima versión 0.5.0 · Péndulo y Taylor» con
  alcance, fases de implementación, criterios de aceptación y notas técnicas.

### Comandos y resultados
- `git diff --check` → sin errores.
- `git diff --stat` → `README.md`, 106 líneas añadidas.
- `git status --short` → `README.md` y `docs/BITACORA_IA.md` modificados;
  `flathub.wiki/` sigue sin tocar.

### Decisiones
- No se implementó nada de la 0.5.0; solo se documentó el plan.
- Se mantiene la versión 0.4.2 y el commit `d268be5` como base.

### Pendiente / siguiente paso
1. Implementar la 0.5.0 siguiendo la sección del README.
2. Actualizar versión, changelog, metainfo, documentación y pruebas.

### Bloqueos
- Ninguno.

## 2026-12-07 · AppImage de v0.4.2 regenerado

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado
**Versión:** 0.4.2
**Resumen:** Tras cerrar la instancia anterior del AppImage, se regeneró el
artefacto con los metadatos, el icono y el `.desktop` basados en el app ID.

### Objetivo
- Regenerar el AppImage de la `0.4.2` después de unificar los metadatos con
  el app ID.
- Verificar que el binario sigue pasando la comprobación interna.

### Cambios
- `dist/SysDynamiCraft-0.4.2-x86_64.AppImage`: regenerado; no se versiona.
- `packaging/appimage/build.sh`: ya usaba los nombres con app ID; sin cambios
  adicionales en esta pasada.

### Comandos y resultados
- `bash packaging/appimage/build.sh` → compilación release y empaquetado
  correctos; AppImage de 5.9 MB.
- `sha256sum dist/SysDynamiCraft-0.4.2-x86_64.AppImage` →
  `e0e2118ece58ed8c60725da9d65878a5c496c532fab2158ad2ab6d80da072d9a`.
- `APPIMAGE_EXTRACT_AND_RUN=1 ./dist/SysDynamiCraft-0.4.2-x86_64.AppImage --check`
  → `OK · simulación, TF, control y análisis coherentes`.

### Decisiones
- Se esperó a que la instancia anterior se cerrara; no se mató el proceso del
  usuario. El error `Text file busy` desapareció al liberar el archivo.
- El aviso de appimagetool sobre `.appdata.xml` es no bloqueante: el metainfo
  `.metainfo.xml` está instalado y Flatpak lo compone correctamente.

### Pendiente / siguiente paso
1. Probar la GUI del AppImage regenerado.
2. Publicar la `v0.4.2` (tag + release) si se decide.
3. Fase Flathub: manifiesto escrito por una persona, más historial, release
   estable y metadatos en inglés.

### Git
- El AppImage vive en `dist/` y está ignorado por git.
- Esta entrada y el resto del trabajo de Flatpak se incluyen en el commit de
  cierre de la sesión.

---

## 2026-12-07 · Flatpak local de v0.4.2

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (Flatpak local compilado, instalado y probado); Flathub pendiente
**Versión:** 0.4.2
**Resumen:** Se añadió un manifiesto Flatpak local para Linux con runtime
`26.08`, extensión Rust, permisos mínimos y nombres basados en el app ID. Se
compiló, instaló y verificó con `--check`; el AppImage no se pudo regenerar
porque la versión anterior seguía en ejecución.

### Objetivo
- Dejar SysDynamiCraft listo para ejecutarse como Flatpak local.
- Unificar los metadatos de escritorio y AppImage con el app ID.
- Evitar que el diálogo de exportación dependa de una carpeta no escribible.

### Cambios
- `packaging/flatpak/io.github.fernandezangjesus2908.SysDynamiCraft.yml`:
  manifiesto local con `org.freedesktop.Platform`/`Sdk` `26.08`, extensión
  `org.freedesktop.Sdk.Extension.rust-stable`, compilación offline y permisos
  `ipc`, Wayland, X11 y DRI.
- `packaging/flatpak/build.sh`: comandos `build`, `check`, `run` y `clean`.
- `packaging/flatpak/cargo-sources.json`: dependencias de `Cargo.lock` para el
  build offline.
- `packaging/appimage/io.github.fernandezangjesus2908.SysDynamiCraft.desktop`:
  renombrado desde `SysDynamiCraft.desktop`, icono con app ID y categorías
  `Education;Engineering;Physics;`.
- `packaging/appimage/io.github.fernandezangjesus2908.SysDynamiCraft.metainfo.xml`:
  `launchable` con app ID, `<developer>` (sustituye `developer_name`), capturas
  y notas de la 0.4.2.
- `packaging/appimage/build.sh`: usa los nuevos nombres de escritorio e icono.
- `src/export.rs`: bajo Flatpak no fija `set_directory(export_dir())`; el portal
  elige la carpeta.
- `.gitignore`: ignora `/build-dir/` y `/.flatpak-builder/`.
- `docs/INSTALACION_FLATPAK.md`: guía de build, ejecución, permisos y problemas.
- `README.md`: fila de Flatpak, inicio rápido, requisitos, novedad y enlace a la
  guía.

### Comandos y resultados
- `flatpak-builder --user --install --force-clean build-dir packaging/flatpak/io.github.fernandezangjesus2908.SysDynamiCraft.yml`
  → compila e instala; `cargo build --release --locked --offline` termina en
  4m 14s.
- `flatpak run io.github.fernandezangjesus2908.SysDynamiCraft --check` → exit 0;
  `OK · simulación, TF, control y análisis coherentes`.
- `timeout 8s flatpak run io.github.fernandezangjesus2908.SysDynamiCraft` → exit
  124, sin errores; la GUI arranca.
- `flatpak info io.github.fernandezangjesus2908.SysDynamiCraft` → versión 0.4.2,
  runtime 26.08, tamaño 12.4 MB.
- `appstreamcli validate packaging/appimage/io.github.fernandezangjesus2908.SysDynamiCraft.metainfo.xml`
  → pasa (1 redundante).
- `desktop-file-validate packaging/appimage/io.github.fernandezangjesus2908.SysDynamiCraft.desktop`
  → pasa.
- `bash -n packaging/flatpak/build.sh` y `bash -n packaging/appimage/build.sh`
  → pasan.
- `cargo fmt --check` → sin errores.
- `cargo test` → 47 pruebas, 0 fallos.
- `bash packaging/appimage/build.sh` → compila y linuxdeploy termina, pero
  appimagetool falla con `Text file busy` porque el AppImage anterior sigue
  montado/ejecutándose.

### Decisiones
- Se usa el app ID `io.github.fernandezangjesus2908.SysDynamiCraft` también para
  el `.desktop` y el icono, para cumplir la convención de Flatpak.
- Runtime `26.08` por ser el más reciente instalado; extensión Rust `1.98.0`.
- Sin `--filesystem=home` ni red: los diálogos usan XDG Portal.
- El manifiesto local no se enviará a Flathub: la política prohíbe manifiestos
  generados por IA y el proyecto aún no tiene historial ni release estable.

### Pendiente / siguiente paso
1. Cerrar la instancia del AppImage en ejecución y regenerar
   `dist/SysDynamiCraft-0.4.2-x86_64.AppImage` si se quiere el artefacto
   actualizado.
2. Fase Flathub: cuando haya más historial y tag `v0.4.2`, una persona debe
   escribir el manifiesto, añadir metadatos en inglés y abrir el PR.

### Bloqueos
- El AppImage anterior sigue ejecutándose (PID 41335) y mantiene montado el
  archivo; no se mató el proceso del usuario.
- Flathub: historial de 3 días, sin tag `v0.4.2`, release `v0.4.1` aún
  pre-release y política de contenido IA.

### Estado de git
- Sin commit. Cambios: `.gitignore`, `README.md`, `docs/BITACORA_IA.md`,
  `docs/INSTALACION_FLATPAK.md`, `packaging/appimage/build.sh`, el `.desktop`
  renombrado, el metainfo, `src/export.rs` y `packaging/flatpak/` sin
  seguimiento.
- `flathub.wiki/` sigue sin tocar.

## 2026-12-07 · Tema oscuro Kvantum para el GNU Octave del sistema

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (configuración externa al repositorio)
**Versión:** sin cambios
**Resumen:** Se mejoró la interfaz de GNU Octave 11.3.0 del equipo con el motor
de temas Kvantum (`KvGnomeDark`) y los modos oscuros de editor, terminal, editor
de variables y workspace. No se modificó código del proyecto.

### Objetivo
- Sustituir la interfaz clara por una oscura y coherente con GNOME/Wayland.
- Usar un plugin de estilo Qt6 moderno sin afectar al resto de aplicaciones.

### Cambios
- Paquetes del sistema: `kvantum 1.1.9-1` y `qt6ct 0.11-10` (Arch, `extra`).
- `~/.config/Kvantum/kvantum.kvconfig`: `theme=KvGnomeDark`.
- `~/.local/bin/octave-kvantum`: lanzador que exporta
  `QT_STYLE_OVERRIDE=kvantum` solo si existe `libkvantum.so`.
- `~/.local/share/applications/org.octave.Octave.kvantum.desktop`: entrada de
  menú «GNU Octave (Kvantum)», sin sobrescribir la original.
- `~/.config/octave/octave-gui.ini`: `style=default`; `color_mode=1` en
  `[editor]`, `[terminal]`, `[variable_editor]` y `[workspaceview]`.
  Copia previa en `~/.config/octave/octave-gui.ini.bak-20261207-151201`.

### Comandos y resultados
- `pkexec pacman -S --needed --noconfirm kvantum qt6ct` → instalación correcta.
- `kvantummanager --set KvGnomeDark` → configuración escrita.
- Verificación en el proceso: `grep -c libkvantum /proc/<pid>/maps` → 5 y
  `QT_STYLE_OVERRIDE=kvantum` en el entorno; Qt6 nativo Wayland.
- Se eliminó `octave-workspace` (11 bytes) que generó una prueba en la raíz del
  repositorio.

### Decisiones
- Se usa un lanzador dedicado en lugar de exportar la variable globalmente para
  no imponer Kvantum al resto de apps Qt6.
- Con Kvantum hay que dejar `style=default` en Octave: si se selecciona
  `Fusion-Dark`, Octave fuerza su propio estilo y anula el plugin.
- `Fusion-Dark` nativo queda como alternativa de reversión sin dependencias.

### Pendiente / siguiente paso
1. Confirmar el resultado visual con el usuario.
2. Si algún dock de Octave queda con colores mezclados, probar `KvArcDark` o
   `KvDark`, o volver a `Fusion-Dark`.

### Bloqueos
- No se pudo tomar captura para verificar visualmente: GNOME deniega
  `org.gnome.Shell.Screenshot` a procesos externos. La comprobación se hizo por
  librerías cargadas y configuración.

### Estado de git
- Sin cambios nuevos del repositorio por esta sesión. Persisten modificaciones
  previas ajenas: `README.md`, `docs/BITACORA_IA.md` y `flathub.wiki/`.

## 2026-12-07 · README renovado con Android y artefactos 0.4.2

**Agente:** DeepSeek V4.1 Flash (OpenCode)
**Estado:** completado (documentación; sin cambios de código)
**Versión:** 0.4.2
**Resumen:** Se rehízo la portada del README con cabecera centrada, badges,
captura, tabla de descargas, sección Android y novedades de la 0.4.2; también se
corrigió la duplicidad y el breakpoint de la interfaz móvil.

### Objetivo

- Mejorar la estética y la legibilidad del README.
- Incorporar los cambios recientes: artefactos 0.4.2, APK Android, Docker y
  empaquetado.
- Mantener la información técnica y los enlaces existentes.

### Cambios

- `README.md`: cabecera centrada con logo, título, lema y badges; captura con
  pie; tabla de descargas; inicio rápido para AppImage, EXE, Android y código
  fuente; sección de novedades 0.4.2; tabla de requisitos; sección Android con
  el toolchain Docker y el estado del APK; tabla de documentación con las guías
  nuevas; árbol de directorios plegable; corrección del breakpoint móvil a
  1100×620 px y eliminación de la duplicidad.
- No se tocó código Rust, `Cargo.toml` ni binarios.

### Comandos y resultados

- `git diff --check` → sin errores.
- Comprobación de enlaces locales con Python → sin enlaces rotos.
- `git diff --stat` → `README.md`, 170 inserciones y 66 eliminaciones.
- Sin pruebas de compilación: el cambio es solo documentación.

### Decisiones

- Se refleja el estado real: la última release publicada es `v0.4.1`; los
  artefactos de `0.4.2` están en `dist/` y aún no se publicaron.
- Se documenta el APK como debug y se aclara que la variante release sigue
  pendiente de keystore.
- Se enlazan `docs/COMPILACION_ANDROID.md` y
  `docs/INSTALACION_ANDROID_DOCKER.md` desde la portada.

### Pendiente / siguiente paso

1. Revisar el README renderizado en GitHub.
2. Hacer commit y push del README si se quiere publicar.
3. Crear el tag/release `v0.4.2` cuando se decida publicar los binarios.

### Notas

- `README.md` quedó modificado y sin commitear.
- `flathub.wiki/` sigue sin trackear y no se tocó.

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
