# Registro de cambios

Todas las versiones relevantes de SysDynamiCraft se documentan aquí. El
formato sigue, de forma pragmática, [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/)
y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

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
