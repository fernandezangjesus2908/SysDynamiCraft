# SysDynamiCraft

**Laboratorio interactivo de sistemas dinámicos, análisis y control.**

[![CI](https://github.com/fernandezangjesus2908/SysDynamiCraft/actions/workflows/ci.yml/badge.svg)](https://github.com/fernandezangjesus2908/SysDynamiCraft/actions/workflows/ci.yml)
[![Release](https://github.com/fernandezangjesus2908/SysDynamiCraft/actions/workflows/release.yml/badge.svg)](https://github.com/fernandezangjesus2908/SysDynamiCraft/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-4de1bf.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-f74c00.svg)](https://www.rust-lang.org/)
[![Julia](https://img.shields.io/badge/Julia-validaci%C3%B3n-9558b2.svg)](julia/)

SysDynamiCraft es una aplicación nativa de escritorio para construir, simular,
analizar y regular sistemas físicos. La interfaz está escrita en **Rust** con
`eframe`/`egui`; la carpeta `julia/` contiene una implementación de referencia y
un conjunto de validaciones numéricas de los mismos modelos.

No usa webview, no necesita conexión a internet y no requiere Julia ni Rust para
ejecutarse desde una AppImage o un EXE ya compilados.

<img width="1280" height="760" alt="image" src="https://github.com/user-attachments/assets/e5df0185-061f-4235-a869-5a4628ada04f" />

## Laboratorios

| Laboratorio | Modelo | Orden base | Entrada / salida | Componente arrastrable |
|---|---|---:|---|---|
| Circuito RLC | Red escalera R–L–C | 2 | `v_s(t)` / `v_C(t)` | Célula L–C |
| Masa–resorte | Cadena de masas, resortes y amortiguadores | 2 | `F(t)` / `x(t)` | Masa acoplada |
| Motor DC | Armadura + inercia (+ volante flexible) | 2 (5 con volante) | `v_a(t)` / `ω(t)` | Volante flexible |
| Sistema neumático | Línea de aire R–L–C con tobera–aleta y fuelle opcionales | 2 (5 con ambos) | `p_s(t)` / `p_c(t)` | Etapa, tobera–aleta o fuelle |
| Sistema hidráulico | Válvula, columna de aceite y acumulador | 2 | `p_s(t)` / `p_c(t)` | Etapa hidráulica R–L–C |

Cada etapa adicional añade dos estados (o tres en el caso del volante del motor) y
actualiza automáticamente la función de transferencia, los polos, el Bode, la
discretización y la respuesta temporal. El laboratorio neumático admite además
una tobera–aleta (un estado) y un fuelle (dos estados) como accesorios opcionales.

## Vistas globales

La barra superior organiza la aplicación en tres vistas independientes:

| Vista | Contenido |
|---|---|
| **Sistemas dinámicos** | Los cinco laboratorios, la vista física, los controles, el monitor y el análisis dinámico. |
| **Osciloscopio y control** | Dos osciloscopios grandes (lazo abierto y lazo de control) ejecutándose a la vez, miniatura animada del sistema y los mismos controles de la vista de sistemas. |
| **Diagrama de bloques** | Diagramas vectoriales de lazo abierto y cerrado, fórmulas `C(s)`, `P(s)`, `L(s)` y `T(s)`, biblioteca de sensores genéricos y biblioteca de bloques dinámicos. |

En ventanas estrechas (menos de 980 px) la aplicación cambia a una interfaz
móvil con navegación por paneles, una columna en retrato y dos columnas en
apaisado; la configuración y la simulación son exactamente las mismas.

La configuración es un espejo: cambiar un parámetro, la excitación o la
regulación en **Sistemas dinámicos** actualiza **Osciloscopio y control**, y
viceversa. Las pestañas de los cinco laboratorios solo aparecen dentro de
**Sistemas dinámicos**; los atajos `1`–`5` siguen cambiando el sistema activo
desde cualquier vista.

En ventanas menores de 1100 px de ancho o 620 px de alto, la aplicación cambia a
una **interfaz móvil** propia: navegación por paneles, una columna en retrato y
dos columnas para la física/scope en apaisado. La simulación, el historial, los
controles y el análisis son los mismos; solo cambia la composición.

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
- **Sensores genéricos** con nombres de ingeniería, iconos vectoriales propios y
  modelos `H_s(s) = K/(τs+1)`; sin marcas, logos ni datasheets.
- **Tema oscuro** y tipografías Inter/JetBrains Mono incluidas en el binario.
- **AppImage** portable para Linux y **EXE** para Windows.
- **Validación Julia** independiente de los modelos.

## Inicio rápido

### AppImage (Linux)

```bash
chmod +x SysDynamiCraft-0.4.2-x86_64.AppImage
./SysDynamiCraft-0.4.2-x86_64.AppImage
```

También se puede extraer sin FUSE:

```bash
./SysDynamiCraft-0.4.2-x86_64.AppImage --appimage-extract-and-run
```

### Windows

Descarga `SysDynamiCraft-0.4.2-windows-x86_64.exe` desde la sección de
releases y ejecútalo. Es un binario único; no requiere instalar Rust ni Visual
Studio.

### Desde el código fuente

```bash
git clone https://github.com/fernandezangjesus2908/SysDynamiCraft.git
cd SysDynamiCraft
cargo run --release
```

Requisitos en Linux: Rust estable, `pkg-config`, cabeceras de X11/Wayland,
`libxkbcommon` y una GPU/controlador OpenGL. En Windows: Rust estable y el
toolchain MSVC. Consulta [docs/COMPILACION.md](docs/COMPILACION.md).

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
packaging/             AppImage, escritorio y Windows
scripts/               compilación y validación
```

## Documentación

- [Guía de usuario](docs/GUIA_USUARIO.md)
- [Arquitectura](docs/ARQUITECTURA.md)
- [Modelos matemáticos](docs/MODELOS.md)
- [Compilación y empaquetado](docs/COMPILACION.md)
- [Validación Julia](julia/README.md)
- [Contribuir](CONTRIBUTING.md)
- [Cambios](CHANGELOG.md)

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

## Licencia

MIT. Consulta [LICENSE](LICENSE). Las tipografías Inter y JetBrains Mono se
distribuyen bajo SIL Open Font License; sus textos están en `assets/fonts/`.
