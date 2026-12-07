//! Punto de entrada de escritorio de SysDynamiCraft.
//!
//! Toda la lógica está en la biblioteca `sysdynamicraft` para compartirla con
//! el punto de entrada de Android (`android_main`).

use std::process::ExitCode;

use sysdynamicraft::{lab_from_cli, launch, run_checks, HELP};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return launch(None);
    }
    match args[0].as_str() {
        "--help" | "-h" => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("SysDynamiCraft {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "--check" => run_checks(),
        "--lab" => {
            let Some(value) = args.get(1) else {
                eprintln!("Falta el laboratorio.\n\n{HELP}");
                return ExitCode::FAILURE;
            };
            let Some(lab) = lab_from_cli(value) else {
                eprintln!(
                    "Laboratorio desconocido: {value}\nUsa rlc, mas, motor, neumatico o hidraulico.\n\n{HELP}"
                );
                return ExitCode::FAILURE;
            };
            launch(Some(lab))
        }
        other => {
            eprintln!("Opción desconocida: {other}\n\n{HELP}");
            ExitCode::FAILURE
        }
    }
}
