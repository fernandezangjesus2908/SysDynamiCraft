# Modelos matemáticos

Todos los sistemas son lineales e invariantes en el tiempo (LTI) y se escriben
en espacio de estados:

```text
ẋ = A x + B u
y = C x + D u
```

La función de transferencia se obtiene con

```text
H(s) = C (sI − A)⁻¹ B + D
```

La simulación temporal usa Runge–Kutta de cuarto orden con paso fijo. El análisis
usa la TF exacta, de modo que ambos resultados son comparables.

## 1. Circuito RLC en escalera

Cada célula tiene una resistencia serie `R`, una inductancia `L` y un
condensador `C` a masa. Con `m` células, el estado es

```text
x = [v_1 … v_m, i_1 … i_m]ᵀ
```

Ecuaciones:

```text
C_k dv_k/dt = i_k − i_{k+1}          (i_{m+1} = v_m / R_L si hay carga)
L_k di_k/dt = v_{k−1} − v_k − R_k i_k   (v_0 = v_s)
```

La salida es `v_m`, la tensión del último condensador. Con una célula:

```text
V_C(s)            1
────── = ─────────────────────
V_s(s)   L C s² + R C s + 1
```

El preset crítico usa `R = 2 ζ √(L/C)` con `ζ = 1`.

## 2. Cadena masa–resorte

Cada masa `m_i` está unida a la anterior y a la siguiente por un resorte `k_i` y
un amortiguador `c_i`. El estado es

```text
x = [x_1 … x_n, v_1 … v_n]ᵀ
```

Ecuación para la masa `i`:

```text
m_i ẍ_i = −(k_i + k_{i+1}) x_i + k_i x_{i−1} + k_{i+1} x_{i+1}
          − (c_i + c_{i+1}) ẋ_i + c_i ẋ_{i−1} + c_{i+1} ẋ_{i+1} + F δ_{i1}
```

La salida puede ser la posición de cualquier masa (por defecto la última). El
modelo base con una masa es un oscilador de segundo orden.

## 3. Motor DC

Con armadura y rotor:

```text
L di/dt = v_a − R i − k_e ω
J dω/dt = k_t i − b ω
```

Estado `[i, ω]` y salida `ω`. La constante de par `k_t` y la de fuerza
contrafem `k_e` se toman iguales en el modelo por defecto.

### Volante flexible

Al acoplar una carga pasiva por un eje flexible aparecen tres estados
adicionales: `θ_m`, `ω_l` y `θ_l`. El modelo completo es de orden 5:

```text
J_m dω_m/dt = k_t i − b ω_m − c_s(ω_m − ω_l) − k_s(θ_m − θ_l)
dθ_m/dt = ω_m
J_l dω_l/dt = c_s(ω_m − ω_l) + k_s(θ_m − θ_l) − b_l ω_l
dθ_l/dt = ω_l
```

La salida sigue siendo la velocidad del motor.

## 4. Sistemas de fluidos: neumático e hidráulico

Ambos usan la analogía presión–caudal con la resistencia–inertancia–
capacitancia eléctrica:

| Magnitud fluida | Símbolo | Unidad SI | Análogo eléctrico |
|---|---|---|---|
| Presión | `p` | Pa | Tensión |
| Caudal | `q` | m³/s | Corriente |
| Resistencia al flujo | `R` | Pa·s/m³ | Resistencia |
| Inertancia | `L` | Pa·s²/m³ | Inductancia |
| Capacitancia fluida | `C` | m³/Pa | Capacidad |

Una etapa:

```text
p_s ── R ── L ──┬── p_c
                │
                C
                │
               ─┴─
```

Ecuaciones:

```text
C dp_c/dt = q − p_c / R_L        (R_L opcional)
L dq/dt   = p_s − p_c − R q
```

Estado `[p_1 … p_m, q_1 … q_m]`; con `m` etapas el orden es `2m`. La salida es
`p_m` y la señal auxiliar es el caudal del último tramo. Si se añaden accesorios
neumáticos, el estado se amplía con `p_n` (tobera–aleta, +1) y con `x_b, v_b`
(fuelle, +2).

Con una etapa y sin carga:

```text
P_c(s)            1
────── = ─────────────────────
P_s(s)   L C s² + R C s + 1
```

de donde

```text
ωₙ = 1/√(LC),        ζ = (R/2) √(C/L)
```

La resistencia de carga `R_L` en paralelo con el último acumulador reduce la
ganancia DC a `R_L / (R + R_L)`.

### Tobera–aleta

La tobera–aleta es un accesorio opcional solo para el laboratorio neumático.
Añade una cámara intermedia alimentada por un restrictor fijo `R_f` y conectada
a la salida por la tobera `R_n`:

```text
C_n dp_n/dt = (p_s − p_n)/R_f − p_n/R_n
```

La ganancia estática y la constante de tiempo son

```text
p_n/p_s = R_n/(R_f + R_n),       τ_n = C_n·(R_f ∥ R_n)
```

Cuando está instalada, la primera etapa R–L–C se alimenta con `p_n` en lugar de
`p_s`; la salida del sistema sigue siendo la presión del último nodo `p_c`.

### Fuelle

El fuelle es un accesorio opcional que acopla la presión de salida a una masa
móvil con muelle y amortiguamiento:

```text
dx_b/dt = v_b
m_b dv_b/dt = A_b·p_c − c_b·v_b − k_b·x_b
```

El caudal consumido por el movimiento, `A_b·v_b`, se resta del último nodo:

```text
C_m dp_m/dt = q_m − p_m/R_L − A_b·v_b
```

La frecuencia natural y el amortiguamiento mecánico son

```text
ω_n = √(k_b/m_b),       ζ = c_b/(2√(k_b·m_b))
```

Valores por defecto: `A_b = 12 cm²`, `k_b = 50 kN/m`, `c_b = 18 N·s/m` y
`m_b = 0,25 kg`. La salida del sistema no cambia: sigue siendo `p_c`, y el
desplazamiento del fuelle se muestra como telemetría adicional.

### Unidades de la interfaz

Internamente se usan Pa, m³/s, Pa·s/m³, Pa·s²/m³ y m³/Pa. La interfaz muestra:

- Presión: `bar` (1 bar = 10⁵ Pa).
- Resistencia e inertancia: `bar·s/L` y `bar·s²/L`.
- Capacitancia: `L/bar`.
- Caudal: `L/min`.

Conversiones:

```text
1 bar·s/L   = 10⁸ Pa·s/m³
1 bar·s²/L  = 10⁸ Pa·s²/m³
1 L/bar     = 10⁻⁸ m³/Pa
1 L/min     = 1/60000 m³/s
```

### Valores por defecto

| Parámetro | Neumático | Hidráulico |
|---|---:|---:|
| `R` | 0,0052 bar·s/L | 0,35 bar·s/L |
| `L` | 0,0001 bar·s²/L | 0,01275 bar·s²/L |
| `C` | 1,8 L/bar | 0,05 L/bar |
| `ωₙ` | ≈ 74,5 rad/s | ≈ 39,6 rad/s |
| `ζ` | ≈ 0,35 | ≈ 0,35 |

Los valores son representativos de una línea corta con acumulador; no
sustituyen un modelo de dinámica de gases o de aceite con propiedades variables.

### Supuestos y limitaciones

- Flujo laminar y compresibilidad linealizada.
- Propiedades del fluido constantes.
- Temperatura constante.
- Sin no linealidades de válvulas, cavitación ni fricción seca.
- La inertancia se concentra en cada tramo y la capacitancia en cada nodo.
- El modelo es adecuado para docencia y análisis cualitativo, no para diseño
  hidráulico de precisión.

## 5. Control realimentado

El lazo de control es común a los cinco laboratorios. La referencia se expresa
en unidades de salida: la excitación `r(t)` se multiplica por la ganancia DC de
la planta para que el valor final pedido coincida con el del lazo abierto. El
controlador recibe el error `e = r − y` y devuelve el esfuerzo `u` que se aplica
a la entrada de la planta.

### PID

```text
C_PID(s) = Kp + Ki/s + Kd·s/(τ_d·s + 1)
```

El término derivativo se filtra para no amplificar ruido. En la simulación se
usa un filtro exponencial exacto y la integral se actualiza con anti-windup
condicional: si la salida saturada y el error empujan en la misma dirección, no
se acumula integral. La saturación del esfuerzo es opcional:

```text
u = clamp(Kp·e + Ki·∫e dt + Kd·de/dt, u_min, u_max)
```

### Adelanto y atraso

```text
C(s) = K·(s+z)/(s+p)
```

- **Adelanto**: `z < p`; aporta fase positiva alrededor de `√(z·p)`.
- **Atraso**: `p < z`; atenúa la alta frecuencia y reduce la ganancia.

El compensador se discretiza con retenedor de orden cero. Con el estado interno
`x`,

```text
x[k+1] = e^{−p·h}·x[k] + (1 − e^{−p·h})/p · e[k]
u[k]   = K·e[k] + K·(z − p)·x[k]
```

donde `h = 1/6000 s`. Esta forma es estable incluso para polos rápidos y evita
el comportamiento numérico pobre de una diferencia hacia atrás con pasos
grandes.

### Lazo cerrado

Con realimentación unitaria:

```text
L(s) = C(s)·P(s)
T(s) = L(s)/(1 + L(s))
```

La pestaña **Control** calcula los márgenes de fase y ganancia a partir de
`L(s)`, el Bode de `L(s)`, los polos de `T(s)` y la respuesta al escalón de
`T(s)`. El controlador se evalúa a 6 kHz, antes de integrar la planta en cada
paso RK4; el análisis usa la TF continua equivalente.

## 6. Excitaciones

`Drive` genera:

- **Escalón**: `A` a partir de `t = 0`.
- **Senoidal**: `A sin(2π f t)`.
- **Cuadrada**: signo de la senoidal.
- **Triangular**: onda triangular de amplitud `A`.

La amplitud y la frecuencia se editan en la interfaz; el offset se suma a la
señal.

## 7. Análisis

- **Polos**: raíces del denominador de la TF.
- **Ceros**: raíces del numerador.
- **Estabilidad**: todos los polos con parte real negativa.
- **Ganancia DC**: `H(0)`.
- **Sobreimpulso**: exceso máximo sobre el valor final.
- **Tiempo de subida**: 10 % → 90 %.
- **Tiempo de pico**: primer máximo.
- **Asentamiento**: permanencia dentro del 2 % del valor final.
- **Bode**: magnitud y fase en escala logarítmica.
- **Márgenes**: cruces de ganancia y fase de `L(s)`.
- **Control**: `C(s)`, `L(s)`, `T(s)`, estabilidad del lazo cerrado y respuesta
  al escalón.
- **Tustin**: `s ≈ 2/T_s · (z−1)/(z+1)`.

La validación en Julia replica las ganancias DC, la estabilidad y las
frecuencias naturales de los cinco modelos; consulta `julia/README.md`. El
script Julia que genera la aplicación es independiente de esa validación: usa
`ControlSystems.jl` y `Plots.jl` con la planta y el controlador activos.
