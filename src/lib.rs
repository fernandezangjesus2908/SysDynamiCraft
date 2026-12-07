//! SysDynamiCraft: laboratorio nativo de sistemas dinámicos de segundo
//! orden y de orden superior.
//!
//! La lógica vive en esta biblioteca para poder empaquetar la misma app como
//! ejecutable de escritorio y como APK de Android (`android_main`).

#![allow(dead_code)]
#![allow(
    clippy::assign_op_pattern,
    clippy::collapsible_if,
    clippy::manual_clamp,
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::unnecessary_map_or
)]

mod analysis;
mod app;
mod control;
mod export;
mod i18n;
mod math;
mod systems;
mod theme;
mod ui;

use std::process::ExitCode;

use eframe::egui;

pub use systems::Lab;

/// Traduce el argumento de `--lab` al laboratorio correspondiente.
pub fn lab_from_cli(value: &str) -> Option<Lab> {
    match value {
        "rlc" => Some(Lab::Rlc),
        "mas" | "mecanico" => Some(Lab::Mas),
        "motor" | "dc" => Some(Lab::Motor),
        "neumatico" | "pneumatico" | "aire" => Some(Lab::Pneumatic),
        "hidraulico" | "hydraulic" | "aceite" => Some(Lab::Hydraulic),
        "pendulo" | "pendulum" => Some(Lab::Pendulum),
        _ => None,
    }
}

pub const HELP: &str = "\
SysDynamiCraft — laboratorio de sistemas dinámicos

USO
    sysdynamicraft                    Abre el menú de inicio.
    sysdynamicraft --lab rlc          Inicia en el laboratorio RLC.
    sysdynamicraft --lab mas          Inicia en masa–resorte.
    sysdynamicraft --lab motor        Inicia en el motor DC.
    sysdynamicraft --lab neumatico    Inicia en el sistema neumático.
    sysdynamicraft --lab hidraulico   Inicia en el sistema hidráulico.
    sysdynamicraft --check            Verifica los modelos y el análisis.
    sysdynamicraft --version          Muestra la versión.
    sysdynamicraft --help             Muestra esta ayuda.

La aplicación simula en tiempo real circuitos RLC, cadenas masa–resorte,
motores DC y sistemas de fluidos neumáticos e hidráulicos. Calcula TF continua
y discreta, EDO, Bode, polos/ceros, espacio de estados y respuesta temporal.
Incluye regulación PID y compensadores de adelanto/atraso con análisis del lazo
cerrado, y exporta la traza a CSV o a un script Julia. Los componentes se pueden
añadir arrastrándolos desde el panel izquierdo hasta el lienzo. La AppImage y el
EXE no necesitan Julia ni Rust.
";

pub fn launch(lab: Option<Lab>) -> ExitCode {
    match run_gui(lab) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("No se pudo iniciar SysDynamiCraft: {error}");
            ExitCode::FAILURE
        }
    }
}

pub fn run_gui(lab: Option<Lab>) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SysDynamiCraft · Laboratorio de sistemas dinámicos")
            .with_app_id("sysdynamicraft")
            .with_icon(egui::IconData {
                rgba: include_bytes!("../assets/branding/sysdynamicraft-128.rgba").to_vec(),
                width: 128,
                height: 128,
            })
            .with_inner_size([1280.0, 700.0])
            .with_min_inner_size([360.0, 380.0])
            // En pantallas de 1366×768 una ventana de 1280×700 no cabe con la
            // barra de tareas; abrir maximizada garantiza que nada quede fuera
            // del área de trabajo y el usuario puede restaurarla cuando quiera.
            .with_maximized(true),
        multisampling: 2,
        vsync: true,
        ..Default::default()
    };

    eframe::run_native(
        "SysDynamiCraft",
        options,
        Box::new(move |cc| Ok(Box::new(app::SysDynamicsApp::new(cc, lab)))),
    )
}

pub fn run_checks() -> ExitCode {
    use control::{ClosedLoopAnalysis, ControlConfig, ControlMode};
    use math::fmt_num;
    use systems::fluid::{FluidKind, FluidSystem};
    use systems::{mas::MasSystem, motor::MotorSystem, rlc::RlcSystem};

    let mut rlc = RlcSystem::new();
    let mas = MasSystem::new();
    let motor = MotorSystem::new();
    let pneumatic = FluidSystem::new(FluidKind::Pneumatic);
    let hydraulic = FluidSystem::new(FluidKind::Hydraulic);

    println!("SysDynamiCraft · verificación de modelos");
    println!(
        "RLC     orden {:>2} · estable {} · TF den {:?}",
        rlc.order(),
        rlc.model.analysis.metrics.stable,
        rlc.model
            .analysis
            .tf
            .den
            .c
            .iter()
            .map(|v| format!("{v:.6}"))
            .collect::<Vec<_>>()
    );
    println!(
        "MAS     orden {:>2} · estable {} · dc {}",
        mas.order(),
        mas.model.analysis.metrics.stable,
        mas.model
            .analysis
            .metrics
            .dc_gain
            .map(fmt_num)
            .unwrap_or_else(|| "—".into())
    );
    println!(
        "Motor   orden {:>2} · estable {} · rpm {}",
        motor.order(),
        motor.model.analysis.metrics.stable,
        fmt_num(motor.rpm())
    );
    println!(
        "Neum.   orden {:>2} · estable {} · ωₙ {} rad/s · ζ {}",
        pneumatic.order(),
        pneumatic.model.analysis.metrics.stable,
        fmt_num(pneumatic.natural_frequency()),
        fmt_num(pneumatic.damping_ratio())
    );
    println!(
        "Hidr.   orden {:>2} · estable {} · ωₙ {} rad/s · ζ {}",
        hydraulic.order(),
        hydraulic.model.analysis.metrics.stable,
        fmt_num(hydraulic.natural_frequency()),
        fmt_num(hydraulic.damping_ratio())
    );

    if !(rlc.order() == 2 && rlc.model.analysis.metrics.stable) {
        eprintln!("Fallo en el modelo RLC base");
        return ExitCode::FAILURE;
    }
    if !mas.model.analysis.metrics.stable {
        eprintln!("Fallo en el modelo masa–resorte");
        return ExitCode::FAILURE;
    }
    if !motor.model.analysis.metrics.stable {
        eprintln!("Fallo en el modelo de motor");
        return ExitCode::FAILURE;
    }
    if !pneumatic.model.analysis.metrics.stable || !hydraulic.model.analysis.metrics.stable {
        eprintln!("Fallo en los modelos de fluidos");
        return ExitCode::FAILURE;
    }

    rlc.add_stage();
    let order4 = rlc.order();
    let tf_order4 = rlc.model.analysis.order();
    if order4 != 4 || tf_order4 != 4 {
        eprintln!("Fallo: añadir una célula L–C debe elevar el orden a 4");
        return ExitCode::FAILURE;
    }
    println!(
        "RLC+LC  orden {:>2} · TF actualizada · polos {}",
        order4,
        rlc.model.analysis.poles.len()
    );

    let mut mas2 = MasSystem::new();
    mas2.add_mass();
    if mas2.order() != 4 || mas2.model.analysis.order() != 4 {
        eprintln!("Fallo: añadir una masa debe elevar el orden a 4");
        return ExitCode::FAILURE;
    }
    println!(
        "MAS+m   orden {:>2} · TF actualizada · polos {}",
        mas2.order(),
        mas2.model.analysis.poles.len()
    );

    let mut motor2 = MotorSystem::new();
    motor2.attach_load();
    if motor2.order() != 5 || motor2.model.analysis.order() != 5 {
        eprintln!("Fallo: acoplar el volante debe elevar el orden a 5");
        return ExitCode::FAILURE;
    }
    println!(
        "Motor+  orden {:>2} · TF actualizada · polos {}",
        motor2.order(),
        motor2.model.analysis.poles.len()
    );

    let mut pneumatic2 = FluidSystem::new(FluidKind::Pneumatic);
    pneumatic2.add_stage();
    if pneumatic2.order() != 4 || pneumatic2.model.analysis.order() != 4 {
        eprintln!("Fallo: añadir una etapa neumática debe elevar el orden a 4");
        return ExitCode::FAILURE;
    }
    println!(
        "Neum.+  orden {:>2} · TF actualizada · polos {}",
        pneumatic2.order(),
        pneumatic2.model.analysis.poles.len()
    );

    let mut hydraulic2 = FluidSystem::new(FluidKind::Hydraulic);
    hydraulic2.add_stage();
    if hydraulic2.order() != 4 || hydraulic2.model.analysis.order() != 4 {
        eprintln!("Fallo: añadir una etapa hidráulica debe elevar el orden a 4");
        return ExitCode::FAILURE;
    }
    println!(
        "Hidr.+  orden {:>2} · TF actualizada · polos {}",
        hydraulic2.order(),
        hydraulic2.model.analysis.poles.len()
    );

    let mut pneumatic3 = FluidSystem::new(FluidKind::Pneumatic);
    pneumatic3.add_nozzle_flapper();
    pneumatic3.add_bellows();
    if pneumatic3.order() != 5 || pneumatic3.model.analysis.order() != 5 {
        eprintln!("Fallo: tobera-aleta + fuelle deben elevar el orden neumático a 5");
        return ExitCode::FAILURE;
    }
    println!(
        "Neum.+  tobera-aleta + fuelle · orden {:>2} · estable {}",
        pneumatic3.order(),
        pneumatic3.model.analysis.metrics.stable
    );

    let control_plant = RlcSystem::new();
    let pid = ControlConfig {
        mode: ControlMode::Pid,
        kp: 2.0,
        ki: 1.0,
        kd: 0.05,
        ..Default::default()
    };
    let Some(closed) =
        ClosedLoopAnalysis::build(&control_plant.model.analysis.tf, &pid, systems::DEFAULT_TS)
    else {
        eprintln!("Fallo: no se pudo construir el lazo cerrado PID");
        return ExitCode::FAILURE;
    };
    if !closed.stable() || closed.order() != 4 {
        eprintln!(
            "Fallo: el lazo cerrado PID debe ser estable de orden 4 (orden {}, estable {})",
            closed.order(),
            closed.stable()
        );
        return ExitCode::FAILURE;
    }
    println!(
        "PID     orden {:>2} · estable {} · PM {} · GM {}",
        closed.order(),
        closed.stable(),
        closed
            .phase_margin_deg
            .map(|v| format!("{v:.1}°"))
            .unwrap_or_else(|| "—".into()),
        closed
            .gain_margin_db
            .map(|v| format!("{v:.1} dB"))
            .unwrap_or_else(|| "—".into())
    );

    println!("OK · simulación, TF, control y análisis coherentes");
    ExitCode::SUCCESS
}

/// Punto de entrada de Android: `cargo-apk` empaqueta esta biblioteca como
/// `libsysdynamicraft.so` y el sistema llama a `android_main`.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    if let Some(dir) = android_app.internal_data_path() {
        export::set_export_base(dir.join("exports"));
    }
    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "SysDynamiCraft",
        options,
        Box::new(|cc| Ok(Box::new(app::SysDynamicsApp::new(cc, None)))),
    );
}
