# Guía de usuario

SysDynamincsCraft es un laboratorio de escritorio para construir y analizar
sistemas dinámicos. Esta guía explica la interfaz y el flujo de trabajo típico.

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

También puedes abrir directamente un laboratorio:

```bash
sysdynamincs-craft --lab rlc
sysdynamincs-craft --lab mas
sysdynamincs-craft --lab motor
sysdynamincs-craft --lab neumatico
sysdynamincs-craft --lab hidraulico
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
- Neumático e hidráulico: 4 etapas R–L–C.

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

## 4. Monitor en vivo

La tarjeta inferior muestra:

- Entrada y salida en el tiempo.
- La señal auxiliar (corriente, velocidad o caudal).
- Retrato de fase de salida frente a su derivada.
- Inspección del cursor con coordenadas y valores.

Puedes pausar con `Espacio`, reiniciar con `R` y cambiar la ventana temporal.

## 5. Análisis dinámico

El panel derecho contiene pestañas con:

- **TF continua** y **TF discreta** (Tustin) con coeficientes.
- **EDO** en forma de ecuaciones de estado.
- **Polos y ceros** y mapa de polos en el plano complejo.
- **Espacio de estados** `A`, `B`, `C`, `D` y etiquetas de estado.
- **Bode** con magnitud, fase, frecuencia natural, ancho de banda y márgenes.
- **Escalón** con métricas: ganancia DC, sobreimpulso, tiempos de subida, pico
  y asentamiento.
- **Estabilidad** y forma canónica de segundo orden.

El selector de tiempo de muestreo `T_s` recalcula la discretización. Los
resultados se actualizan al cambiar cualquier parámetro.

## 6. Atajos

| Tecla | Acción |
|---|---|
| `Espacio` | Pausar / reanudar |
| `R` | Reiniciar la simulación activa |
| `1` … `5` | Abrir un laboratorio |
| `H` | Volver al inicio |

## 7. Problemas frecuentes

**La ventana no abre en Linux.** Comprueba que hay un servidor gráfico
(`DISPLAY` o `WAYLAND_DISPLAY`) y soporte OpenGL. En equipos sin GPU puede
funcionar el renderizador por software de Mesa.

**La AppImage no arranca por FUSE.** Usa
`./SysDynamincsCraft-0.2.0-x86_64.AppImage --appimage-extract-and-run`.

**Los valores de fluido no cambian.** Comprueba que el componente arrastrado
pertenece al laboratorio activo; el aviso inferior indica el motivo.

**El análisis tarda.** El cálculo se hace al cambiar el modelo, no en cada
fotograma. En modelos de orden alto el coste sigue siendo pequeño, pero el
redibujado del Bode puede notarse en equipos muy modestos.
