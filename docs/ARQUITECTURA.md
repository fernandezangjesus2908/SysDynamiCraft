# Arquitectura

SysDynamincsCraft es una aplicación nativa de escritorio escrita en Rust con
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
                    ├─ analysis    TF, polos, Bode, Tustin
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
análisis, el temporizador de simulación y los avisos (*toasts*).

El bucle `eframe::App::update`:

1. Calcula el tiempo real transcurrido.
2. Si el menú de inicio está activo, lo dibuja y termina el fotograma.
3. Procesa atajos (`Espacio`, `R`, `1`–`5`, `H`).
4. Dibuja barra superior, panel izquierdo, panel derecho y zona central.
5. Avanza el sistema activo con pasos fijos de simulación.
6. Procesa el *payload* de arrastre soltado sobre el lienzo.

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
  presets y tarjeta de componentes arrastrables.
- `dragdrop.rs`: enum `DraggedComponent`, validación por laboratorio y tarjeta
  `dnd_drag_source`.
- `animation.rs`: dibujo vectorial del sistema activo. Cada laboratorio tiene su
  propia representación; los fluidos comparten `draw_fluid`.
- `plotting.rs`: monitor temporal, retrato de fase, Bode y mapas.
- `analysis_panel.rs`: pestañas del panel derecho.

## Flujo de datos

```text
parámetros UI ──► state_space() ──► CachedAnalysis ──► TF / polos / Bode
       │                                   │
       └──────────► SimCore (RK4) ◄────────┘
                         │
                    Trace (t, u, y, aux)
                         │
                  plotting / animation
```

Los parámetros se guardan en SI dentro de los modelos. La interfaz convierte a
unidades de ingeniería solo en los controles y las etiquetas.

## Arrastrar y soltar

1. `component_palette` crea un `dnd_drag_source` con un `DraggedComponent`.
2. `draw_animation_card` registra la zona del lienzo con `ui.interact` y
   detecta `dnd_hover_payload` para resaltar el destino.
3. Al soltar, `Response::dnd_release_payload` devuelve el componente.
4. `SysDynamicsApp::apply_drop` valida que el componente corresponda al
   laboratorio activo, aplica el cambio y muestra un aviso.

Los botones de estructura llaman a los mismos métodos (`add_stage`, `add_mass`,
`attach_load`), de modo que ambas vías mantienen el mismo comportamiento y
límites.

## Simulación y análisis

- La integración es RK4 a 6 kHz.
- El muestreo de la traza es de 240 Hz.
- La traza conserva una ventana de 40 s.
- El análisis se recalcula cuando cambia la clave del modelo, no en cada
  fotograma.
- Los modelos son lineales e invariantes en el tiempo; por eso la TF y el
  espacio de estados son equivalentes.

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
