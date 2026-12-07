# Arquitectura

SysDynamiCraft es una aplicación nativa de escritorio escrita en Rust con
`eframe`/`egui` y renderizado OpenGL (`glow`). No hay webview ni servidor: la
interfaz, la simulación y el análisis viven en el mismo proceso.

## Capas

```text
main.rs
  ├─ CLI (--lab, --check, --version, --help)
  └─ eframe::run_native
        └─ app::SysDynamicsApp
              ├─ estado de los cinco laboratorios
              ├─ menú de inicio
              ├─ paneles egui
              └─ bucle de simulación / repintado
                    ├─ systems/*   modelos físicos
                    ├─ control     PID, adelanto/atraso y lazo cerrado
                    ├─ analysis    TF, polos, Bode, Tustin
                    ├─ export      CSV y script Julia
                    └─ ui/*        controles, animación, gráficas
```

### `src/main.rs`

Analiza los argumentos, arranca la ventana y ejecuta `--check`. El modo
`--check` no crea ventana: construye los cinco sistemas, comprueba estabilidad,
ganancia DC, orden y coherencia de la función de transferencia, y termina con
código de salida distinto de cero si algo falla.

### `src/app.rs`

Contiene `SysDynamicsApp`, que posee una instancia de cada sistema. Mantiene el
laboratorio activo, el estado de reproducción, la ventana temporal, la vista de
análisis, el temporizador de simulación, la caché del lazo cerrado y los avisos
(*toasts*).

El bucle `eframe::App::update`:

1. Calcula el tiempo real transcurrido.
2. Si el menú de inicio está activo, lo dibuja y termina el fotograma.
3. Procesa atajos (`Espacio`, `R`, `1`–`5`, `H`).
4. Dibuja la barra superior y el panel izquierdo.
5. Refresca el análisis de la planta y recalcula el lazo cerrado solo si cambió
   la planta, el controlador o `T_s` (`ensure_control_cache`).
6. Avanza el sistema activo con pasos fijos de simulación.
7. Dibuja el panel derecho, ejecuta las acciones de exportación
   (`perform_export`) y dibuja la zona central, donde se procesa el *payload* de
   arrastre soltado sobre el lienzo.

El avance usa un acumulador: el tiempo de pared se divide en pasos de
`SIM_STEP = 1/6000 s` y nunca se integra más de un límite por fotograma para
evitar saltos tras una pausa o un arrastre de ventana.

### `src/systems/`

Cada sistema expone una interfaz común:

- `new()`: construye el modelo por defecto.
- `order()`: número de estados.
- `state_space()`: matrices `A`, `B`, `C`, `D`.
- `refresh(ts, reset)`: recalcula el análisis cacheado si cambió la clave del
  modelo y reinicia la simulación cuando corresponde.
- `advance(h)`: integra un paso y muestrea la traza.
- `reset()`: vuelve al estado inicial.
- `output()` y `aux()`: señales de salida y auxiliar para la interfaz.

`CachedAnalysis` evita recalcular la TF y el Bode en cada fotograma. La clave se
construye con un `DefaultHasher` a partir de todos los parámetros que afectan al
modelo, incluido el tiempo de muestreo.

`SimCore` guarda el estado integrado, el controlador activo y la última acción
de control. En lazo cerrado, `integrate` recibe la referencia escalada por la
ganancia DC de la planta, evalúa el controlador a 6 kHz y aplica su esfuerzo a
la entrada de la planta. La traza conserva `t`, referencia, salida, esfuerzo y
señal auxiliar.

### `src/control.rs`

Define `ControlMode` (lazo abierto, PID y adelanto/atraso), `ControlConfig` y
`ControllerState`. La función de transferencia del controlador se usa tanto para
la simulación como para el análisis:

- PID: `C(s) = Kp + Ki/s + Kd·s/(τ_d·s + 1)`.
- Adelanto/atraso: `C(s) = K·(s+z)/(s+p)`.

`ClosedLoopAnalysis::build` construye `L(s) = C(s)·P(s)`, `T(s) = L/(1+L)`,
calcula los márgenes, el Bode de lazo abierto y reutiliza `Analysis` para los
polos, la estabilidad y el escalón del lazo cerrado. La discretización del
compensador usa retenedor de orden cero; el PID usa un filtro exponencial exacto
para la derivada y anti-windup condicional.

### `src/export.rs`

Genera la traza CSV y un script de análisis Julia. Ambos se escriben en
`./exports/` con un nombre que incluye el laboratorio y una marca temporal en
segundos. El script Julia usa `ControlSystems.jl` y `Plots.jl`: reconstruye la
planta y el controlador del laboratorio, calcula polos, márgenes y `stepinfo`,
imprime el informe en consola y abre un panel con escalón, lugar de las raíces y
Bode. La escritura se hace fuera del bucle de dibujo: el panel devuelve una
acción y `app` ejecuta la E/S.

### `src/analysis.rs` y `src/math.rs`

`analysis.rs` implementa:

- TF continua mediante Faddeev–LeVerrier.
- Polos y ceros con Durand–Kerner y refinamiento de Newton.
- Forma canónica de segundo orden.
- Respuesta al escalón y métricas.
- Bode, ancho de banda y márgenes.
- Discretización por Tustin.

`math.rs` contiene números complejos, polinomios, matrices pequeñas, RK4 y
utilidades de formato. No depende de bibliotecas externas.

### `src/ui/`

- `controls.rs`: panel izquierdo. Excitación, estructura, parámetros físicos,
  presets, editor de regulación y tarjetas de componentes arrastrables. El
  editor de control se comparte entre los cinco laboratorios; los accesorios
  neumáticos tienen controles propios.
- `dragdrop.rs`: enum `DraggedComponent`, validación por laboratorio y tarjeta
  `dnd_drag_source`. `pneumatic_palette` ofrece etapa, tobera–aleta y fuelle.
- `animation.rs`: dibujo vectorial del sistema activo. Cada laboratorio tiene su
  propia representación; los fluidos comparten `draw_fluid`, que dibuja la
  tobera–aleta y el fuelle cuando están instalados.
- `plotting.rs`: monitor temporal, retrato de fase, Bode y mapas.
- `analysis_panel.rs`: siete pestañas del panel derecho, incluida **Control**,
  y los botones que generan las acciones de exportación.

## Flujo de datos

```text
parámetros UI ──► state_space() ──► CachedAnalysis ──► TF / polos / Bode
       │                                   │
       ├──► ControlConfig ──► ClosedLoopAnalysis ──► C(s), L(s), T(s), márgenes
       │                                   │
       └──────────► SimCore (RK4 + controlador) ◄──┘
                         │
              Trace (t, referencia, salida, esfuerzo, aux)
                         │
             plotting / animation / export CSV y Julia
```

Los parámetros se guardan en SI dentro de los modelos. La interfaz convierte a
unidades de ingeniería solo en los controles y las etiquetas.

## Arrastrar y soltar

1. `component_palette` (o `pneumatic_palette`) crea un `dnd_drag_source` con un
   `DraggedComponent`.
2. `draw_animation_card` registra la zona del lienzo con `ui.interact` y
   detecta `dnd_hover_payload` para resaltar el destino.
3. Al soltar, `Response::dnd_release_payload` devuelve el componente.
4. `SysDynamicsApp::apply_drop` valida que el componente corresponda al
   laboratorio activo, aplica el cambio y muestra un aviso.

Los botones de estructura llaman a los mismos métodos (`add_stage`, `add_mass`,
`attach_load`, `add_nozzle_flapper`, `add_bellows`), de modo que ambas vías
mantienen el mismo comportamiento y límites.

## Simulación y análisis

- La integración es RK4 a 6 kHz.
- El controlador se evalúa en cada paso de integración, antes de aplicar la
  entrada a la planta.
- El muestreo de la traza es de 240 Hz.
- La traza conserva una ventana de 40 s.
- El análisis de la planta se recalcula cuando cambia la clave del modelo; el
  del lazo cerrado, cuando cambia la planta, el controlador o `T_s`.
- Las ganancias del controlador no forman parte de la clave del modelo: se
  pueden ajustar en caliente sin reiniciar la planta. Cambiar de modo reinicia
  solo la memoria interna del controlador.
- Los modelos son lineales e invariantes en el tiempo; por eso la TF y el
  espacio de estados son equivalentes.
- La exportación se ejecuta en el hilo de la interfaz, pero solo al pulsar un
  botón; los archivos son pequeños y no bloquean la simulación de forma
  perceptible.

## Empaquetado

- **Linux**: `packaging/appimage/build.sh` construye en modo release, crea un
  AppDir con binario, `.desktop`, icono y AppRun, y genera la AppImage con
  `appimagetool`.
- **Windows**: `scripts/build-windows.sh` usa `cargo-xwin` con el objetivo
  `x86_64-pc-windows-msvc` y copia el `.exe` a `dist/`.
- **CI**: `.github/workflows/ci.yml` compila y prueba en Linux; el flujo de
  release genera ambos artefactos y los publica.

## Decisiones de diseño

- **Sin dependencias de análisis externas**: el proyecto implementa su propio
  álgebra para mantener el binario pequeño y el arranque rápido.
- **Un solo binario**: las fuentes se incrustan con `include_bytes!`, por lo que
  la AppImage y el EXE no necesitan archivos auxiliares.
- **Modelos lineales**: permiten TF exacta y comparación directa con la
  simulación temporal; las no linealidades quedan fuera del alcance de esta
  versión.
- **Julia opcional**: sirve como segunda implementación para validar, no como
  dependencia de ejecución.
- **Exportación sin diálogo nativo**: se escribe en `./exports/` para mantener
  el binario pequeño y evitar dependencias de escritorio adicionales.
- **Control desacoplado de la planta**: el controlador solo ve la referencia y
  la salida, de modo que los cinco laboratorios comparten el mismo código.
