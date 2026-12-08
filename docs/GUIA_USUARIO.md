# Guía de usuario

SysDynamiCraft es un laboratorio de escritorio para construir, analizar y
regular sistemas dinámicos. Esta guía explica la interfaz y el flujo de trabajo
típico.

## 1. Menú de inicio

Al abrir la aplicación sin argumentos aparece el menú de inicio. Hay cinco
laboratorios:

| Tarjeta | Sistema | Entrada | Salida |
|---|---|---|---|
| Circuito RLC | Red escalera R–L–C | `v_s` | `v_C` |
| Masa–resorte | Cadena de masas | `F` | `x` |
| Motor DC | Armadura + inercia | `v_a` | `ω` |
| Sistema neumático | Línea de aire R–L–C | `p_s` | `p_c` |
| Sistema hidráulico | Circuito de aceite R–L–C | `p_s` | `p_c` |

Haz clic en una tarjeta o pulsa `1`–`5`. El botón de la casa de la barra
superior (o la tecla `H`) vuelve al menú.

La barra superior organiza la aplicación en tres vistas globales:
**Sistemas dinámicos**, **Osciloscopio y control** y **Diagrama de bloques**.
Las pestañas de los cinco laboratorios aparecen dentro de la primera vista.

También puedes abrir directamente un laboratorio:

```bash
sysdynamicraft --lab rlc
sysdynamicraft --lab mas
sysdynamicraft --lab motor
sysdynamicraft --lab neumatico
sysdynamicraft --lab hidraulico
```

## 2. Construir el sistema

El panel izquierdo muestra una tarjeta **Componentes** con el elemento propio
del laboratorio. Para añadirlo:

1. Pulsa y mantén sobre la tarjeta.
2. Arrastra hasta la vista física (la tarjeta superior central).
3. Suelta cuando el lienzo se resalte.

La zona de destino muestra un mensaje y un borde del color del laboratorio. Si
el componente no corresponde al laboratorio activo, se muestra un aviso y no se
modifica el modelo.

Los botones de **Estructura** (`＋ Añadir…`, `− Quitar`) siguen disponibles como
alternativa accesible. Los límites son:

- RLC: 4 células L–C.
- Masa–resorte: 5 masas.
- Motor: 1 volante flexible.
- Neumático: 4 etapas R–L–C, 1 tobera–aleta y 1 fuelle.
- Hidráulico: 4 etapas R–L–C.

En el laboratorio neumático la paleta muestra tres tarjetas: **Etapa neumática**,
**Tobera–aleta** y **Fuelle**. La tobera y el fuelle son opcionales y se pueden
quitar con el botón `×` de su sección de parámetros.

Cada componente añade estados al modelo y actualiza la función de transferencia.
La insignia **ORDEN** del lienzo y del panel de análisis muestra el orden actual.

## 3. Excitación y parámetros

En el panel izquierdo, la sección **Excitación** permite elegir:

- **Escalón**: cambio brusco; útil para medir sobreimpulso y asentamiento.
- **Senoidal**: barrido manual de frecuencia; útil para ver la respuesta en
  régimen permanente.
- **Cuadrada** y **triangular**: excitaciones periódicas.

Ajusta amplitud, frecuencia y offset con los deslizadores. Los parámetros
físicos cambian el modelo en caliente; la simulación se reinicia para evitar
mezclar estados de modelos distintos.

### Sistemas de fluidos

Los valores se editan en unidades de ingeniería:

- `R`: resistencia al flujo, `bar·s/L`.
- `L`: inertancia, `bar·s²/L`.
- `C`: capacitancia, `L/bar`.

Los presets **Subamortiguado**, **Crítico** y **Sobreamortiguado** recalculan la
resistencia de cada etapa para obtener el amortiguamiento indicado. La fuga o
carga de salida (`R_L`) reduce la ganancia DC y permite simular un consumo
constante.

El laboratorio neumático añade dos accesorios opcionales:

- **Tobera–aleta**: restrictor fijo, resistencia de tobera y capacidad
  intermedia. Añade un estado de presión y una dinámica de primer orden.
- **Fuelle**: área efectiva, rigidez, amortiguamiento y masa móvil. Añade dos
  estados mecánicos y consume caudal de la presión de salida.

## 4. Regulación

La sección **Regulación**, común a los cinco laboratorios, permite elegir:

- **Lazo abierto**: la excitación se aplica directamente a la planta.
- **PID**: ajusta `Kp`, `Ki`, `Kd` y la constante del filtro derivativo `τ_d`.
  El anti-windup condicional evita que el integrador crezca cuando la salida se
  satura; la saturación del esfuerzo es opcional.
- **Adelanto/Atraso**: ajusta la ganancia `K`, el cero `z` y el polo `p`. El
  texto de ayuda indica la fase máxima del adelanto o la atenuación del atraso.

La referencia se expresa en unidades de salida: la excitación se multiplica por
la ganancia DC de la planta. Así, un escalón de 12 N en masa–resorte pide la
posición final que tendría el sistema sin regulador.

Las ganancias se pueden ajustar en caliente sin reiniciar la planta ni borrar la
traza. Al cambiar de modo (por ejemplo, de PID a adelanto/atraso) se reinicia
solo la memoria interna del controlador para evitar saltos derivativos.

## 5. Monitor en vivo

La tarjeta inferior de **Sistemas dinámicos** muestra el monitor pequeño, mientras
que la vista **Osciloscopio y control** ofrece las gráficas grandes. El monitor
incluye:

- Referencia (o entrada en lazo abierto) y salida en el tiempo.
- La señal auxiliar (corriente, velocidad o caudal).
- Retrato de fase de salida frente a su derivada.
- Inspección del cursor con coordenadas y valores.

Puedes pausar con `Espacio`, reiniciar con `R` y cambiar la ventana temporal.

## 6. Análisis dinámico

El panel derecho contiene siete pestañas:

- **Modelo**: TF continua, EDO, polos/ceros, forma canónica y estabilidad.
- **Bode**: magnitud, fase, frecuencia natural, ancho de banda y márgenes.
- **Polos**: mapa en el plano complejo y lista de raíces.
- **Estado**: matrices `A`, `B`, `C`, `D` y etiquetas de cada variable.
- **Discreto**: TF por Tustin, ecuación en diferencias y polos en `z`.
- **Ensayo**: respuesta al escalón con ganancia DC, sobreimpulso, tiempos de
  subida, pico y asentamiento.
- **Control**: controlador `C(s)`, lazo abierto `L(s)`, lazo cerrado `T(s)`,
  márgenes de fase/ganancia, Bode de `L(s)`, polos de `T(s)`, escalón del lazo
  cerrado y botones de exportación.

El selector de tiempo de muestreo `T_s` recalcula la discretización. Los
resultados se actualizan al cambiar cualquier parámetro.

## 7. Osciloscopio y control

Esta vista muestra dos osciloscopios grandes que avanzan a la vez:

- **Lazo abierto**: réplica espejo de la planta y la excitación activas, con el
  controlador desconectado.
- **Lazo de control**: la simulación activa con el modo de regulación elegido.

El panel izquierdo es el mismo de **Sistemas dinámicos** (sin la paleta de
arrastre). Los sliders, la estructura, los presets y la regulación son un espejo:
un cambio en cualquiera de las dos vistas se aplica a ambas. La franja superior
es una miniatura animada del sistema físico.

Controles de la vista:

- **Ventana**: 4, 8 o 16 segundos.
- **Salida**, **Entrada/referencia** y **Esfuerzo**: visibilidad de cada señal.
- **Diseño**: lado a lado o apilado.
- Cursor sobre la gráfica para leer tiempo, salida, referencia y esfuerzo.

Si el modo es **Lazo abierto**, la gráfica de control sigue mostrando la
simulación sin realimentación y aparece un aviso con el botón **Activar PID**.
Al pulsarlo se activa el PID, se reinicia la traza y la comparación empieza
limpia.

## 8. Diagrama de bloques y sensores

La vista **Diagrama de bloques** es independiente del osciloscopio. Incluye:

- Diagrama de lazo abierto con excitación, planta `P(s)` y salida.
- Diagrama de lazo cerrado con referencia, comparador, controlador `C(s)`,
  planta `P(s)`, sensor `H_s(s)` y realimentación.
- Fórmulas de `C(s)`, `L_s(s)` y `T_s(s)`.
- Indicadores de estabilidad y márgenes del lazo cerrado cuando el controlador
  está activo.

La biblioteca de **sensores genéricos** permite elegir el bloque de
realimentación. Cada sensor tiene una ganancia `K_s`, una constante de tiempo
`τ_s`, un ancho de banda orientativo y una nota didáctica. Los modelos son
`H_s(s) = 1` para el sensor ideal y `H_s(s) = K_s/(τ_s·s + 1)` para los demás.

| Sensor | Magnitud | Salida típica |
|---|---|---|
| Sensor ideal | realimentación unitaria | — |
| Sensor de tensión | tensión | V |
| Sensor Hall | corriente | V |
| Encoder incremental | posición angular | pulsos |
| Tacogenerador | velocidad angular | V |
| Potenciómetro | posición | V |
| LVDT | desplazamiento | V |
| Galga extensométrica | deformación / fuerza | mV/V |
| Termopar / RTD | temperatura | mV |
| Transductor de presión | presión | V |
| Caudalímetro | caudal | V |
| Acelerómetro | aceleración | V/g |

La biblioteca usa nombres técnicos genéricos, iconos vectoriales originales y
descripciones propias. No incluye marcas, logos, fotografías ni datasheets de
terceros. El análisis de la pestaña **Control** sigue usando realimentación
unitaria (`H_s = 1`); el sensor elegido se refleja en el diagrama y en su
fórmula.

## 9. Exportación

En la pestaña **Control**, los botones **Exportar CSV** y **Exportar Julia**
escriben en la carpeta `./exports/` del directorio de trabajo:

```text
sysdynamicraft_<laboratorio>_<epoch>.csv
sysdynamicraft_<laboratorio>_<epoch>.jl
```

El CSV incluye tiempo, referencia, salida, esfuerzo de control y señal auxiliar.
El script Julia usa `ControlSystems.jl` y `Plots.jl`: reconstruye la planta y el
controlador activos del laboratorio, imprime polos, márgenes, sobreimpulso y
tiempo de asentamiento en consola y abre un panel de tres gráficas (escalón,
lugar de las raíces y Bode con márgenes). La aplicación muestra la ruta final en
un aviso; si la carpeta no se puede crear, muestra el error.

## 10. Atajos

| Tecla | Acción |
|---|---|
| `Espacio` | Pausar / reanudar |
| `R` | Reiniciar la simulación activa |
| `1` … `5` | Cambiar de laboratorio desde cualquier vista |
| `H` | Volver al inicio |

## 11. Problemas frecuentes

**La ventana no abre en Linux.** Comprueba que hay un servidor gráfico
(`DISPLAY` o `WAYLAND_DISPLAY`) y soporte OpenGL. En equipos sin GPU puede
funcionar el renderizador por software de Mesa.

**La AppImage no arranca por FUSE.** Usa
`./SysDynamiCraft-0.5.1-x86_64.AppImage --appimage-extract-and-run`.

**Los valores de fluido no cambian.** Comprueba que el componente arrastrado
pertenece al laboratorio activo; el aviso inferior indica el motivo.

**El análisis tarda.** El cálculo se hace al cambiar el modelo, no en cada
fotograma. En modelos de orden alto el coste sigue siendo pequeño, pero el
redibujado del Bode puede notarse en equipos muy modestos.
