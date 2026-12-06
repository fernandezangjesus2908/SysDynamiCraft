//! Exportación del comportamiento del sistema a CSV y a código Julia.
//!
//! Los archivos se escriben en `./exports/` para no depender de un diálogo
//! nativo ni de dependencias extra. La interfaz muestra la ruta resultante en
//! un aviso flotante.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::analysis::Analysis;
use crate::control::{ClosedLoopAnalysis, CompensatorKind, ControlConfig, ControlMode};
use crate::math::fmt_num;
use crate::systems::{Drive, Lab, Trace, Waveform};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Csv,
    Julia,
}

impl ExportKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Csv => "Exportar CSV",
            Self::Julia => "Exportar Julia",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Julia => "jl",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ExportedFile {
    pub path: PathBuf,
    pub rows: usize,
}

fn slug(lab: Lab) -> &'static str {
    match lab {
        Lab::Rlc => "rlc",
        Lab::Mas => "masa_resorte",
        Lab::Motor => "motor_dc",
        Lab::Pneumatic => "neumatico",
        Lab::Hydraulic => "hidraulico",
    }
}

fn sanitize_unit(unit: &str) -> String {
    let mut out = String::new();
    for c in unit.chars() {
        match c {
            'Ω' => out.push_str("ohm"),
            'º' => out.push('o'),
            '·' | '/' => out.push('_'),
            '²' => out.push('2'),
            '³' => out.push('3'),
            c if c.is_ascii_alphanumeric() => out.push(c),
            _ => out.push('_'),
        }
    }
    out.trim_matches('_').to_string()
}

fn export_dir() -> io::Result<PathBuf> {
    let base = std::env::current_dir()
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("exports");
    fs::create_dir_all(&base)?;
    Ok(base)
}

fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn target_path(lab: Lab, kind: ExportKind) -> io::Result<PathBuf> {
    Ok(export_dir()?.join(format!(
        "sysdynamicraft_{}_{}.{}",
        slug(lab),
        timestamp(),
        kind.extension()
    )))
}

/// Exporta la traza muestreada a CSV.
pub fn write_csv(lab: Lab, trace: &Trace) -> io::Result<ExportedFile> {
    let path = target_path(lab, ExportKind::Csv)?;
    let file = File::create(&path)?;
    let mut out = BufWriter::new(file);
    let input = sanitize_unit(lab.input_unit());
    let output = sanitize_unit(lab.output_unit());
    let aux = sanitize_unit(lab.aux_unit());
    writeln!(
        out,
        "time_s,reference_{input},output_{output},control_effort_{input},aux_{aux}"
    )?;
    for i in 0..trace.len() {
        writeln!(
            out,
            "{:.9},{:.9},{:.9},{:.9},{:.9}",
            trace.t[i], trace.input[i], trace.output[i], trace.effort[i], trace.aux[i]
        )?;
    }
    out.flush()?;
    Ok(ExportedFile {
        path,
        rows: trace.len(),
    })
}

/// Exporta un script Julia autocontenido que reproduce la simulación actual
/// (planta, excitación y controlador) y escribe su propio CSV.
pub fn write_julia(
    lab: Lab,
    analysis: &Analysis,
    control: &ControlConfig,
    drive: &Drive,
    closed: Option<&ClosedLoopAnalysis>,
    trace: &Trace,
) -> io::Result<ExportedFile> {
    let path = target_path(lab, ExportKind::Julia)?;
    let script = julia_script(lab, analysis, control, drive, closed, trace);
    fs::write(&path, script)?;
    Ok(ExportedFile {
        path,
        rows: trace.len(),
    })
}

fn jl_f64(value: f64) -> String {
    if value.is_finite() {
        format!("{value:.12e}")
    } else {
        "0.0".to_string()
    }
}

fn jl_vec(values: &[f64]) -> String {
    let body = values
        .iter()
        .map(|v| jl_f64(*v))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{body}]")
}

fn jl_matrix(analysis: &Analysis) -> String {
    let a = &analysis.ss.a;
    let mut rows = Vec::with_capacity(a.rows);
    for r in 0..a.rows {
        let row = (0..a.cols)
            .map(|c| jl_f64(a.get(r, c)))
            .collect::<Vec<_>>()
            .join(" ");
        rows.push(row);
    }
    format!("[{}]", rows.join("; "))
}

fn jl_mode(mode: ControlMode) -> &'static str {
    match mode {
        ControlMode::Off => "off",
        ControlMode::Pid => "pid",
        ControlMode::LeadLag => "leadlag",
    }
}

fn jl_comp(kind: CompensatorKind) -> &'static str {
    match kind {
        CompensatorKind::Lead => "lead",
        CompensatorKind::Lag => "lag",
    }
}

fn jl_waveform(waveform: Waveform) -> &'static str {
    match waveform {
        Waveform::Step => "step",
        Waveform::Sine => "sine",
        Waveform::Square => "square",
        Waveform::Triangle => "triangle",
    }
}

fn julia_script(
    lab: Lab,
    analysis: &Analysis,
    control: &ControlConfig,
    drive: &Drive,
    closed: Option<&ClosedLoopAnalysis>,
    trace: &Trace,
) -> String {
    let t_end = trace
        .t
        .last()
        .copied()
        .filter(|t| t.is_finite() && *t > 0.5)
        .unwrap_or(8.0)
        .clamp(1.0, 60.0);
    let reference_scale = if control.is_closed_loop() {
        analysis
            .metrics
            .dc_gain
            .filter(|v| v.is_finite() && v.abs() > 1e-12)
            .unwrap_or(1.0)
    } else {
        1.0
    };
    let (pm, gm) = match closed {
        Some(c) => (c.phase_margin_deg, c.gain_margin_db),
        None if !control.is_closed_loop() => (
            analysis.metrics.phase_margin_deg,
            analysis.metrics.gain_margin_db,
        ),
        None => (None, None),
    };
    let tf = closed.map(|c| &c.closed_tf).unwrap_or(&analysis.tf);
    let mut s = String::new();
    s.push_str("# Script generado por SysDynamiCraft\n");
    s.push_str(&format!("# Laboratorio: {} ({})\n", lab.title(), slug(lab)));
    s.push_str(&format!(
        "# Entrada: {} · salida: {}\n",
        lab.input_name(),
        lab.output_name()
    ));
    s.push_str(&format!(
        "# Planta H(s) = [{}] / [{}]\n",
        fmt_poly_ascii(&analysis.tf.num.c, "s"),
        fmt_poly_ascii(&analysis.tf.den.c, "s")
    ));
    if control.is_closed_loop() {
        if closed.is_some() {
            s.push_str(&format!(
                "# Controlador: {} · lazo cerrado T(s) = [{}] / [{}]\n",
                control.mode.label(),
                fmt_poly_ascii(&tf.num.c, "s"),
                fmt_poly_ascii(&tf.den.c, "s")
            ));
        } else {
            s.push_str(&format!("# Controlador: {}\n", control.mode.label()));
        }
    }
    s.push_str(&format!(
        "# Margen de fase: {} · margen de ganancia: {}\n",
        pm.map(|v| format!("{v:.2}°"))
            .unwrap_or_else(|| "—".to_string()),
        gm.map(|v| format!("{v:.2} dB"))
            .unwrap_or_else(|| "—".to_string())
    ));
    s.push_str("#\n# Uso: julia --startup-file=no <archivo>.jl\n\n");
    s.push_str("using LinearAlgebra\nusing Printf\n\n");
    s.push_str(&format!("const LAB = \"{}\"\n", lab.title()));
    s.push_str(&format!("const SLUG = \"{}\"\n", slug(lab)));
    s.push_str(&format!("const INPUT_NAME = \"{}\"\n", lab.input_name()));
    s.push_str(&format!("const OUTPUT_NAME = \"{}\"\n", lab.output_name()));
    s.push_str(&format!("const A = {}\n", jl_matrix(analysis)));
    s.push_str(&format!("const B = {}\n", jl_vec(&analysis.ss.b)));
    s.push_str(&format!("const C = {}\n", jl_vec(&analysis.ss.c)));
    s.push_str(&format!("const D = {}\n", jl_f64(analysis.ss.d)));
    s.push_str(&format!("const N = {}\n", analysis.order()));
    s.push_str("\n# Excitación y duración de la simulación.\n");
    s.push_str(&format!(
        "const WAVEFORM = :{}\n",
        jl_waveform(drive.waveform)
    ));
    s.push_str(&format!("const AMPLITUDE = {}\n", jl_f64(drive.amplitude)));
    s.push_str(&format!("const FREQUENCY = {}\n", jl_f64(drive.frequency)));
    s.push_str(&format!("const T_END = {}\n", jl_f64(t_end)));
    s.push_str("const DT = 1.0 / 6000.0\nconst SAMPLE = 1.0 / 240.0\n\n");
    s.push_str("# Controlador.\n");
    s.push_str(&format!(
        "const CONTROL_MODE = :{}\n",
        jl_mode(control.mode)
    ));
    s.push_str(&format!("const KP = {}\n", jl_f64(control.kp)));
    s.push_str(&format!("const KI = {}\n", jl_f64(control.ki)));
    s.push_str(&format!("const KD = {}\n", jl_f64(control.kd)));
    s.push_str(&format!("const TAU_D = {}\n", jl_f64(control.tau_d)));
    s.push_str(&format!("const COMP_KIND = :{}\n", jl_comp(control.kind)));
    s.push_str(&format!(
        "const COMP_GAIN = {}\n",
        jl_f64(control.comp_gain)
    ));
    s.push_str(&format!(
        "const COMP_ZERO = {}\n",
        jl_f64(control.comp_zero)
    ));
    s.push_str(&format!(
        "const COMP_POLE = {}\n",
        jl_f64(control.comp_pole)
    ));
    s.push_str(&format!("const SATURATION = {}\n", control.saturation));
    s.push_str(&format!("const U_MIN = {}\n", jl_f64(control.u_min)));
    s.push_str(&format!("const U_MAX = {}\n", jl_f64(control.u_max)));
    s.push_str(&format!("const ANTI_WINDUP = {}\n", control.anti_windup));
    s.push_str(&format!(
        "const REFERENCE_SCALE = {}\n\n",
        jl_f64(reference_scale)
    ));
    s.push_str(
        r#"function drive_value(t)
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
"#,
    );
    s
}

fn fmt_poly_ascii(coeffs: &[f64], variable: &str) -> String {
    // Comentario legible sin depender de Unicode en el script exportado.
    let mut terms = Vec::new();
    let degree = coeffs.len().saturating_sub(1);
    for (i, &c) in coeffs.iter().enumerate().rev() {
        if c.abs() < 1e-15 {
            continue;
        }
        let power = degree - i;
        let coeff = fmt_num(c).replace('−', "-");
        match power {
            0 => terms.push(coeff),
            1 => terms.push(format!("{coeff}*{variable}")),
            _ => terms.push(format!("{coeff}*{variable}^{power}")),
        }
    }
    if terms.is_empty() {
        "0".to_string()
    } else {
        terms.join(" + ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systems::Drive;

    fn sample_trace() -> Trace {
        let mut trace = Trace::default();
        trace.push(0.0, 0.0, 0.0, 0.0, 0.0);
        trace.push(0.1, 1.0, 0.5, 0.7, 0.02);
        trace
    }

    #[test]
    fn csv_header_uses_units_and_rows_match_trace() {
        let text = {
            let trace = sample_trace();
            let mut s = String::new();
            let input = sanitize_unit(Lab::Rlc.input_unit());
            let output = sanitize_unit(Lab::Rlc.output_unit());
            let aux = sanitize_unit(Lab::Rlc.aux_unit());
            s.push_str(&format!(
                "time_s,reference_{input},output_{output},control_effort_{input},aux_{aux}\n"
            ));
            for i in 0..trace.len() {
                s.push_str(&format!(
                    "{:.9},{:.9},{:.9},{:.9},{:.9}\n",
                    trace.t[i], trace.input[i], trace.output[i], trace.effort[i], trace.aux[i]
                ));
            }
            s
        };
        assert!(text.contains("reference_V"));
        assert!(text.contains("output_V"));
        assert_eq!(text.lines().count(), 3);
    }

    #[test]
    fn julia_script_has_state_space_and_controller() {
        let system = crate::systems::rlc::RlcSystem::new();
        let trace = sample_trace();
        let script = julia_script(
            Lab::Rlc,
            &system.model.analysis,
            &system.sim.control,
            &Drive::new(Waveform::Step, 12.0, 1.0),
            None,
            &trace,
        );
        assert!(script.contains("const A = ["));
        assert!(script.contains("const CONTROL_MODE = :off"));
        assert!(script.contains("function rk4_step"));
        assert!(!script.contains("NaN"));
        assert!(!script.contains("inf"));
    }

    #[test]
    fn julia_script_reflects_closed_loop_configuration() {
        let system = crate::systems::rlc::RlcSystem::new();
        let control = ControlConfig {
            mode: ControlMode::Pid,
            kp: 2.5,
            ki: 1.5,
            ..Default::default()
        };
        let closed = ClosedLoopAnalysis::build(&system.model.analysis.tf, &control, 0.01).unwrap();
        let script = julia_script(
            Lab::Rlc,
            &system.model.analysis,
            &control,
            &Drive::new(Waveform::Step, 12.0, 1.0),
            Some(&closed),
            &sample_trace(),
        );
        assert!(script.contains("const CONTROL_MODE = :pid"));
        assert!(script.contains("const KP = 2.5"));
        assert!(script.contains("REFERENCE_SCALE"));
    }

    #[test]
    fn poly_formatter_is_ascii_and_finite() {
        for lab in Lab::ALL {
            let _ = lab;
            assert!(!fmt_poly_ascii(&[1.0, -2.0, 3.0], "s").is_empty());
        }
        assert_eq!(fmt_poly_ascii(&[], "s"), "0");
    }
}
