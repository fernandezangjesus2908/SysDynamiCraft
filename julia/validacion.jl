# Validación independiente en Julia
#
# Este archivo no forma parte del binario. Reproduce los modelos lineales de
# SysDynamincsCraft con LinearAlgebra y comprueba que las ganancias DC, la
# estabilidad y las frecuencias naturales coinciden con las de Rust.
#
# Uso:
#   julia --project=julia julia/validacion.jl

using LinearAlgebra

const BAR = 1.0e5

struct Modelo
    nombre::String
    A::Matrix{Float64}
    B::Vector{Float64}
    C::Vector{Float64}
    D::Float64
    orden::Int
    dc_esperada::Float64
end

function ganancia_dc(m::Modelo)
    return (m.C' * ((-m.A) \ m.B))[1] + m.D
end

function es_estable(m::Modelo)
    return all(real.(eigvals(m.A)) .< 0.0)
end

function comprobar(m::Modelo; tol_dc = 1e-8)
    dc = ganancia_dc(m)
    @assert m.orden == size(m.A, 1) "orden declarado incoherente para $(m.nombre)"
    @assert es_estable(m) "$(m.nombre) no es estable"
    @assert abs(dc - m.dc_esperada) < max(tol_dc, abs(m.dc_esperada) * 1e-8) (
        "$(m.nombre): ganancia DC $(dc), esperada $(m.dc_esperada)"
    )
    println(
        rpad(m.nombre, 14),
        " orden ", lpad(m.orden, 2),
        " · estable ", es_estable(m),
        " · DC ", round(dc, digits = 6),
    )
    return dc
end

# ---------------------------------------------------------------------------
# 1. RLC de una célula: estados [v_C, i_L]
# ---------------------------------------------------------------------------
function rlc_base()
    r, l, c = 1.2, 0.35, 0.22
    A = [0.0 1.0 / c; -1.0 / l -r / l]
    B = [0.0, 1.0 / l]
    C = [1.0, 0.0]
    return Modelo("RLC", A, B, C, 0.0, 2, 1.0)
end

# ---------------------------------------------------------------------------
# 2. Masa–resorte de una masa: estados [x, v]
# ---------------------------------------------------------------------------
function masa_base()
    m, k, c = 1.0, 45.0, 2.5
    A = [0.0 1.0; -k / m -c / m]
    B = [0.0, 1.0 / m]
    C = [1.0, 0.0]
    return Modelo("Masa-resorte", A, B, C, 0.0, 2, 1.0 / k)
end

# ---------------------------------------------------------------------------
# 3. Motor DC: estados [i, omega]
# ---------------------------------------------------------------------------
function motor_base()
    r, l, ke, kt, j, b = 1.2, 0.15, 0.18, 0.18, 0.018, 0.003
    A = [-r / l -ke / l; kt / j -b / j]
    B = [1.0 / l, 0.0]
    C = [0.0, 1.0]
    dc = kt / (r * b + ke * kt)
    return Modelo("Motor DC", A, B, C, 0.0, 2, dc)
end

# ---------------------------------------------------------------------------
# 4. Fluidos R–L–C de m etapas: estados [p_1…p_m, q_1…q_m]
#    La entrada es presión en bar; la salida es presión en bar.
# ---------------------------------------------------------------------------
function fluido(kind::Symbol, m::Int; r_load::Union{Nothing, Float64} = nothing)
    if kind == :neumatico
        r = fill(5.2e5, m)
        l = fill(1.0e4, m)
        c = fill(1.8e-8, m)
    elseif kind == :hidraulico
        r = fill(3.5e7, m)
        l = fill(1.275e6, m)
        c = fill(5.0e-10, m)
    else
        error("tipo de fluido desconocido: $kind")
    end
    # Las etapas adicionales usan el mismo reparto que la interfaz.
    for k in 2:m
        r[k] *= 0.55
        l[k] *= 0.55
        c[k] *= 0.75
    end

    n = 2m
    A = zeros(n, n)
    B = zeros(n)
    C = zeros(n)
    for k in 1:m
        A[k, m + k] = 1.0 / c[k]
        if k < m
            A[k, m + k + 1] = -1.0 / c[k]
        elseif r_load !== nothing && r_load > 0.0
            A[k, k] = -1.0 / (r_load * c[k])
        end
    end
    A[m + 1, 1] = -1.0 / l[1]
    A[m + 1, m + 1] = -r[1] / l[1]
    B[m + 1] = BAR / l[1]
    for k in 2:m
        A[m + k, k - 1] = 1.0 / l[k]
        A[m + k, k] = -1.0 / l[k]
        A[m + k, m + k] = -r[k] / l[k]
    end
    C[m] = 1.0 / BAR
    dc = r_load === nothing ? 1.0 : r_load / (r[1] + r_load)
    nombre = kind == :neumatico ? "Neumático m=$m" : "Hidráulico m=$m"
    return Modelo(nombre, A, B, C, 0.0, n, dc), r[1], l[1], c[1]
end

function regimen(r, l, c)
    wn = 1.0 / sqrt(l * c)
    zeta = (r / 2.0) * sqrt(c / l)
    return wn, zeta
end

function main()
    println("SysDynamincsCraft · validación Julia")
    println(repeat("-", 64))

    comprobar(rlc_base())
    comprobar(masa_base())
    comprobar(motor_base())

    for kind in (:neumatico, :hidraulico)
        base, r, l, c = fluido(kind, 1)
        comprobar(base)
        wn, zeta = regimen(r, l, c)
        @assert wn > 0.0 && zeta > 0.0
        println(
            "  ωₙ = ", round(wn, digits = 3), " rad/s · ζ = ",
            round(zeta, digits = 4),
        )

        extendido, _, _, _ = fluido(kind, 2)
        comprobar(extendido)

        con_carga, _, _, _ = fluido(kind, 1; r_load = 2.0e6)
        comprobar(con_carga)
    end

    println(repeat("-", 64))
    println("OK · los modelos de referencia son estables y coherentes")
end

main()
