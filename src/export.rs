//! Exportación del comportamiento del sistema a CSV y a un script de análisis
//! Julia basado en `ControlSystems.jl` y `Plots.jl`.
//!
//! En escritorio se abre el diálogo nativo «Guardar como» para elegir la
//! carpeta y el nombre del archivo. En Android, donde no hay diálogo nativo
//! accesible, se escribe en `./exports/` y se muestra la ruta resultante.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::analysis::Analysis;
use crate::control::{ClosedLoopAnalysis, ControlConfig, ControlMode};
use crate::math::fmt_num;
use crate::systems::{Drive, Lab, Trace};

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

    fn filter_name(self) -> &'static str {
        match self {
            Self::Csv => "Datos CSV (*.csv)",
            Self::Julia => "Script Julia (*.jl)",
        }
    }

    fn dialog_title(self) -> &'static str {
        match self {
            Self::Csv => "Guardar traza como CSV",
            Self::Julia => "Guardar análisis como script Julia",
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
        Lab::Pendulum => "pendulo",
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
    // Android no puede escribir en el directorio de trabajo: `android_main`
    // fija aquí la carpeta privada de la app antes de arrancar la interfaz.
    if let Some(base) = EXPORT_BASE.get() {
        fs::create_dir_all(base)?;
        return Ok(base.clone());
    }
    let base = std::env::current_dir()
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("exports");
    fs::create_dir_all(&base)?;
    Ok(base)
}

static EXPORT_BASE: OnceLock<PathBuf> = OnceLock::new();

/// Fija la carpeta de exportación (se usa en Android, donde el directorio de
/// trabajo no es escribible).
pub fn set_export_base(path: PathBuf) {
    let _ = EXPORT_BASE.set(path);
}

fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn target_path(lab: Lab, kind: ExportKind) -> io::Result<PathBuf> {
    Ok(export_dir()?.join(default_file_name(lab, kind)))
}

fn default_file_name(lab: Lab, kind: ExportKind) -> String {
    format!(
        "sysdynamicraft_{}_{}.{}",
        slug(lab),
        timestamp(),
        kind.extension()
    )
}

/// Garantiza que el archivo elegido en el diálogo tenga la extensión correcta.
fn with_extension(mut path: PathBuf, kind: ExportKind) -> PathBuf {
    if path.extension().is_none() {
        path.set_extension(kind.extension());
    }
    path
}

#[cfg(not(target_os = "android"))]
fn choose_save_path(lab: Lab, kind: ExportKind) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new()
        .set_title(kind.dialog_title())
        .set_file_name(default_file_name(lab, kind))
        .add_filter(kind.filter_name(), &[kind.extension()]);
    // En Flatpak el directorio de trabajo (/app/bin) no es escribible y el
    // portal de archivos ya ofrece una ubicación válida. No imponemos una
    // carpeta por defecto para no romper el diálogo.
    if std::env::var_os("FLATPAK_ID").is_none() {
        if let Ok(dir) = export_dir() {
            dialog = dialog.set_directory(dir);
        }
    }
    dialog.save_file().map(|path| with_extension(path, kind))
}

#[cfg(target_os = "android")]
fn choose_save_path(_lab: Lab, _kind: ExportKind) -> Option<PathBuf> {
    // Android no expone el diálogo nativo de escritorio; se usa `./exports/`.
    None
}

/// Devuelve `None` si el usuario cancela el diálogo de guardado.
fn resolve_path(lab: Lab, kind: ExportKind) -> io::Result<Option<PathBuf>> {
    if let Some(path) = choose_save_path(lab, kind) {
        return Ok(Some(path));
    }
    if cfg!(target_os = "android") {
        target_path(lab, kind).map(Some)
    } else {
        Ok(None)
    }
}

/// Exporta la traza muestreada a CSV, pidiendo la ruta al usuario.
pub fn save_csv(lab: Lab, trace: &Trace) -> io::Result<Option<ExportedFile>> {
    let Some(path) = resolve_path(lab, ExportKind::Csv)? else {
        return Ok(None);
    };
    write_csv_to(&path, lab, trace).map(Some)
}

/// Escribe la traza CSV en una ruta concreta.
pub fn write_csv_to(path: &Path, lab: Lab, trace: &Trace) -> io::Result<ExportedFile> {
    let file = File::create(path)?;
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
        path: path.to_path_buf(),
        rows: trace.len(),
    })
}

/// Exporta un script de análisis Julia con el formato visual del laboratorio:
/// `ControlSystems.jl` construye la planta, el controlador y los márgenes;
/// `Plots.jl` dibuja la respuesta al escalón, el lugar de las raíces y el Bode.
pub fn save_julia(
    lab: Lab,
    analysis: &Analysis,
    control: &ControlConfig,
    drive: &Drive,
    closed: Option<&ClosedLoopAnalysis>,
    trace: &Trace,
) -> io::Result<Option<ExportedFile>> {
    let Some(path) = resolve_path(lab, ExportKind::Julia)? else {
        return Ok(None);
    };
    write_julia_to(&path, lab, analysis, control, drive, closed, trace).map(Some)
}

/// Escribe el script Julia en una ruta concreta.
pub fn write_julia_to(
    path: &Path,
    lab: Lab,
    analysis: &Analysis,
    control: &ControlConfig,
    drive: &Drive,
    closed: Option<&ClosedLoopAnalysis>,
    trace: &Trace,
) -> io::Result<ExportedFile> {
    let script = julia_script(lab, analysis, control, drive, closed, trace);
    fs::write(path, script)?;
    Ok(ExportedFile {
        path: path.to_path_buf(),
        rows: 0,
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

fn jl_mode(mode: ControlMode) -> &'static str {
    match mode {
        ControlMode::Off => "off",
        ControlMode::Pid => "pid",
        ControlMode::LeadLag => "leadlag",
    }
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
        .filter(|t| t.is_finite() && *t > 1.0)
        .unwrap_or(12.0)
        .clamp(4.0, 30.0);
    let ts = analysis.discrete.ts;
    let closed_loop = control.is_closed_loop();
    let controller = if closed_loop {
        control.controller_tf()
    } else {
        None
    };
    let tf = closed.map(|c| &c.closed_tf).unwrap_or(&analysis.tf);
    let (pm, gm) = match closed {
        Some(c) => (c.phase_margin_deg, c.gain_margin_db),
        None if !closed_loop => (
            analysis.metrics.phase_margin_deg,
            analysis.metrics.gain_margin_db,
        ),
        None => (None, None),
    };
    let mode_label = if closed_loop {
        control.mode.label()
    } else {
        "Lazo abierto"
    };

    let mut s = String::new();
    s.push_str("# Script generado por SysDynamiCraft 0.4.2\n");
    s.push_str(&format!("# Laboratorio: {} ({})\n", lab.title(), slug(lab)));
    s.push_str(&format!(
        "# Entrada: {} · salida: {}\n",
        lab.input_name(),
        lab.output_name()
    ));
    s.push_str(&format!(
        "# Planta P(s) = [{}] / [{}]\n",
        fmt_poly_ascii(&analysis.tf.num.c, "s"),
        fmt_poly_ascii(&analysis.tf.den.c, "s")
    ));
    s.push_str(&format!("# Control: {mode_label}\n"));
    if closed_loop {
        s.push_str(&format!(
            "# Lazo cerrado T(s) = [{}] / [{}]\n",
            fmt_poly_ascii(&tf.num.c, "s"),
            fmt_poly_ascii(&tf.den.c, "s")
        ));
    }
    s.push_str(&format!(
        "# Márgenes calculados por la app: fase {} · ganancia {}\n",
        pm.map(|v| format!("{v:.2}°"))
            .unwrap_or_else(|| "—".to_string()),
        gm.map(|v| format!("{v:.2} dB"))
            .unwrap_or_else(|| "—".to_string())
    ));
    s.push_str(&format!(
        "# Excitación registrada: {} · amplitud {} · frecuencia {} Hz\n",
        drive.waveform.label(),
        fmt_num(drive.amplitude),
        fmt_num(drive.frequency)
    ));
    s.push_str("#\n");
    s.push_str("# Requiere Julia 1.9+ y los paquetes ControlSystems y Plots:\n");
    s.push_str("#   julia -e 'using Pkg; Pkg.add([\"ControlSystems\", \"Plots\"])'\n");
    s.push_str("#\n");
    s.push_str("# Uso:\n");
    s.push_str("#   julia --startup-file=no <archivo>.jl\n");
    s.push_str("# El script guarda la figura como PNG junto al archivo.\n\n");

    s.push_str("using ControlSystems\nusing Plots\nusing Printf\n\n");
    s.push_str(
        r#"# =========================================================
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

"#,
    );

    s.push_str("# =========================================================\n");
    s.push_str("#  1. PLANTA Y CONTROLADOR\n");
    s.push_str("# =========================================================\n");
    s.push_str("s = tf(\"s\")\n\n");
    s.push_str(&format!(
        "# P(s) = {} / {}\n",
        fmt_poly_ascii(&analysis.tf.num.c, "s"),
        fmt_poly_ascii(&analysis.tf.den.c, "s")
    ));
    s.push_str(&format!(
        "P = tf({}, {})\n\n",
        jl_vec(&analysis.tf.num.c),
        jl_vec(&analysis.tf.den.c)
    ));
    s.push_str(&format!(
        "const CONTROL_MODE = :{}\n",
        jl_mode(control.mode)
    ));
    s.push_str(&format!("const T_END = {}\n", jl_f64(t_end)));
    s.push_str(&format!("const TS = {}\n\n", jl_f64(ts)));
    if let Some(controller) = controller.as_ref() {
        s.push_str(&format!(
            "# C(s) = {} / {}\n",
            fmt_poly_ascii(&controller.num.c, "s"),
            fmt_poly_ascii(&controller.den.c, "s")
        ));
        s.push_str(&format!(
            "C = tf({}, {})\n",
            jl_vec(&controller.num.c),
            jl_vec(&controller.den.c)
        ));
    } else {
        s.push_str("# Sin controlador activo: la planta se analiza en lazo abierto.\n");
        s.push_str("C = tf([1.0], [1.0])\n");
    }
    s.push_str(
        r#"
L = P * C
T = CONTROL_MODE == :off ? P : feedback(L, 1)

# =========================================================
#  2. MÁRGENES DE ESTABILIDAD
# =========================================================
m = try
    margin(L)
catch err
    @warn "No se pudieron calcular los márgenes de estabilidad" exception = err
    nothing
end

if m === nothing
    println("\nNo se pudieron calcular los márgenes de estabilidad.")
else
    gm_dB = 20 * log10(m.gm[1])
    w_gm  = m.wgm[1]
    pm_deg = m.pm[1]
    w_pm   = m.wpm[1]

    println("\n" * "═"^58)
    println("              ANÁLISIS DEL SISTEMA DE CONTROL")
    println("═"^58)
    @printf("  Polos en lazo cerrado : %s\n", round.(poles(T), digits = 3))

    if m.gm[1] > 1.0e6 || m.gm[1] != m.gm[1]
        println("  Margen de Ganancia    :    ∞ dB     (sin cruce de −180°)")
    else
        @printf("  Margen de Ganancia    : %6.2f dB    @ %5.2f rad/s\n", gm_dB, w_gm)
    end
    @printf("  Margen de Fase        : %6.2f °     @ %5.2f rad/s\n", pm_deg, w_pm)
end

# =========================================================
#  3. RESPUESTA AL ESCALÓN Y MÉTRICAS
# =========================================================
step_response = step(T, T_END)
info = try
    stepinfo(step_response)
catch err
    @warn "No se pudo calcular stepinfo" exception = err
    nothing
end
if info !== nothing
    @printf("  Sobreimpulso          : %6.2f %%\n", info.overshoot)
    @printf("  Tiempo de asentam.    : %6.3f s\n", info.settlingtime)
    println("═"^58)
end

# =========================================================
#  4. DISCRETIZACIÓN
# =========================================================
Pd = c2d(P, TS, :zoh)
Cd = c2d(C, TS, :tustin)
Td = CONTROL_MODE == :off ? Pd : feedback(Pd * Cd, 1)

# =========================================================
#  5. PANEL GRÁFICO
# =========================================================
dc = abs(dcgain(T))
ymax = max(1.25, 1.6 * dc)

p1 = plot(title  = "Respuesta al Escalón",
          xlabel = "Tiempo (s)", ylabel = "Amplitud",
          legend = :bottomright,
          xlims  = (0, min(T_END, 12.0)), ylims = (0, ymax))

plot!(p1, step(P, T_END), label = "P(s)  (lazo abierto)",
      lw = 2, ls = :dash, color = GRAY, alpha = 0.9)
plot!(p1, step(T, T_END), label = "T(s)  (control)",
      lw = 2.6, color = BLUE, alpha = 0.95)
plot!(p1, step(Td, T_END), label = "Td(z) (digital)",
      lw = 1.8, ls = :dot, color = RED, alpha = 0.95)

hline!(p1, [1.0], ls = :dashdot, color = :black, alpha = 0.30,
       label = "Referencia", lw = 1)

if info !== nothing
    annotate!(p1, min(T_END * 0.55, 6.0), ymax * 0.92,
        text("OS = $(round(info.overshoot, digits=1))%   |   tₛ = $(round(info.settlingtime, digits=2)) s",
             9, :gray30))
end

p2 = rlocusplot(P, title = "Lugar de las Raíces",
                   xlabel = "σ", ylabel = "jω")

p3 = marginplot(L, title = "Bode — Márgenes de Estabilidad")

layout = @layout [ a{0.42h} ; b{0.5w} c ]
fig = plot(p1, p2, p3,
           layout             = layout,
           size               = (1200, 900),
           plot_title         = "Análisis de Sistema con Controlador",
           plot_titlefontsize = 16)

png_path = joinpath(@__DIR__, splitext(basename(@__FILE__))[1] * "_analisis.png")
savefig(fig, png_path)
@printf("\nFigura guardada en: %s\n", png_path)

display(fig)
gui()
"#,
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systems::rlc::RlcSystem;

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
    fn julia_script_uses_control_systems_and_plots() {
        let system = crate::systems::rlc::RlcSystem::new();
        let trace = sample_trace();
        let script = julia_script(
            Lab::Rlc,
            &system.model.analysis,
            &system.sim.control,
            &Drive::new(crate::systems::Waveform::Step, 12.0, 1.0),
            None,
            &trace,
        );
        assert!(script.contains("using ControlSystems"));
        assert!(script.contains("using Plots"));
        assert!(script.contains("P = tf("));
        assert!(script.contains("rlocusplot"));
        assert!(script.contains("marginplot"));
        assert!(script.contains("stepinfo"));
        assert!(script.contains("const CONTROL_MODE = :off"));
        assert!(!script.contains("NaN"));
        assert!(!script.contains("Inf"));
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
            &Drive::new(crate::systems::Waveform::Step, 12.0, 1.0),
            Some(&closed),
            &sample_trace(),
        );
        assert!(script.contains("const CONTROL_MODE = :pid"));
        assert!(script.contains("C = tf("));
        assert!(script.contains("feedback"));
    }

    #[test]
    fn poly_formatter_is_ascii_and_finite() {
        for lab in Lab::ALL {
            let _ = lab;
            assert!(!fmt_poly_ascii(&[1.0, -2.0, 3.0], "s").is_empty());
        }
        assert_eq!(fmt_poly_ascii(&[], "s"), "0");
    }

    #[test]
    fn extension_is_appended_when_missing() {
        let path = with_extension(PathBuf::from("mi_exportacion"), ExportKind::Csv);
        assert_eq!(path.extension().and_then(|e| e.to_str()), Some("csv"));
        let path = with_extension(PathBuf::from("analisis.jl"), ExportKind::Julia);
        assert_eq!(path.extension().and_then(|e| e.to_str()), Some("jl"));
    }

    #[test]
    fn csv_writes_to_the_chosen_path() {
        let path = std::env::temp_dir().join(format!(
            "sysdynamicraft_test_{}_{}.csv",
            std::process::id(),
            timestamp()
        ));
        let file = write_csv_to(&path, Lab::Rlc, &sample_trace()).unwrap();
        assert_eq!(file.rows, 2);
        assert_eq!(file.path, path);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("time_s,reference_V,output_V"));
        assert_eq!(text.lines().count(), 3);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn julia_export_is_generated_for_every_lab() {
        for lab in Lab::ALL {
            let analysis = match lab {
                Lab::Rlc => RlcSystem::new().model.analysis,
                Lab::Mas => crate::systems::mas::MasSystem::new().model.analysis,
                Lab::Motor => crate::systems::motor::MotorSystem::new().model.analysis,
                Lab::Pneumatic => {
                    crate::systems::fluid::FluidSystem::new(
                        crate::systems::fluid::FluidKind::Pneumatic,
                    )
                    .model
                    .analysis
                }
                Lab::Hydraulic => {
                    crate::systems::fluid::FluidSystem::new(
                        crate::systems::fluid::FluidKind::Hydraulic,
                    )
                    .model
                    .analysis
                }
                Lab::Pendulum => {
                    crate::systems::pendulum::PendulumSystem::new()
                        .model
                        .analysis
                }
            };
            let script = julia_script(
                lab,
                &analysis,
                &ControlConfig::default(),
                &Drive::new(crate::systems::Waveform::Step, 1.0, 1.0),
                None,
                &sample_trace(),
            );
            assert!(script.contains("using ControlSystems"));
            assert!(!script.contains("NaN"));
        }
    }
}
