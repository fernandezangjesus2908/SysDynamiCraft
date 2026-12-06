# Script generado por SysDynamiCraft
# Laboratorio: Sistema hidráulico (hidraulico)
# Entrada: p_s(t) · salida: p_c(t)
# Planta H(s) = [1568.63] / [1.0000 + 27.451*s + 1568.63*s^2]
# Margen de fase: 58.72° · margen de ganancia: —
#
# Uso: julia --startup-file=no <archivo>.jl

using LinearAlgebra
using Printf

const LAB = "Sistema hidráulico"
const SLUG = "hidraulico"
const INPUT_NAME = "p_s(t)"
const OUTPUT_NAME = "p_c(t)"
const A = [0.000000000000e0 2.000000000000e9; -7.843137254902e-7 -2.745098039216e1]
const B = [0.000000000000e0, 7.843137254902e-2]
const C = [1.000000000000e-5, 0.000000000000e0]
const D = 0.000000000000e0
const N = 2

# Excitación y duración de la simulación.
const WAVEFORM = :step
const AMPLITUDE = 8.000000000000e1
const FREQUENCY = 8.000000000000e-1
const T_END = 8.158500000007e0
const DT = 1.0 / 6000.0
const SAMPLE = 1.0 / 240.0

# Controlador.
const CONTROL_MODE = :off
const KP = 1.000000000000e0
const KI = 4.000000000000e-1
const KD = 3.000000000000e-2
const TAU_D = 2.000000000000e-2
const COMP_KIND = :lead
const COMP_GAIN = 1.000000000000e0
const COMP_ZERO = 2.000000000000e0
const COMP_POLE = 2.000000000000e1
const SATURATION = false
const U_MIN = -1.000000000000e2
const U_MAX = 1.000000000000e2
const ANTI_WINDUP = true
const REFERENCE_SCALE = 1.000000000000e0

function drive_value(t)
    t < 0.0 && return 0.0
    w = 2pi * FREQUENCY
    raw = if WAVEFORM == :step
        1.0
    elseif WAVEFORM == :sine
        sin(w * t)
    elseif WAVEFORM == :square
        sin(w * t) >= 0.0 ? 1.0 : -1.0
    else
        (2.0 / pi) * asin(clamp(sin(w * t), -1.0, 1.0))
    end
    return AMPLITUDE * raw
end

mutable struct ControllerState
    integral::Float64
    derivative::Float64
    comp_state::Float64
    initialized::Bool
end

ControllerState() = ControllerState(0.0, 0.0, 0.0, false)

function clip_control(u)
    SATURATION || return (u, false)
    lo = min(U_MIN, U_MAX)
    hi = max(U_MIN, U_MAX)
    u > hi && return (hi, true)
    u < lo && return (lo, true)
    return (u, false)
end

function controller_step!(st, reference, output, h)
    CONTROL_MODE == :off && return (reference, reference - output, false)
    e = reference - output
    if !st.initialized
        st.integral = 0.0
        st.derivative = e
        st.comp_state = 0.0
        st.initialized = true
    end
    if CONTROL_MODE == :pid
        tau = max(TAU_D, 1.0e-4)
        d = abs(KD) > 1.0e-15 ? KD / tau * (e - st.derivative) : 0.0
        candidate = st.integral + h * e
        raw = KP * e + KI * candidate + d
        u, saturated = clip_control(raw)
        blocked = saturated && ((raw > U_MAX && e > 0.0) || (raw < U_MIN && e < 0.0))
        if !ANTI_WINDUP || !blocked
            st.integral = candidate
        end
        alpha = exp(-h / tau)
        st.derivative = e + (st.derivative - e) * alpha
        return (u, e, saturated)
    end
    # Compensador de adelanto/atraso: C(s) = K·(s+z)/(s+p).
    p = max(COMP_POLE, 1.0e-4)
    alpha = exp(-p * h)
    raw = COMP_GAIN * e + COMP_GAIN * (COMP_ZERO - p) * st.comp_state
    u, saturated = clip_control(raw)
    st.comp_state = st.comp_state * alpha + e * (1.0 - alpha) / p
    return (u, e, saturated)
end

function rk4_step(x, h, u)
    k1 = A * x + B * u
    k2 = A * (x + 0.5h * k1) + B * u
    k3 = A * (x + 0.5h * k2) + B * u
    k4 = A * (x + h * k3) + B * u
    return x + (h / 6.0) * (k1 + 2.0 * k2 + 2.0 * k3 + k4)
end

function simulate()
    csv_path = joinpath(@__DIR__, "sysdynamicraft_$(SLUG)_sim.csv")
    x = zeros(N)
    ctrl = ControllerState()
    t = 0.0
    acc = 0.0
    samples = 0
    open(csv_path, "w") do io
        println(io, "time_s,reference,output,control_effort,saturated")
        while t <= T_END + 1.0e-12
            raw = drive_value(t)
            reference = CONTROL_MODE == :off ? raw : raw * REFERENCE_SCALE
            y = dot(C, x)
            u, _, sat = controller_step!(ctrl, reference, y, DT)
            u = isfinite(u) ? u : 0.0
            x = rk4_step(x, DT, u)
            acc += DT
            if acc >= SAMPLE - 1.0e-12
                acc -= SAMPLE
                @printf(io, "%.9f,%.9f,%.9f,%.9f,%d\n",
                    t, reference, y, u, sat ? 1 : 0)
                samples += 1
            end
            t += DT
        end
    end
    @printf("SysDynamiCraft · %s: %d muestras → %s\n", LAB, samples, csv_path)
    @printf("Estado final: x = %s\n", string(x))
end

simulate()
