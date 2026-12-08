<p align="center">
  <img src="assets/branding/sysdynamicraft-512.png" width="120" alt="Logo de SysDynamiCraft">
</p>

<h1 align="center">SysDynamiCraft</h1>

<p align="center">
  <strong>Laboratorio interactivo de sistemas dinámicos, análisis y control.</strong><br>
  Construye, simula y regula sistemas físicos en tiempo real, sin webview y sin conexión.
</p>

<p align="center">
  <a href="https://github.com/fernandezangjesus2908/SysDynamiCraft/actions/workflows/ci.yml">
    <img src="https://github.com/fernandezangjesus2908/SysDynamiCraft/actions/workflows/ci.yml/badge.svg" alt="CI">
  </a>
  <a href="https://github.com/fernandezangjesus2908/SysDynamiCraft/actions/workflows/release.yml">
    <img src="https://github.com/fernandezangjesus2908/SysDynamiCraft/actions/workflows/release.yml/badge.svg" alt="Release">
  </a>
  <a href="https://github.com/fernandezangjesus2908/SysDynamiCraft/releases">
    <img src="https://img.shields.io/github/v/release/fernandezangjesus2908/SysDynamiCraft?include_prereleases&amp;label=release" alt="Última release">
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-4de1bf.svg" alt="Licencia MIT">
  </a>
  <a href="https://www.rust-lang.org/">
    <img src="https://img.shields.io/badge/Rust-1.88%2B-f74c00.svg" alt="Rust 1.88+">
  </a>
  <a href="julia/">
    <img src="https://img.shields.io/badge/Julia-validaci%C3%B3n-9558b2.svg" alt="Julia">
  </a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Linux-AppImage-4de1bf?logo=linux&logoColor=white" alt="Linux">
  <img src="https://img.shields.io/badge/Windows-EXE-0078D4?logo=windows&logoColor=white" alt="Windows">
  <img src="https://img.shields.io/badge/Android-APK%20debug-3DDC84?logo=android&logoColor=white" alt="Android">
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/e5df0185-061f-4235-a869-5a4628ada04f" alt="Vista de Sistemas dinámicos" width="100%">
  <br>
  <sub>Vista de <strong>Sistemas dinámicos</strong>: física, controles, monitor y análisis en una sola ventana.</sub>
</p>

---

SysDynamiCraft es una aplicación nativa para **escritorio y Android** con la que
puedes construir, simular, analizar y regular sistemas físicos. La interfaz está
escrita en **Rust** con `eframe`/`egui`; la carpeta `julia/` contiene una
implementación de referencia y un conjunto de validaciones numéricas
independientes de los mismos modelos.

> **Sin webview, sin conexión y sin dependencias en tiempo de ejecución.**<br>
> Los binarios ya compilados no necesitan Rust, Julia ni un navegador.

> [!NOTE]
> **Versión actual:** `0.5.1` · **Última release publicada:** `v0.4.1` · **MSRV:** Rust `1.88`
>
> La `0.5.1` añade mejoras móviles, historial con segundo exacto, paneo del
> scope y menú de comunidad. Los artefactos se generan localmente en `dist/` y
> no se versionan; la publicación formal se hará al crear el tag `v0.5.1`.

## Descargas

| Plataforma | Artefacto | Estado |
|---|---|---|
| **Linux x86_64** | `SysDynamiCraft-0.5.1-x86_64.AppImage` · 6.4 MB | Generado en `dist/` · release pendiente |
| **Linux · Flatpak local** | `packaging/flatpak/` | Build local · no publicado en Flathub |
| **Windows x86_64** | `SysDynamiCraft-0.5.1-windows-x86_64.exe` · 7.9 MB | Generado en `dist/` · release pendiente |
| **Android 6.0+** | `SysDynamiCraft-0.5.1.apk` (debug) · target API 34 | Compilado · release pendiente de firma |
| **Código fuente** | `cargo run --release` | Disponible en este repositorio |

La release pública más reciente es **v0.4.1**. Hasta que se publique la `v0.5.1`,
los binarios nuevos viven en `dist/`; las instrucciones para regenerarlos están
en [docs/COMPILACION.md](docs/COMPILACION.md). También puedes consultar las
[releases publicadas](https://github.com/fernandezangjesus2908/SysDynamiCraft/releases).

### Linux · AppImage

```bash
chmod +x dist/SysDynamiCraft-0.5.1-x86_64.AppImage
./dist/SysDynamiCraft-0.5.1-x86_64.AppImage
```

Si el sistema no tiene FUSE:

```bash
./dist/SysDynamiCraft-0.5.1-x86_64.AppImage --appimage-extract-and-run
```

### Linux · Flatpak local

Requiere `flatpak` y `flatpak-builder`, además del runtime, SDK y extensión
Rust `26.08`. La primera vez:

```bash
flatpak remote-add --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install flathub \
  org.freedesktop.Platform//26.08 \
  org.freedesktop.Sdk//26.08 \
  org.freedesktop.Sdk.Extension.rust-stable//26.08
```

Después:

```bash
packaging/flatpak/build.sh build
packaging/flatpak/build.sh run
```

La guía completa, con permisos, archivos instalados y solución de problemas,
está en [docs/INSTALACION_FLATPAK.md](docs/INSTALACION_FLATPAK.md).

### Windows · EXE

Descarga o copia `SysDynamiCraft-0.5.1-windows-x86_64.exe` y ejecútalo. Es un
binario único; no requiere instalar Rust ni Visual Studio.

### Android · APK

El APK usa la misma interfaz y la misma simulación. Está preparado para
**Android 6.0+** (API mínima 23) con **target API 34** y las arquitecturas
`arm64-v8a` y `armeabi-v7a`.

El contenedor `sysdynamicraft-android` se crea una sola vez siguiendo la guía de
Docker enlazada. Si ya existe:

```bash
docker start sysdynamicraft-android
docker exec -it -u builder sysdynamicraft-android bash
source /opt/android-build/env.sh
cd /work
cargo apk build --lib
adb install -r target/debug/apk/SysDynamiCraft.apk
```

- Compilación Android: [docs/COMPILACION_ANDROID.md](docs/COMPILACION_ANDROID.md)
- Toolchain reproducible en Docker: [docs/INSTALACION_ANDROID_DOCKER.md](docs/INSTALACION_ANDROID_DOCKER.md)

La variante **release** del APK queda pendiente de configurar
`[package.metadata.android.signing.release]` con un keystore.

### Desde el código fuente

```bash
git clone https://github.com/fernandezangjesus2908/SysDynamiCraft.git
cd SysDynamiCraft
cargo run --release
```

| Plataforma | Requisitos |
|---|---|
| **Linux** | Rust estable 1.88+, `pkg-config`, cabeceras de X11/Wayland, `libxkbcommon` y una GPU/controlador OpenGL. |
| **Linux (Flatpak)** | `flatpak`, `flatpak-builder`, runtime/SDK `26.08` y extensión Rust. |
| **Windows** | Rust estable 1.88+ y el toolchain MSVC. |
| **Android** | Docker (recomendado) o JDK 17, SDK 34, NDK r29 y `cargo-apk`. |

## Novedades de la 0.4.2

- **Biblioteca dinámica en el diagrama de bloques**: sumas, ganancias,
  integradores, derivadores y registros que se añaden, arrastran, conectan y
  eliminan con sus cables recalculados automáticamente.
- **Viaje en el tiempo del osciloscopio**: en pausa puedes elegir un instante del
  historial y verlo en el centro de la gráfica, con el pasado a la izquierda y el
  futuro a la derecha.
- **Interfaz móvil propia**: navegación por paneles, una columna en retrato y dos
  columnas para física y osciloscopios en apaisado, compartiendo tema,
  configuración e historial con el escritorio.
- **Exportación Julia renovada** con `ControlSystems.jl` y `Plots.jl`: informe de
  polos, márgenes, sobreimpulso y asentamiento, más escalón, lugar de las raíces
  y Bode.
- **Empaquetado Android**: APK debug para `arm64-v8a` y `armeabi-v7a`, toolchain
  reproducible en Docker y guía de compilación.
- **Empaquetado de escritorio**: AppImage y EXE de la `0.4.2` generados, y
  corrección del script de AppImage para que la descarga de herramientas no
  contamine la ruta en CI.
- **Flatpak local**: manifiesto para Linux con runtime `26.08`, permisos mínimos
  y diálogos de archivo vía portal.

## Novedades de la 0.5.0 · Péndulo y Taylor

> **Estado:** implementado en la `0.5.0`. Esta sección resume el alcance y las
> fases del laboratorio de péndulo.

El objetivo de la `0.5.0` es añadir un laboratorio de **péndulo simple e
invertido** con dinámica no lineal, comparación con una linealización por serie
de Taylor, control, osciloscopio y exportación.

### Alcance

- Un único laboratorio **Péndulo** con selector **Simple / Invertido**.
- **Simple:** estados `[θ, ω]`.
- **Invertido:** estados `[x, ẋ, θ, θ̇]`, con el carro sobre una guía.
- **Planta no lineal:** integración RK4 con `sin`/`cos` reales.
- **Comparación Taylor:** la misma planta truncando `sin`/`cos` con una serie de
  Taylor de orden seleccionable. El osciloscopio muestra ambas respuestas.
- **Selector de orden Taylor** discreto, sin slider: `1`, `3`, `5`, `7`
  (etiquetado como “Taylor hasta θ^n”).
- **Parámetros con slider:** masa, longitud, gravedad, amortiguamiento, masa del
  carro y fricción del carro/pivote según el modo.
- **Control:** PID o lead-lag sobre el ángulo. En el invertido se estabiliza
  solo el ángulo; el carro puede desplazarse.
- **Perturbaciones solo en este laboratorio:** ninguna, impulso, escalón o
  seno, aplicadas a la fuerza del carro en el invertido, más un botón
  **Perturbar**.
- **Exportación CSV:** canales de ángulo, velocidad angular, posición del carro
  y fuerza de control, con los nombres y unidades del laboratorio.
- **Exportación Julia:** script propio con parámetros, orden de Taylor, EDO no
  lineal, control, perturbación y gráficas de ángulo y carro.
- **Idiomas nuevos:** finlandés (`fi`, `Suomi`), chino simplificado
  (`zh-CN`, `中文`), alemán (`de`, `Deutsch`) y coreano de Corea del Sur
  (`ko-KR`, `한국어`).
- **Versión:** subir a `0.5.0` en `Cargo.toml`, `CHANGELOG.md`, README,
  metainfo y documentación de Flatpak/Android.

### Fases de implementación

1. **Modelo y matemáticas**
   - Crear `src/systems/pendulum.rs` con `PendulumMode { Simple, Inverted }`,
     `PendulumSystem`, `TaylorOrder` y `Perturbation`.
   - Implementar RK4 no lineal y la variante con Taylor truncado.
   - Obtener el jacobiano de primer orden en el equilibrio para el análisis.
   - Añadir pruebas de coeficientes de Taylor, matrices de linealización y
     simulación a ángulo pequeño.

2. **Integración en la aplicación**
   - Añadir `Lab::Pendulum` y actualizar todos los `match` exhaustivos de
     `src/app.rs`.
   - Añadir campo, planta en sombra, refresco, reset, avance, tiempo, orden,
     análisis, traza, control, entrada y clave de modelo.
   - Incluir el laboratorio en el launcher, atajo de teclado `Num6`, paneles
     móviles y chips de laboratorio.

3. **Interfaz**
   - `src/ui/animation.rs`: péndulo simple y carro-péndulo, con flecha de
     perturbación.
   - `src/ui/controls.rs`: selector de modo, orden de Taylor, sliders de
     parámetros y controles de perturbación.
   - `src/ui/analysis_panel.rs`: etiquetas y coeficientes de la linealización.
   - `src/ui/block_diagram.rs`: lazo mínimo del péndulo.

4. **Exportación**
   - CSV mediante `Lab` y los canales de la traza.
   - Rama Julia específica con EDO, Taylor, control y perturbación.
   - Pruebas de CSV y Julia para el nuevo laboratorio.

5. **Idiomas y fuentes**
   - Ampliar `Lang` a 8 idiomas y la macro de traducción a 8 columnas.
   - Traducir todas las claves y revisar textos hardcodeados.
   - Añadir Noto Sans SC y Noto Sans KR (o un TTC CJK) con sus licencias OFL
     y registrarlas como fallback de egui. Valorar `pyftsubset` para no
     engordar el binario/APK.

6. **Versión, documentación y pruebas**
   - Subir a `0.5.0` y actualizar changelog, README, metainfo y guías.
   - Ejecutar `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
     `cargo test` y `cargo run -- --check`.
   - Añadir pruebas de exportación y de completitud de los 8 idiomas.

### Criterios de aceptación

- [ ] Se puede elegir péndulo simple o invertido.
- [ ] La respuesta no lineal y la de Taylor se comparan en el osciloscopio.
- [ ] El orden de Taylor se cambia sin slider; los parámetros, con slider.
- [ ] El control estabiliza el ángulo en ambos modos.
- [ ] Las perturbaciones solo afectan a este laboratorio.
- [ ] CSV y Julia incluyen parámetros, orden, control y perturbación.
- [ ] La interfaz está disponible en español, inglés, portugués, japonés,
      finlandés, chino simplificado, alemán y coreano.
- [ ] Pasan formato, clippy, pruebas y `--check`.

### Notas técnicas

- Un Taylor de orden 3 o superior sigue siendo no lineal. El panel de análisis
  solo puede mostrar polos/Bode de la **linealización de primer orden** en el
  equilibrio; hay que etiquetarlo así.
- `SimCore::integrate` es específico para sistemas LTI. El péndulo necesita una
  ruta de integración no lineal o un cierre de derivadas genérico.
- El control del invertido estabiliza el ángulo, no la posición del carro. Se
  acepta que el carro derive en esta versión.
- El exportador Julia actual asume función de transferencia lineal; el péndulo
  requiere un generador de script propio.
- Los diálogos de archivo de `rfd` ya usan el portal; bajo Flatpak no se impone
  carpeta por defecto.

## Novedades de la 0.5.1 · Mejoras móviles, scope y comunidad

> **Estado:** implementado en la `0.5.1`. Incluye paneles móviles unificados,
> márgenes, historial con segundo exacto, paneo del scope, zoom de escritorio y
> menú de comunidad.

### Móvil

- **Control y scope unificados:** 4 paneles (`Física`, `Control y scope`,
  `Análisis`, `Bloques`). El panel combinado muestra arriba la configuración de
  control y debajo los scopes de lazo abierto y lazo de control, en un solo
  scroll.
- **Tamaño con márgenes:** el contenido va dentro de una tarjeta de ancho máximo
  ~560 dp, centrada y con 12 dp de margen (8 dp en pantallas muy pequeñas),
  respetando la barra de estado y los gestos del sistema.
- **Arrastre táctil de bloques:** selector `Mover` / `Desplazar` en el diagrama.
  En `Mover`, un dedo arrastra el bloque; en `Desplazar`, un dedo mueve el
  lienzo. En escritorio el comportamiento del ratón no cambia.

### Escritorio y móvil

- **Historial con segundo exacto:** campo numérico `t = [12.345] s`, limitado
  al rango real de la traza, con `Ir` o Enter. Activa el historial y sincroniza
  los dos scopes.
- **Paneo del scope sin historial:** arrastrar horizontalmente cualquiera de los
  scopes para desplazar la ventana temporal sin pausar la simulación. Ambos
  comparten ventana; `Volver a vivo` o doble clic restaura el seguimiento. Solo
  en `Scope` y `Control`.
- **Calibrar zoom (solo escritorio):** botón en la barra superior con
  `Restablecer al 100 %`, `Ajustar a la ventana` y un slider manual de 75–150 %.

### GitHub y comunidad

- **Menú Ayuda / Comunidad** en la app de escritorio, desde la barra superior.
  En móvil, los enlaces de comunidad están disponibles en este README.
- Opciones: GitHub del proyecto, reportar un error, sugerir una mejora, ver
  issues y Acerca de.
- Los reportes se abren en GitHub Issues con versión, sistema operativo y
  laboratorio prellenados. Sin telemetría ni envío automático. En Android, si el
  navegador no se abre, se muestra la URL con un botón **Copiar**.

### Criterios de aceptación

- Móvil: 4 paneles y Control + Scope en una sola pantalla, con márgenes visibles.
- Móvil: mover bloques con el dedo y desplazar el lienzo sin mezclar gestos.
- Historial: segundo exacto funcional y sincronizado con ambos scopes.
- Scope: paneo sin historial y `Volver a vivo`.
- Escritorio: zoom visible y funcional; ausente en móvil.
- Comunidad: menú y enlaces de GitHub/issues funcionando.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  y `cargo run -- --check` en verde.

### Fuera de alcance

- Generador Julia ODE/Taylor propio (sigue pendiente de la 0.5.0).
- Flathub (manifiesto humano, historial y release estable).
- Cambios de modelo físico o nuevos laboratorios.

## Laboratorios

| Laboratorio | Modelo | Orden base | Entrada / salida | Componente arrastrable |
|---|---|---:|---|---|
| Circuito RLC | Red escalera R–L–C | 2 | `v_s(t)` / `v_C(t)` | Célula L–C |
| Masa–resorte | Cadena de masas, resortes y amortiguadores | 2 | `F(t)` / `x(t)` | Masa acoplada |
| Motor DC | Armadura + inercia (+ volante flexible) | 2 (5 con volante) | `v_a(t)` / `ω(t)` | Volante flexible |
| Sistema neumático | Línea de aire R–L–C con tobera–aleta y fuelle opcionales | 2 (5 con ambos) | `p_s(t)` / `p_c(t)` | Etapa, tobera–aleta o fuelle |
| Sistema hidráulico | Válvula, columna de aceite y acumulador | 2 | `p_s(t)` / `p_c(t)` | Etapa hidráulica R–L–C |
| Péndulo | Simple (θ, ω) e invertido (carro–péndulo), no lineal + Taylor | 2 (4 invertido) | `τ(t)` / `θ(t)` | — |

Cada etapa adicional añade dos estados (o tres en el caso del volante del motor)
y actualiza automáticamente la función de transferencia, los polos, el Bode, la
discretización y la respuesta temporal. El laboratorio neumático admite además
una tobera–aleta (un estado) y un fuelle (dos estados) como accesorios opcionales.

## Vistas globales

La barra superior organiza la aplicación en tres vistas independientes:

| Vista | Contenido |
|---|---|
| **Sistemas dinámicos** | Los cinco laboratorios, la vista física, los controles, el monitor y el análisis dinámico. |
| **Osciloscopio y control** | Dos osciloscopios grandes (lazo abierto y lazo de control) ejecutándose a la vez, miniatura animada del sistema y los mismos controles de la vista de sistemas. |
| **Diagrama de bloques** | Diagramas vectoriales de lazo abierto y cerrado, fórmulas `C(s)`, `P(s)`, `L(s)` y `T(s)`, biblioteca de sensores genéricos y biblioteca de bloques dinámicos. |

En ventanas menores de **1100 px de ancho o 620 px de alto**, la aplicación
cambia a una **interfaz móvil** propia: navegación por paneles, una columna en
retrato y dos columnas para la física/scope en apaisado. La simulación, el
historial, los controles y el análisis son los mismos; solo cambia la composición.

La configuración es un espejo: cambiar un parámetro, la excitación o la
regulación en **Sistemas dinámicos** actualiza **Osciloscopio y control**, y
viceversa. Las pestañas de los cinco laboratorios solo aparecen dentro de
**Sistemas dinámicos**; los atajos `1`–`5` siguen cambiando el sistema activo
desde cualquier vista.

## Características

- **Menú de inicio** para elegir el tipo de sistema antes de entrar al laboratorio.
- **Añadir componentes arrastrando** desde el panel izquierdo hasta el lienzo
  físico. Los botones de estructura se conservan como alternativa accesible.
- **Simulación en tiempo real** con Runge–Kutta de cuarto orden a 6 kHz.
- **Regulación PID y compensadores de adelanto/atraso** con filtro derivativo,
  anti-windup, saturación y referencia expresada en unidades de salida.
- **Análisis del lazo cerrado**: controlador `C(s)`, lazo abierto `L(s)`,
  márgenes de fase/ganancia, Bode, polos y respuesta al escalón.
- **Análisis dinámico completo**: función de transferencia continua, EDO,
  polos/ceros, mapa de polos, espacio de estados, Bode, márgenes, discretización
  por Tustin, respuesta al escalón e índices de desempeño.
- **Exportación del comportamiento** a CSV y a un script Julia con
  `ControlSystems.jl` y `Plots.jl` en `./exports/`, sin diálogos nativos ni
  dependencias extra.
- **Animaciones físicas vectoriales** de circuitos, masas, motores y fluidos,
  incluidos la tobera–aleta y el fuelle neumático.
- **Monitor temporal** y retrato de fase con inspección del cursor.
- **Osciloscopio doble** de lazo abierto y lazo de control, con ejes temporales
  alineados, ventana ajustable y lectura de referencia, salida y esfuerzo.
- **Miniatura animada** del sistema activo dentro de la vista del osciloscopio.
- **Diagrama de bloques** original con comparador, controlador, planta, lazo y
  sensor de realimentación, más una biblioteca de bloques dinámicos que se
  añaden, arrastran, conectan y eliminan.
- **Viaje en el tiempo** en el osciloscopio: pausa, elige un instante y míralo
  en el centro de la gráfica con el historial a ambos lados.
- **Interfaz móvil** adaptativa, con paneles apilados en retrato y dos columnas
  en apaisado, compartiendo tema y configuración con el escritorio.
- **APK Android** (debug) con la misma interfaz y simulación, para `arm64-v8a` y
  `armeabi-v7a`.
- **Sensores genéricos** con nombres de ingeniería, iconos vectoriales propios y
  modelos `H_s(s) = K/(τs+1)`; sin marcas, logos ni datasheets.
- **Tema oscuro** y tipografías Inter/JetBrains Mono incluidas en el binario.
- **AppImage** portable para Linux, **EXE** para Windows y **APK** para Android.
- **Validación Julia** independiente de los modelos.

## Uso

1. Elige un laboratorio en el menú de inicio.
2. Arrastra el componente del panel **Componentes** hasta la vista física para
   ampliar el modelo.
3. Ajusta la excitación (escalón, senoidal, cuadrada o triangular) y los
   parámetros físicos.
4. Activa **PID** o **Adelanto/Atraso** en la sección **Regulación** para cerrar
   el lazo, o deja **Lazo abierto** para excitar la planta directamente.
5. Usa **Monitor en vivo** para la respuesta temporal y **Análisis dinámico** para
   la función de transferencia, Bode, polos, espacio de estados, discretización y
   comportamiento del lazo cerrado.
6. Cambia a **Osciloscopio y control** para comparar en grande el lazo abierto y
   el lazo de control, o a **Diagrama de bloques** para revisar la estructura y
   el sensor de realimentación.
7. Exporta la traza desde la pestaña **Control** y vuelve al inicio con el botón
   de la casa o la tecla `H`.

### Atajos

| Tecla | Acción |
|---|---|
| `Espacio` | Pausar / reanudar |
| `R` | Reiniciar la simulación activa |
| `1` … `5` | Abrir RLC, masa–resorte, motor, neumático o hidráulico |
| `H` | Volver al menú de inicio |

### Línea de comandos

```bash
sysdynamicraft                     # menú de inicio
sysdynamicraft --lab rlc           # abrir directamente un laboratorio
sysdynamicraft --lab mas
sysdynamicraft --lab motor
sysdynamicraft --lab neumatico
sysdynamicraft --lab hidraulico
sysdynamicraft --check             # verificar todos los modelos
sysdynamicraft --version
sysdynamicraft --help
```

## Análisis incluido

- Función de transferencia `H(s) = C(sI−A)⁻¹B + D`.
- Polos y ceros con Durand–Kerner y pulido de Newton.
- Forma canónica de segundo orden (`ωₙ`, `ζ`, ganancia).
- Respuesta al escalón, sobreimpulso, tiempo de pico, subida y asentamiento.
- Diagrama de Bode, ancho de banda y márgenes de fase/ganancia.
- Discretización por Tustin y polos/ceros en `z`.
- Ecuaciones de estado y etiquetas de cada variable.

## Regulación y lazo cerrado

La sección **Regulación** del panel izquierdo está disponible en los cinco
laboratorios:

- **Lazo abierto**: la excitación se aplica directamente a la planta.
- **PID**:
  `C(s) = Kp + Ki/s + Kd·s/(τ_d·s + 1)`, con `Kp`, `Ki`, `Kd` y el filtro
  derivativo `τ_d`. Incluye anti-windup condicional y saturación opcional del
  esfuerzo de control.
- **Adelanto/Atraso**: `C(s) = K·(s+z)/(s+p)`. El adelanto usa `z < p` para
  aumentar el margen de fase; el atraso usa `p < z` para atenuar alta frecuencia.

La referencia se expresa en unidades de salida: la excitación se multiplica por
la ganancia DC de la planta para que el valor final pedido coincida con el del
lazo abierto. El regulador se ejecuta a 6 kHz junto con la planta; el
compensador se discretiza con retenedor de orden cero y la derivada del PID usa
un filtro exponencial exacto.

La pestaña **Control** muestra `C(s)`, el lazo abierto `L(s) = C(s)·P(s)`, el
lazo cerrado `T(s) = L/(1+L)`, los márgenes de fase y ganancia, el Bode de
`L(s)`, los polos de `T(s)` y su respuesta al escalón.

## Osciloscopio y control

La vista **Osciloscopio y control** coloca dos gráficas grandes en pantalla:

- **Lazo abierto**: una réplica espejo de la planta y la excitación activas, con
  el controlador desconectado.
- **Lazo de control**: la simulación activa, con el modo de regulación elegido
  (`Off`, PID o adelanto/atraso).

Ambas réplicas avanzan con el mismo paso RK4 de 6 kHz y comparten la ventana
temporal. El panel izquierdo es el mismo de **Sistemas dinámicos** (sin la
paleta de arrastre), de modo que cualquier cambio se refleja en las dos vistas.
La franja superior muestra una miniatura animada del sistema físico.

Si el controlador está en **Lazo abierto**, la gráfica de control muestra la
simulación sin realimentación, con un aviso y el botón **Activar PID** para
cerrar el lazo y reiniciar la traza.

## Diagrama de bloques y sensores

La vista **Diagrama de bloques** dibuja con formas vectoriales propias:

- el lazo abierto `Y(s) = P(s)·U(s)`;
- el lazo cerrado con referencia, comparador, controlador `C(s)`, planta `P(s)`,
  sensor `H_s(s)` y realimentación;
- las fórmulas de `C(s)`, `L_s(s) = C(s)·P(s)·H_s(s)` y
  `T_s(s) = C(s)·P(s)/(1 + C(s)·P(s)·H_s(s))`.

La biblioteca incluye doce sensores genéricos: ideal, tensión, Hall, encoder
incremental, tacogenerador, potenciómetro, LVDT, galga extensométrica,
termopar/RTD, transductor de presión, caudalímetro y acelerómetro. Se elige el
sensor del bloque de realimentación y se ajustan su ganancia y constante de
tiempo. Los nombres son técnicos y genéricos; los iconos, textos y modelos son
originales de este proyecto y no dependen de licencias de terceros.

## Exportación

La pestaña **Control** incluye dos botones de exportación. Los archivos se
escriben en `./exports/` (se crea si no existe) con nombres con marca temporal:

```text
exports/sysdynamicraft_<laboratorio>_<epoch>.csv
exports/sysdynamicraft_<laboratorio>_<epoch>.jl
```

El CSV contiene `time_s`, `reference`, `output`, `control_effort` y la señal
auxiliar, con las unidades del laboratorio en las cabeceras. El script Julia usa
`ControlSystems.jl` y `Plots.jl`: reconstruye la planta y el controlador activos,
imprime polos, márgenes, sobreimpulso y tiempo de asentamiento, y abre un panel
con respuesta al escalón, lugar de las raíces y Bode con márgenes. Julia solo es
necesaria para ejecutar el script exportado, no para usar la aplicación.

## Sistemas de fluidos

Los laboratorios neumático e hidráulico usan la analogía eléctrica R–L–C:

```text
p_s ── R ── L ──┬── p_c
                │
                C
                │
               ─┴─
```

- `R` = resistencia al flujo (orificio o válvula), en `bar·s/L`.
- `L` = inertancia del fluido (masa en la tubería), en `bar·s²/L`.
- `C` = capacitancia fluida (acumulador), en `L/bar`.

Con una etapa:

```text
P_c(s)          1
────── = ───────────────────
P_s(s)   L·C·s² + R·C·s + 1
```

### Accesorios neumáticos

El laboratorio neumático permite añadir, además de las etapas R–L–C:

- **Tobera–aleta**: un volumen intermedio alimentado por un restrictor fijo
  `R_f` y descargado por la tobera `R_n`. Añade un estado de presión `p_n`:
  `C_n·dp_n/dt = (p_s − p_n)/R_f − p_n/R_n`, con ganancia estática
  `p_n/p_s = R_n/(R_f + R_n)`.
- **Fuelle**: una pared móvil acoplada a la presión de salida. Añade dos estados
  `x_b` y `v_b`: `m_b·dv_b/dt + c_b·v_b + k_b·x_b = A_b·p_c`. El fuelle consume
  caudal `A_b·v_b` del último nodo, de modo que la salida sigue siendo `p_c`.

La implementación completa, unidades internas, ecuaciones y supuestos están en
[docs/MODELOS.md](docs/MODELOS.md).

## Estructura del proyecto

<details>
<summary><strong>Ver árbol de directorios</strong></summary>

```text
src/
  main.rs              CLI y arranque de la ventana
  app.rs               menú, paneles, simulación, control y drag & drop
  analysis.rs          TF, polos, Bode, Tustin y métricas
  control.rs           PID, adelanto/atraso y análisis del lazo cerrado
  export.rs            exportación de trazas a CSV y a Julia
  math.rs              complejos, polinomios, matrices, RK4
  theme.rs             tema visual y tipografías
  systems/
    mod.rs             laboratorios, excitación, trazas y simulación
    rlc.rs             red escalera R–L–C
    mas.rs             cadena masa–resorte
    motor.rs           motor DC y volante flexible
    fluid.rs           sistemas neumático e hidráulico
    sensors.rs         biblioteca de sensores genéricos
  ui/
    animation.rs       animaciones físicas
    mini.rs            miniatura compacta del sistema activo
    controls.rs        panel de parámetros y componentes
    dragdrop.rs        tarjetas arrastrables
    analysis_panel.rs  panel de análisis
    plotting.rs        gráficas vectoriales y osciloscopio grande
    scope_screen.rs    vista de osciloscopio y control
    block_diagram.rs   diagramas de bloques y sensores
julia/                 validación numérica de referencia
docs/                  arquitectura, modelos, guía y compilación
packaging/             AppImage, escritorio, Android y Windows
scripts/               compilación y validación
```

</details>

## Documentación

| Documento | Contenido |
|---|---|
| [Guía de usuario](docs/GUIA_USUARIO.md) | Recorrido por la interfaz, los laboratorios y las vistas. |
| [Arquitectura](docs/ARQUITECTURA.md) | Organización del código, simulación y capas de la UI. |
| [Modelos matemáticos](docs/MODELOS.md) | Ecuaciones, unidades y supuestos de cada sistema. |
| [Compilación y empaquetado](docs/COMPILACION.md) | Linux, Windows, AppImage y validación. |
| [Compilación Android](docs/COMPILACION_ANDROID.md) | APK, SDK, NDK, `cargo-apk` y firma. |
| [Android en Docker](docs/INSTALACION_ANDROID_DOCKER.md) | Toolchain reproducible sin tocar el host. |
| [Flatpak local](docs/INSTALACION_FLATPAK.md) | Build, instalación, permisos y solución de problemas. |
| [Validación Julia](julia/README.md) | Implementación de referencia y pruebas numéricas. |
| [Contribuir](CONTRIBUTING.md) | Guía para cambios, pruebas y estilo. |
| [Cambios](CHANGELOG.md) | Historial de versiones y novedades. |

## Validación

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- --check
julia --project=julia julia/validacion.jl   # opcional, requiere Julia
```

La validación Julia no forma parte del binario: es una segunda implementación
independiente para comprobar ganancias DC, estabilidad y frecuencias naturales.
La CI ejecuta además `cargo fmt --check`, `cargo clippy`, los tests y `--check`
en Linux, y compila el EXE de Windows.

## Comunidad y soporte

- **Repositorio:** [github.com/fernandezangjesus2908/SysDynamiCraft](https://github.com/fernandezangjesus2908/SysDynamiCraft)
- **Issues abiertos:** [github.com/fernandezangjesus2908/SysDynamiCraft/issues](https://github.com/fernandezangjesus2908/SysDynamiCraft/issues)
- **Reportar un error:** [abrir un issue de bug](https://github.com/fernandezangjesus2908/SysDynamiCraft/issues/new?template=bug_report.md)
- **Sugerir una mejora:** [abrir un issue de mejora](https://github.com/fernandezangjesus2908/SysDynamiCraft/issues/new?template=feature_request.md)

Al reportar, incluye la versión, el sistema operativo, el laboratorio y los pasos
para reproducir el problema. No publiques datos personales. El menú
**Ayuda / Comunidad** de la app abrirá estos enlaces con el contexto básico
prellenado.

## Licencia

MIT. Consulta [LICENSE](LICENSE). Las tipografías Inter y JetBrains Mono se
distribuyen bajo SIL Open Font License; sus textos están en `assets/fonts/`.
