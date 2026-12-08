# Registro de cambios

Todas las versiones relevantes de SysDynamiCraft se documentan aquí. El
formato sigue, de forma pragmática, [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/)
y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [0.5.1] — 2026-12-07

### Añadido
- Vista móvil con panel único de **Control y scope** y navegación de 4 paneles.
- Márgenes y ancho máximo de tarjeta en móvil.
- Historial con entrada numérica de segundos exactos.
- Paneo horizontal del scope sin activar el historial y botón «Volver a vivo».
- Selector **Mover / Desplazar** para arrastrar bloques con el dedo.
- Botón de calibración de zoom en escritorio.
- Menú **Ayuda / Comunidad** con enlaces al repositorio, issues y formularios.
- Plantillas de issue para errores y sugerencias.

### Cambiado
- README actualizado con la 0.5.1 y la sección «Comunidad y soporte».
- Versión 0.5.1.

### Nota
- El generador Julia ODE/Taylor del péndulo sigue pendiente; CSV y el resto de la app funcionan.

## [0.5.0] — 2026-12-07

### Añadido

- **Laboratorio de péndulo (simple e invertido)**: dinámica no lineal integrada
  con RK4, comparación con una linealización por serie de Taylor (orden
  `1`/`3`/`5`/`7`), selector de modo, deslizadores de parámetros, perturbaciones
  (impulso, escalón y seno) y control PID/adelanto–retraso sobre el ángulo. El
  osciloscopio muestra la respuesta no lineal y la de Taylor.
- **Exportación CSV** del péndulo (ángulo, velocidad y posición del carro) y
  **exportación Julia** (por ahora sobre la linealización de primer orden).
- **Idiomas nuevos**: finés, chino simplificado, alemán y coreano.
- **Fuentes CJK** (Noto Sans SC/KR) para el chino y el coreano.

### Nota

- La exportación Julia del péndulo aún usa la función de transferencia
  linealizada; queda pendiente un generador específico con ODE/Taylor.

## [0.4.2] — 2026-12-06

### Añadido

- **Biblioteca dinámica en el diagrama de bloques**: se pueden añadir sumas,
  ganancias, integradores, derivadores y bloques de registro pulsando la
  biblioteca o arrastrándolos al lienzo. Cada bloque se coloca, se conecta por
  sus puertos y se elimina con su botón `×`; los cables se recalculan solos.
- **Viaje en el tiempo del osciloscopio**: con la simulación en pausa se elige
  un instante del historial y queda exactamente en el centro de la gráfica como
  presente, con el pasado a la izquierda y el futuro a la derecha. La marca
  `AHORA` y la barra de revisión muestran el segundo seleccionado.
- **Interfaz móvil propia** para ventanas estrechas y pantallas de teléfono:
  navegación por paneles (Física, Control, Scope, Análisis, Bloques), una sola
  columna en retrato y dos columnas para la física y los osciloscopios en
  apaisado. Mantiene el tema, los colores y los controles compartidos.
- La tarjeta del sistema en miniatura se dibuja como una caja compacta y
  centrada, con la escena a escala en lugar de una franja estirada.

### Cambiado

- **Exportación Julia** reescrita con `ControlSystems.jl` y `Plots.jl`, siguiendo
  el formato del laboratorio: tema claro azul/rojo/gris, informe de polos,
  márgenes, sobreimpulso y asentamiento en consola, y panel de escalón, lugar de
  las raíces y Bode. Se adapta a la planta y al controlador reales de cada
  laboratorio. La exportación CSV se mantiene sin cambios.
- Los osciloscopios ganan altura en **Sistemas dinámicos** y en **Osciloscopio y
  control**; la simulación y las gráficas dejan de aplastarse al redimensionar.
- Los cables del diagrama son más gruesos, sólidos y ortogonales, con conexiones
  limpias en los puertos. Se eliminó el signo `+` del comparador y se conserva
  solo el `−` de la realimentación.
- Los mini osciloscopios del diagrama tienen altura y proporción propias.

### Corregido

- Las secciones se comportan como microventanas flexibles: conservan tamaños
  mínimos y desplazamiento vertical en lugar de comprimirse hasta desaparecer.
- El menú de inicio pasa a una sola columna en pantallas estrechas.

## [0.4.1] — 2026-12-06

### Añadido

- **Selector de idioma** español, inglés, portugués y japonés en la barra
  superior y en el menú de inicio. El español sigue siendo el idioma de origen
  y las cadenas sin traducir caen de vuelta a él. Se incorpora la fuente
  M PLUS 1p (OFL) para cubrir kana y kanji.
- **Diagrama de bloques interactivo**: los bloques se pueden arrastrar, los
  puertos de salida se conectan a los de entrada arrastrando, y cada cable se
  puede borrar con su botón central.
- **Animación del diagrama**: puntos de señal recorriendo los cables, formas
  de onda desplazándose en la fuente, barras en el controlador, traza en la
  planta y dos mini osciloscopios con canal alfa (salida de planta antes de la
  realimentación y salida del sensor, este último solo si el sensor está
  conectado).
- **Edición de P(s)** en el diagrama de bloques: numerador y denominador en
  potencias descendentes de `s`, con recálculo del lazo cerrado y opción de
  restablecer la planta original.
- Paneles laterales de controles y análisis **redimensionables**.

### Cambiado

- En **Osciloscopio y control** la miniatura del sistema ocupa menos altura y
  los dos osciloscopios ganan el espacio restante.
- Estética de los bloques del diagrama: sombra, acento de color, glifo,
  puertos visibles y conexiones ortogonales.
- Las pestañas de laboratorio son más compactas para que no se recorten en
  ventanas estrechas.

### Corregido

- El aviso de cambio de modelo ya no se superpone a la fila de pestañas de
  laboratorio: aparece en la parte inferior de la ventana.

## [0.4.0] — 2026-12-06

### Añadido

- **Tres vistas globales** en la barra superior: **Sistemas dinámicos**,
  **Osciloscopio y control** y **Diagrama de bloques**. Las pestañas de los
  cinco laboratorios se mantienen dentro de la primera vista.
- **Osciloscopio doble** con lazo abierto y lazo de control ejecutándose a la
  vez, con ejes temporales alineados, ventana de 4/8/16 s, lectura de cursor y
  esfuerzo de control en un eje independiente.
- **Réplica espejo de lazo abierto**: clona la planta y la excitación activas,
  desconecta el controlador y se reinicia automáticamente cuando cambia el
  modelo o se pulsa reiniciar.
- **Miniatura animada** del sistema activo en la vista del osciloscopio.
- **Controles espejo**: los sliders, la estructura, los presets y la regulación
  del osciloscopio editan la misma configuración que **Sistemas dinámicos**.
- Aviso y botón **Activar PID** cuando el lazo de control está en modo
  **Lazo abierto**; el osciloscopio sigue mostrando fielmente la simulación sin
  realimentación.
- **Diagrama de bloques original** con lazo abierto, lazo cerrado, comparador,
  controlador `C(s)`, planta `P(s)`, lazo `L(s)`, sensibilidad complementaria
  `T(s)` y bloque de sensor `H_s(s)`, dibujado con formas vectoriales de egui.
- **Biblioteca de 12 sensores genéricos** (ideal, tensión, Hall, encoder,
  tacogenerador, potenciómetro, LVDT, galga extensométrica, termopar/RTD,
  presión, caudal y acelerómetro), con ganancia, constante de tiempo, ancho de
  banda y notas didácticas propias.
- Iconos vectoriales originales para los sensores, sin logos, fotografías,
  datasheets ni recursos de terceros.
- Pruebas unitarias de la biblioteca de sensores y documentación de las nuevas
  vistas.

### Cambiado

- La barra superior separa la navegación global de las pestañas de
  laboratorio; los atajos `1`–`5` siguen cambiando de sistema desde cualquier
  vista.
- La interfaz se adapta a ventanas de 1040×600: la cabecera del monitor y la
  telemetría de las animaciones pasan a dos filas y el osciloscopio grande
  mantiene el diseño lado a lado por encima de 780 px de ancho útil.
- Los ejes del osciloscopio grande usan etiquetas compactas para no saturar
  las gráficas cuando el rango es pequeño.
- El monitor pequeño de **Sistemas dinámicos** se conserva, mientras que la
  vista **Osciloscopio y control** usa gráficas grandes con la misma
  configuración compartida.
- El análisis del lazo cerrado se reutiliza en la vista de diagrama de bloques
  para mostrar estabilidad y márgenes.

## [0.3.0] — 2026-12-05

### Añadido

- **Regulación PID** con ganancias `Kp`, `Ki`, `Kd`, filtro derivativo,
  anti-windup condicional y saturación opcional del esfuerzo de control.
- **Compensadores de adelanto y atraso** `C(s) = K·(s+z)/(s+p)`, con
  indicaciones de fase máxima y discretización exacta por retenedor de orden
  cero.
- **Análisis del lazo cerrado** en una nueva pestaña **Control**: `C(s)`, `L(s)`,
  `T(s)`, márgenes de fase y ganancia, Bode, polos y respuesta al escalón.
- **Referencia en unidades de salida**: la excitación se escala por la ganancia
  DC de la planta para conservar el punto final del lazo abierto.
- **Exportación a CSV** de la traza con referencia, salida, esfuerzo de control y
  señal auxiliar.
- **Exportación a Julia** de un script autocontenido con las matrices de estado,
  la excitación, el controlador, la simulación RK4 y su propio escritor CSV.
- **Tobera–aleta neumática** como accesorio opcional de primer orden.
- **Fuelle neumático** como accesorio opcional de segundo orden acoplado a la
  presión de salida.
- Verificación `--check` del lazo cerrado PID y de los accesorios neumáticos.
- Pruebas de ida y vuelta entre función de transferencia y espacio de estados,
  del controlador y de ambos exportadores.

### Cambiado

- El proyecto se unifica como **SysDynamiCraft**: crate y binario
  `sysdynamicraft`, assets, empaquetado, CI y documentación.
- La traza guarda ahora la referencia y el esfuerzo de control, y el monitor
  etiqueta la entrada como **Referencia** cuando el lazo está cerrado.
- La paleta neumática permite arrastrar etapa, tobera–aleta y fuelle.
- El análisis del lazo cerrado se cachea por planta, controlador y tiempo de
  muestreo para no recalcularlo en cada fotograma.
- Ajustar las ganancias ya no reinicia la planta ni borra la traza; solo se
  reinicia la memoria del controlador al cambiar de modo.
- Versión del proyecto y de la validación Julia elevadas a `0.3.0`.

## [0.2.0] — 2026-12-04

### Añadido

- **Menú de inicio** con cinco tarjetas de laboratorio, botón de inicio y atajos
  `1`–`5` y `H`.
- **Sistema neumático** de segundo orden basado en la analogía R–L–C fluida, con
  resistencia al flujo, inertancia y acumulador de aire.
- **Sistema hidráulico** de segundo orden con válvula, columna de aceite y
  acumulador.
- **Arrastrar y soltar** componentes desde el panel izquierdo hasta el lienzo
  físico, con resaltado de la zona de destino y validación por laboratorio.
- Animaciones vectoriales para ambos sistemas de fluidos: fuente de presión,
  resistencias, inertancias, acumuladores, caudal y manómetro de salida.
- Controles de fluido en unidades de ingeniería (`bar·s/L`, `bar·s²/L`,
  `L/bar`), fuga/carga opcional y presets subamortiguado, crítico y
  sobreamortiguado.
- Verificación `--check` ampliada a los modelos neumático e hidráulico.
- Validación independiente en Julia de ganancias DC, estabilidad y frecuencias
  naturales.
- Documentación de usuario, arquitectura, modelos y compilación.
- Empaquetado AppImage para Linux y compilación cruzada de EXE para Windows.
- Flujos de trabajo de CI y release en GitHub Actions.

### Cambiado

- La ejecución sin argumentos abre ahora el menú de inicio en lugar del
  laboratorio RLC.
- `--lab` acepta `neumatico`/`pneumatico`/`aire` e
  `hidraulico`/`hydraulic`/`aceite`.
- La barra superior usa nombres cortos para que quepan los cinco laboratorios.
- El botón de reproducción y la pestaña activa conservan su estado al cambiar
  de sistema.

### Corregido

- El reinicio de la simulación tras cambiar el paso de muestreo ya no pierde la
  traza de los sistemas de fluidos.
- Los límites de etapas y masas se validan también cuando el componente se
  suelta con arrastre.

## [0.1.0] — 2026-12-04

### Añadido

- Primer laboratorio RLC con simulación en tiempo real.
- Cadena masa–resorte con masas acopladas.
- Motor DC con armadura, inercia y volante flexible.
- Función de transferencia, EDO, polos/ceros, Bode, Tustin y métricas.
- Animaciones y monitor temporal.
