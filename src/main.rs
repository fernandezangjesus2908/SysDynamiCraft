//! SysDynamincsCraft: laboratorio nativo de sistemas dinámicos de segundo
//! orden y de orden superior.

#![allow(dead_code)]

mod analysis;
mod app;
mod math;
mod systems;
mod theme;
mod ui;

use std::process::ExitCode;

use eframe::egui;

const HELP: &str = "\
SysDynamincsCraft — laboratorio de sistemas dinámicos

USO
    sysdynamincs-craft              Abre la interfaz gráfica.
    sysdynamincs-craft --lab rlc    Inicia en el laboratorio RLC.
    sysdynamincs-craft --lab mas    Inicia en masa–resorte.
    sysdynamincs-craft --lab motor  Inicia en el motor DC.
    sysdynamincs-craft --check      Verifica los modelos y la cadena de análisis.
    sysdynamincs-craft --version    Muestra la versión.
    sysdynamincs-craft --help       Muestra esta ayuda.

La aplicación simula en tiempo real circuitos RLC, cadenas masa–resorte y
motores DC. Calcula TF continua y discreta, EDO, Bode, polos/ceros, espacio de
estados y respuesta temporal. La AppImage no necesita Julia ni Rust.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return launch(systems::Lab::Rlc);
    }
    match args[0].as_str() {
        "--help" | "-h" => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("SysDynamincsCraft {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "--check" => run_checks(),
        "--lab" => {
            let lab = match args.get(1).map(String::as_str) {
                Some("rlc") => systems::Lab::Rlc,
                Some("mas") | Some("mecanico") => systems::Lab::Mas,
                Some("motor") | Some("dc") => systems::Lab::Motor,
                other => {
                    eprintln!(
                        "Laboratorio desconocido: {}\nUsa rlc, mas o motor.\n\n{HELP}",
                        other.unwrap_or("(ninguno)")
                    );
                    return ExitCode::FAILURE;
                }
            };
            launch(lab)
        }
        other => {
            eprintln!("Opción desconocida: {other}\n\n{HELP}");
            ExitCode::FAILURE
        }
    }
}

fn launch(lab: systems::Lab) -> ExitCode {
    match run_gui(lab) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("No se pudo iniciar SysDynamincsCraft: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run_gui(lab: systems::Lab) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SysDynamincsCraft · Laboratorio de sistemas dinámicos")
            .with_app_id("sysdynamincs-craft")
            .with_icon(egui::IconData {
                rgba: include_bytes!("../assets/branding/sysdynamincs-128.rgba").to_vec(),
                width: 128,
                height: 128,
            })
            .with_inner_size([1500.0, 940.0])
            .with_min_inner_size([1240.0, 760.0]),
        multisampling: 2,
        vsync: true,
        ..Default::default()
    };

    eframe::run_native(
        "SysDynamincsCraft",
        options,
        Box::new(move |cc| Ok(Box::new(app::SysDynamicsApp::new(cc, lab)))),
    )
}

fn run_checks() -> ExitCode {
    use math::fmt_num;
    use systems::{mas::MasSystem, motor::MotorSystem, rlc::RlcSystem};

    let mut rlc = RlcSystem::new();
    let mas = MasSystem::new();
    let motor = MotorSystem::new();

    println!("SysDynamincsCraft · verificación de modelos");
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

    println!("OK · simulación, TF y análisis coherentes");
    ExitCode::SUCCESS
}
