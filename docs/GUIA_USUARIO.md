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

La tarjeta inferior muestra:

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

## 7. Exportación

En la pestaña **Control**, los botones **Exportar CSV** y **Exportar Julia**
escriben en la carpeta `./exports/` del directorio de trabajo:

```text
sysdynamicraft_<laboratorio>_<epoch>.csv
sysdynamicraft_<laboratorio>_<epoch>.jl
```

El CSV incluye tiempo, referencia, salida, esfuerzo de control y señal auxiliar.
El script Julia contiene las matrices del modelo, la excitación, el controlador
y una simulación RK4 que genera su propio CSV. La aplicación muestra la ruta
final en un aviso; si la carpeta no se puede crear, muestra el error.

## 8. Atajos

| Tecla | Acción |
|---|---|
| `Espacio` | Pausar / reanudar |
| `R` | Reiniciar la simulación activa |
| `1` … `5` | Abrir un laboratorio |
| `H` | Volver al inicio |

## 9. Problemas frecuentes

**La ventana no abre en Linux.** Comprueba que hay un servidor gráfico
(`DISPLAY` o `WAYLAND_DISPLAY`) y soporte OpenGL. En equipos sin GPU puede
funcionar el renderizador por software de Mesa.

**La AppImage no arranca por FUSE.** Usa
`./SysDynamiCraft-0.3.0-x86_64.AppImage --appimage-extract-and-run`.

**Los valores de fluido no cambian.** Comprueba que el componente arrastrado
pertenece al laboratorio activo; el aviso inferior indica el motivo.

**El análisis tarda.** El cálculo se hace al cambiar el modelo, no en cada
fotograma. En modelos de orden alto el coste sigue siendo pequeño, pero el
redibujado del Bode puede notarse en equipos muy modestos.
