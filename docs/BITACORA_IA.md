# Bitácora de agentes de IA

Registro cronológico de sesiones de IA sobre el repositorio. La entrada más
reciente va arriba. Instrucciones para agentes: [`AGENTS.md`](../AGENTS.md).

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
