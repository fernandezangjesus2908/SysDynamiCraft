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
`p_m` y la señal auxiliar es el caudal del último tramo.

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

## 5. Excitaciones

`Drive` genera:

- **Escalón**: `A` a partir de `t = 0`.
- **Senoidal**: `A sin(2π f t)`.
- **Cuadrada**: signo de la senoidal.
- **Triangular**: onda triangular de amplitud `A`.

La amplitud y la frecuencia se editan en la interfaz; el offset se suma a la
señal.

## 6. Análisis

- **Polos**: raíces del denominador de la TF.
- **Ceros**: raíces del numerador.
- **Estabilidad**: todos los polos con parte real negativa.
- **Ganancia DC**: `H(0)`.
- **Sobreimpulso**: exceso máximo sobre el valor final.
- **Tiempo de subida**: 10 % → 90 %.
- **Tiempo de pico**: primer máximo.
- **Asentamiento**: permanencia dentro del 2 % del valor final.
- **Bode**: magnitud y fase en escala logarítmica.
- **Márgenes**: cruces de ganancia y fase.
- **Tustin**: `s ≈ 2/T_s · (z−1)/(z+1)`.

La validación en Julia replica las ganancias DC, la estabilidad y las
frecuencias naturales de los cinco modelos; consulta `julia/README.md`.
