using ControlSystems
using Plots
using Printf

# =========================================================
#  TEMA VISUAL GLOBAL
# =========================================================
default(
    fontfamily               = "sans-serif",
    titlefontsize            = 13,
    guidefontsize            = 11,
    tickfontsize             = 9,
    legendfontsize           = 9,
    linewidth                = 2,
    grid                     = true,
    gridalpha                = 0.18,
    gridstyle                = :dot,
    framestyle               = :box,
    legend                   = :best,
    background_color         = :white,
    background_color_subplot = RGB(0.985, 0.985, 1.0),
    foreground_color         = RGB(0.15, 0.15, 0.25),
    dpi                      = 120,
    markerstrokewidth        = 0,
)

const BLUE = RGB(0.13, 0.47, 0.85)
const RED  = RGB(0.85, 0.20, 0.30)
const GRAY = RGB(0.55, 0.55, 0.60)

# =========================================================
#  1. PLANTA
# =========================================================
s = tf("s")
G = 5 / ((s + 1) * (s + 2) * (s + 3))

# =========================================================
#  2. PID explícito (forma paralela) + filtro derivativo
#     → propio y discretizable.  Tf = 0.01 s (mucho menor
#       que la dinámica dominante ≈ 0.44 rad/s)
# =========================================================
Kp, Ki, Kd = 4.5, 3.2, 1.1
Tf = 0.01
C  = Kp + Ki/s + Kd*s/(Tf*s + 1)

L = G * C
T = feedback(L, 1)

# =========================================================
#  3. Márgenes  (NamedTuple en esta versión)
# =========================================================
m      = margin(L)
gm_dB  = 20*log10(m.gm[1])   # margen de ganancia (dB)
pm_deg = m.pm[1]             # margen de fase (°)
w_gm   = m.wgm[1]
w_pm   = m.wpm[1]

# =========================================================
#  4. stepinfo sobre un SimResult  (NO sobre la FT)
# =========================================================
info = stepinfo(step(T, 15))

# =========================================================
#  5. Discretización
# =========================================================
Ts = 0.02
Cd = c2d(C,  Ts, :tustin)
Gd = c2d(G,  Ts, :zoh)
Td = feedback(Gd * Cd, 1)

# =========================================================
#  6. Salida en consola
# =========================================================
println("\n" * "═"^58)
println("              ANÁLISIS DEL SISTEMA DE CONTROL")
println("═"^58)
@printf("  Polos en lazo cerrado : %s\n", round.(poles(T), digits = 3))

if isinf(gm_dB) || isnan(gm_dB)
    println("  Margen de Ganancia    :    ∞ dB     (sin cruce de −180°)")
else
    @printf("  Margen de Ganancia    : %6.2f dB    @ %5.2f rad/s\n", gm_dB, w_gm)
end

@printf("  Margen de Fase        : %6.2f °     @ %5.2f rad/s\n", pm_deg, w_pm)
@printf("  Sobreimpulso          : %6.2f %%\n", info.overshoot)
@printf("  Tiempo de asentam.    : %6.3f s\n", info.settlingtime)
println("═"^58)
println("\nControlador discreto C(z):")
display(Cd)

# =========================================================
#  7. Panel gráfico
# =========================================================
p1 = plot(title  = "Respuesta al Escalón",
          xlabel = "Tiempo (s)", ylabel = "Amplitud",
          legend = :bottomright,
          xlims  = (0, 8), ylims = (0, 1.55))

plot!(p1, step(G, 10),  label = "G(s)  (lazo abierto)",
      lw = 2, ls = :dash, color = GRAY, alpha = 0.9)
plot!(p1, step(T, 10),  label = "T(s)  (PID continuo)",
      lw = 2.6, color = BLUE, alpha = 0.95)
plot!(p1, step(Td, 10), label = "Td(z) (PID digital)",
      lw = 1.8, ls = :dot, color = RED, alpha = 0.95)

hline!(p1, [1.0], ls = :dashdot, color = :black, alpha = 0.30,
       label = "Referencia", lw = 1)

annotate!(p1, 4.2, 1.42,
    text("OS = $(round(info.overshoot, digits=1))%   |   tₛ = $(round(info.settlingtime, digits=2)) s",
         9, :gray30))

p2 = rlocusplot(G, title = "Lugar de las Raíces",
                   xlabel = "σ", ylabel = "jω")

p3 = marginplot(L, title = "Bode — Márgenes de Estabilidad")

layout = @layout [ a{0.42h} ; b{0.5w} c ]
fig = plot(p1, p2, p3,
           layout             = layout,
           size               = (1200, 900),
           plot_title         = "Análisis de Sistema con Controlador PID",
           plot_titlefontsize = 16)

display(fig)
gui()