# SysDynamincsCraft

**Laboratorio interactivo de sistemas dinámicos de segundo orden y de orden superior.**

[![CI](https://github.com/fernandezangjesus2908/SysDynamincsCraft/actions/workflows/ci.yml/badge.svg)](https://github.com/fernandezangjesus2908/SysDynamincsCraft/actions/workflows/ci.yml)
[![Release](https://github.com/fernandezangjesus2908/SysDynamincsCraft/actions/workflows/release.yml/badge.svg)](https://github.com/fernandezangjesus2908/SysDynamincsCraft/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-4de1bf.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-f74c00.svg)](https://www.rust-lang.org/)
[![Julia](https://img.shields.io/badge/Julia-validaci%C3%B3n-9558b2.svg)](julia/)

SysDynamincsCraft es una aplicación nativa de escritorio para construir, simular y
analizar sistemas físicos. La interfaz está escrita en **Rust** con `eframe`/`egui`;
la carpeta `julia/` contiene una implementación de referencia y un conjunto de
validaciones numéricas de los mismos modelos.

No usa webview, no necesita conexión a internet y no requiere Julia ni Rust para
ejecutarse desde una AppImage o un EXE ya compilados.

<img width="1280" height="760" alt="image" src="https://github.com/user-attachments/assets/e5df0185-061f-4235-a869-5a4628ada04f" />

## Laboratorios

| Laboratorio | Modelo | Orden base | Entrada / salida | Componente arrastrable |
|---|---|---:|---|---|
| Circuito RLC | Red escalera R–L–C | 2 | `v_s(t)` / `v_C(t)` | Célula L–C |
| Masa–resorte | Cadena de masas, resortes y amortiguadores | 2 | `F(t)` / `x(t)` | Masa acoplada |
| Motor DC | Armadura + inercia (+ volante flexible) | 2 (5 con volante) | `v_a(t)` / `ω(t)` | Volante flexible |
| Sistema neumático | Línea de aire con resistencia, inertancia y acumulador | 2 | `p_s(t)` / `p_c(t)` | Etapa neumática R–L–C |
| Sistema hidráulico | Válvula, columna de aceite y acumulador | 2 | `p_s(t)` / `p_c(t)` | Etapa hidráulica R–L–C |

Cada etapa adicional añade dos estados (o tres en el caso del volante del motor) y
actualiza automáticamente la función de transferencia, los polos, el Bode, la
discretización y la respuesta temporal.

## Características

- **Menú de inicio** para elegir el tipo de sistema antes de entrar al laboratorio.
- **Añadir componentes arrastrando** desde el panel izquierdo hasta el lienzo
  físico. Los botones de estructura se conservan como alternativa accesible.
- **Simulación en tiempo real** con Runge–Kutta de cuarto orden a 6 kHz.
- **Análisis dinámico completo**: función de transferencia continua, EDO,
  polos/ceros, mapa de polos, espacio de estados, Bode, márgenes, discretización
  por Tustin, respuesta al escalón e índices de desempeño.
- **Animaciones físicas vectoriales** de circuitos, masas, motores y fluidos.
- **Monitor temporal** y retrato de fase con inspección del cursor.
- **Tema oscuro** y tipografías Inter/JetBrains Mono incluidas en el binario.
- **AppImage** portable para Linux y **EXE** para Windows.
- **Validación Julia** independiente de los modelos.

## Inicio rápido

### AppImage (Linux)

```bash
chmod +x SysDynamincsCraft-0.2.0-x86_64.AppImage
./SysDynamincsCraft-0.2.0-x86_64.AppImage
```

También se puede extraer sin FUSE:

```bash
./SysDynamincsCraft-0.2.0-x86_64.AppImage --appimage-extract-and-run
```

### Windows

Descarga `SysDynamincsCraft-0.2.0-windows-x86_64.exe` desde la sección de
releases y ejecútalo. Es un binario único; no requiere instalar Rust ni Visual
Studio.

### Desde el código fuente

```bash
git clone https://github.com/fernandezangjesus2908/SysDynamincsCraft.git
cd SysDynamincsCraft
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
4. Usa **Monitor en vivo** para la respuesta temporal y **Análisis dinámico** para
   la función de transferencia, Bode, polos, espacio de estados y discretización.
5. Vuelve al inicio con el botón de la casa o la tecla `H`.

### Atajos

| Tecla | Acción |
|---|---|
| `Espacio` | Pausar / reanudar |
| `R` | Reiniciar la simulación activa |
| `1` … `5` | Abrir RLC, masa–resorte, motor, neumático o hidráulico |
| `H` | Volver al menú de inicio |

### Línea de comandos

```bash
sysdynamincs-craft                     # menú de inicio
sysdynamincs-craft --lab rlc           # abrir directamente un laboratorio
sysdynamincs-craft --lab mas
sysdynamincs-craft --lab motor
sysdynamincs-craft --lab neumatico
sysdynamincs-craft --lab hidraulico
sysdynamincs-craft --check             # verificar todos los modelos
sysdynamincs-craft --version
sysdynamincs-craft --help
```

## Análisis incluido

- Función de transferencia `H(s) = C(sI−A)⁻¹B + D`.
- Polos y ceros con Durand–Kerner y pulido de Newton.
- Forma canónica de segundo orden (`ωₙ`, `ζ`, ganancia).
- Respuesta al escalón, sobreimpulso, tiempo de pico, subida y asentamiento.
- Diagrama de Bode, ancho de banda y márgenes de fase/ganancia.
- Discretización por Tustin y polos/ceros en `z`.
- Ecuaciones de estado y etiquetas de cada variable.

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

La implementación completa, unidades internas y supuestos están en
[docs/MODELOS.md](docs/MODELOS.md).

## Estructura del proyecto

```text
src/
  main.rs              CLI y arranque de la ventana
  app.rs               menú, paneles, simulación y drag & drop
  analysis.rs          TF, polos, Bode, Tustin y métricas
  math.rs              complejos, polinomios, matrices, RK4
  theme.rs             tema visual y tipografías
  systems/
    mod.rs             laboratorios, excitación, trazas y simulación
    rlc.rs             red escalera R–L–C
    mas.rs             cadena masa–resorte
    motor.rs           motor DC y volante flexible
    fluid.rs           sistemas neumático e hidráulico
  ui/
    animation.rs       animaciones físicas
    controls.rs        panel de parámetros y componentes
    dragdrop.rs        tarjetas arrastrables
    analysis_panel.rs  panel de análisis
    plotting.rs        gráficas vectoriales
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
cargo test
cargo run -- --check
julia --project=julia julia/validacion.jl   # opcional, requiere Julia
```

La validación Julia no forma parte del binario: es una segunda implementación
independiente para comprobar ganancias DC, estabilidad y frecuencias naturales.

## Licencia

MIT. Consulta [LICENSE](LICENSE). Las tipografías Inter y JetBrains Mono se
distribuyen bajo SIL Open Font License; sus textos están en `assets/fonts/`.
