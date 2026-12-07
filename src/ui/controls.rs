//! Panel izquierdo: excitación, parámetros, estructura y presets.

use eframe::egui::{
    self, Align, Button, Color32, ComboBox, CornerRadius, Frame, Layout, RichText, Stroke,
    StrokeKind, Ui, Vec2,
};

use crate::control::{CompensatorKind, ControlConfig, ControlMode};
use crate::math::fmt_num;
use crate::systems::fluid::{FluidKind, FluidPreset, FluidSystem};
use crate::systems::mas::{MasPreset, MasSystem};
use crate::systems::motor::MotorSystem;
use crate::systems::pendulum::{PendulumMode, PendulumSystem, Perturbation, TaylorOrder};
use crate::systems::rlc::{RlcPreset, RlcSystem};
use crate::systems::{Drive, Lab, Waveform};
use crate::theme::*;
use crate::ui::dragdrop::{component_palette, pneumatic_palette};

pub fn draw_controls(
    ui: &mut Ui,
    lab: Lab,
    rlc: &mut RlcSystem,
    mas: &mut MasSystem,
    motor: &mut MotorSystem,
    pneumatic: &mut FluidSystem,
    hydraulic: &mut FluidSystem,
    pendulum: &mut PendulumSystem,
    show_palette: bool,
) {
    match lab {
        Lab::Rlc => controls_rlc(ui, rlc, show_palette),
        Lab::Mas => controls_mas(ui, mas, show_palette),
        Lab::Motor => controls_motor(ui, motor, show_palette),
        Lab::Pneumatic => controls_fluid(ui, pneumatic, show_palette),
        Lab::Hydraulic => controls_fluid(ui, hydraulic, show_palette),
        Lab::Pendulum => controls_pendulum(ui, pendulum, show_palette),
    }
}

fn section_card<R>(
    ui: &mut Ui,
    title: &str,
    options: Option<&str>,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    Frame::new()
        .fill(CARD)
        .corner_radius(12)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                section_label(ui, title);
                if let Some(options) = options {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(options).font(semi(9.0)).color(FAINT));
                    });
                }
            });
            ui.add_space(4.0);
            add(ui)
        })
        .inner
}

fn drive_editor(ui: &mut Ui, drive: &mut Drive, lab: Lab) {
    let unit = match lab {
        Lab::Mas => "N",
        Lab::Pneumatic | Lab::Hydraulic => "bar",
        Lab::Pendulum => "N·m",
        _ => "V",
    };
    section_card(ui, "Excitación", None, |ui| {
        ui.horizontal_wrapped(|ui| {
            for wave in Waveform::ALL {
                let selected = drive.waveform == wave;
                let b = Button::new(RichText::new(wave.label()).size(10.2).color(if selected {
                    BG_DEEP
                } else {
                    MUTED
                }))
                .fill(if selected { ACCENT } else { CARD_ALT })
                .stroke(if selected {
                    Stroke::NONE
                } else {
                    Stroke::new(1.0_f32, BORDER)
                })
                .corner_radius(6)
                .min_size(Vec2::new(0.0, 23.0));
                if ui.add(b).clicked() {
                    drive.waveform = wave;
                }
            }
        });
        ui.add_space(3.0);
        let amp_range = match lab {
            Lab::Rlc => 1.0..=30.0,
            Lab::Mas => 1.0..=50.0,
            Lab::Motor => 1.0..=30.0,
            Lab::Pneumatic => 0.5..=10.0,
            Lab::Hydraulic => 10.0..=250.0,
            Lab::Pendulum => 0.0..=10.0,
        };
        param_slider(
            ui,
            "Amplitud",
            "A",
            &mut drive.amplitude,
            amp_range,
            unit,
            false,
        );
        if drive.waveform.periodic() {
            param_slider(
                ui,
                "Frecuencia",
                "f",
                &mut drive.frequency,
                0.05..=12.0,
                "Hz",
                true,
            );
        } else {
            ui.label(
                RichText::new("Escalón ideal aplicado en t = 0")
                    .size(9.8)
                    .color(FAINT),
            );
        }
    });
}

/// Editor del lazo de control. Se comparte entre los cinco laboratorios.
fn control_editor(ui: &mut Ui, control: &mut ControlConfig, accent: Color32) {
    section_card(ui, "Regulación", Some(control.mode.short()), |ui| {
        ui.horizontal_wrapped(|ui| {
            for mode in ControlMode::ALL {
                let selected = control.mode == mode;
                let button =
                    Button::new(RichText::new(mode.label()).size(9.6).color(if selected {
                        BG_DEEP
                    } else {
                        MUTED
                    }))
                    .fill(if selected { accent } else { CARD_ALT })
                    .stroke(if selected {
                        Stroke::NONE
                    } else {
                        Stroke::new(1.0_f32, BORDER)
                    })
                    .corner_radius(6)
                    .min_size(Vec2::new(0.0, 24.0));
                if ui.add(button).clicked() {
                    control.mode = mode;
                }
            }
        });
        ui.add_space(4.0);
        match control.mode {
            ControlMode::Off => {
                ui.label(
                    RichText::new(
                        "La excitación se aplica directamente a la planta (lazo abierto).",
                    )
                    .size(9.4)
                    .color(FAINT),
                );
            }
            ControlMode::Pid => {
                param_slider(
                    ui,
                    "Ganancia proporcional",
                    "Kp",
                    &mut control.kp,
                    0.0..=50.0,
                    "",
                    false,
                );
                param_slider(
                    ui,
                    "Ganancia integral",
                    "Ki",
                    &mut control.ki,
                    0.0..=50.0,
                    "1/s",
                    false,
                );
                param_slider(
                    ui,
                    "Ganancia derivativa",
                    "Kd",
                    &mut control.kd,
                    0.0..=5.0,
                    "s",
                    false,
                );
                param_slider(
                    ui,
                    "Filtro derivativo",
                    "τ_d",
                    &mut control.tau_d,
                    0.001..=0.2,
                    "s",
                    true,
                );
                ui.checkbox(
                    &mut control.anti_windup,
                    crate::i18n::t("Anti-windup condicional al saturar"),
                );
            }
            ControlMode::LeadLag => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Compensador").size(10.0).color(MUTED));
                    for kind in CompensatorKind::ALL {
                        let selected = control.kind == kind;
                        let button =
                            Button::new(RichText::new(kind.label()).size(9.5).color(if selected {
                                BG_DEEP
                            } else {
                                MUTED
                            }))
                            .fill(if selected { accent } else { CARD_ALT })
                            .stroke(Stroke::new(1.0_f32, if selected { accent } else { BORDER }))
                            .corner_radius(6)
                            .min_size(Vec2::new(72.0, 23.0));
                        if ui.add(button).clicked() {
                            control.kind = kind;
                        }
                    }
                });
                param_slider(
                    ui,
                    "Ganancia",
                    "K",
                    &mut control.comp_gain,
                    0.05..=20.0,
                    "",
                    true,
                );
                param_slider(
                    ui,
                    "Cero",
                    "z",
                    &mut control.comp_zero,
                    0.01..=200.0,
                    "rad/s",
                    true,
                );
                param_slider(
                    ui,
                    "Polo",
                    "p",
                    &mut control.comp_pole,
                    0.01..=200.0,
                    "rad/s",
                    true,
                );
                let z = control.comp_zero.max(1e-9);
                let p = control.comp_pole.max(1e-9);
                let hint = match control.kind {
                    CompensatorKind::Lead => {
                        let phase = if p > z {
                            ((p - z) / (p + z)).clamp(0.0, 1.0).asin().to_degrees()
                        } else {
                            0.0
                        };
                        format!(
                            "C(s) = K·(s+z)/(s+p) · adelanta fase si z < p · φmáx ≈ {phase:.0}°"
                        )
                    }
                    CompensatorKind::Lag => {
                        let phase = if z > p {
                            ((z - p) / (z + p)).clamp(0.0, 1.0).asin().to_degrees()
                        } else {
                            0.0
                        };
                        format!(
                            "C(s) = K·(s+z)/(s+p) · atenúa alta frecuencia si p < z · φmín ≈ −{phase:.0}°"
                        )
                    }
                };
                ui.label(RichText::new(hint).size(9.0).color(FAINT));
            }
        }
        if control.mode != ControlMode::Off {
            ui.add_space(2.0);
            ui.label(
                RichText::new(
                    "Referencia en unidades de salida: la excitación se multiplica por la ganancia DC de la planta.",
                )
                .size(8.9)
                .color(FAINT),
            );
            ui.add_space(1.0);
            ui.checkbox(
                &mut control.saturation,
                crate::i18n::t("Saturar esfuerzo de control"),
            );
            if control.saturation {
                param_slider(
                    ui,
                    "Límite inferior",
                    "u_min",
                    &mut control.u_min,
                    -500.0..=500.0,
                    "",
                    false,
                );
                param_slider(
                    ui,
                    "Límite superior",
                    "u_max",
                    &mut control.u_max,
                    -500.0..=500.0,
                    "",
                    false,
                );
            }
        }
    });
}

fn controls_rlc(ui: &mut Ui, system: &mut RlcSystem, show_palette: bool) {
    if show_palette {
        component_palette(ui, Lab::Rlc, system.stages.len(), 4);
    }
    ui.add_space(4.0);
    section_card(
        ui,
        "Estructura",
        Some(&format!("ORDEN {}", system.order())),
        |ui| {
            ui.label(
                RichText::new(format!(
                    "{} célula{} dinámica{}",
                    system.stages.len(),
                    if system.stages.len() == 1 { "" } else { "s" },
                    if system.stages.len() == 1 { "" } else { "s" }
                ))
                .size(11.2)
                .color(TEXT_SOFT),
            );
            ui.label(
                RichText::new(format!(
                    "{} variables de estado en la matriz A",
                    2 * system.stages.len()
                ))
                .size(9.6)
                .color(FAINT),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let can_add = system.stages.len() < 4;
                if ui
                    .add_enabled(
                        can_add,
                        Button::new(
                            RichText::new("＋ Añadir célula L–C")
                                .font(semi(10.4))
                                .color(BG_DEEP),
                        )
                        .fill(ACCENT)
                        .stroke(Stroke::NONE)
                        .corner_radius(7)
                        .min_size(Vec2::new(0.0, 27.0)),
                    )
                    .clicked()
                {
                    system.add_stage();
                }
                if ui
                    .add_enabled(
                        system.stages.len() > 1,
                        Button::new(RichText::new("− Quitar").size(10.0).color(MUTED))
                            .fill(CARD_ALT)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .corner_radius(7)
                            .min_size(Vec2::new(0.0, 27.0)),
                    )
                    .clicked()
                {
                    system.remove_stage();
                }
            });
            if system.stages.len() >= 4 {
                ui.label(
                    RichText::new("Máximo de 4 etapas · orden 8")
                        .size(9.0)
                        .color(AMBER),
                );
            }
        },
    );

    drive_editor(ui, &mut system.drive, Lab::Rlc);

    section_card(ui, "Parámetros eléctricos", None, |ui| {
        param_slider(
            ui,
            "Resistencia de fuente",
            "R_s",
            &mut system.r,
            0.05..=8.0,
            "Ω",
            true,
        );
        for k in 0..system.stages.len() {
            if k > 0 {
                ui.add_space(3.0);
                let rect = ui.available_rect_before_wrap();
                ui.painter().line_segment(
                    [rect.left_top(), egui::pos2(rect.right(), rect.top())],
                    Stroke::new(1.0_f32, BORDER),
                );
                ui.add_space(7.0);
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("ETAPA {}", k + 1))
                        .font(semi(8.7))
                        .color(if k == 0 { ACCENT } else { MUTED }),
                );
                if k > 0 {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if tiny_button(ui, "×").clicked() {
                            system.stages.remove(k);
                            system.reset();
                            system.refresh(0.01, true);
                        }
                    });
                }
            });
            if k < system.stages.len() {
                param_slider(
                    ui,
                    "Inductancia",
                    &format!("L{}", sub(k + 1)),
                    &mut system.stages[k].l,
                    0.005..=2.0,
                    "H",
                    true,
                );
                param_slider(
                    ui,
                    "Capacitancia",
                    &format!("C{}", sub(k + 1)),
                    &mut system.stages[k].c,
                    0.001..=2.0,
                    "F",
                    true,
                );
            }
        }
        ui.add_space(4.0);
        ui.checkbox(
            &mut system.load_enabled,
            crate::i18n::t("Carga resistiva en la salida"),
        );
        if system.load_enabled {
            param_slider(
                ui,
                "Resistencia de carga",
                "R_L",
                &mut system.r_load,
                1.0..=500.0,
                "Ω",
                true,
            );
        }
    });

    section_card(ui, "Régimen dinámico", None, |ui| {
        ui.horizontal(|ui| {
            if preset_button(ui, "Subamortiguado", CORAL).clicked() {
                system.set_preset(RlcPreset::Under);
            }
            if preset_button(ui, "Crítico", AMBER).clicked() {
                system.set_preset(RlcPreset::Critical);
            }
            if preset_button(ui, "Sobreamortiguado", CYAN).clicked() {
                system.set_preset(RlcPreset::Over);
            }
        });
        ui.add_space(3.0);
        let zeta = system.classic_zeta();
        let wn = system.natural_frequency_rule();
        ui.label(
            RichText::new(format!(
                "Modelo 2.º orden equivalente: ζ = {:.3} · ωₙ = {:.2} rad/s",
                zeta, wn
            ))
            .size(9.4)
            .color(MUTED),
        );
        ui.label(
            RichText::new(format!(
                "fₙ = {:.2} Hz · periodo ≈ {} s",
                wn / (2.0 * std::f64::consts::PI),
                fmt_num(2.0 * std::f64::consts::PI / wn.max(1e-9))
            ))
            .size(9.2)
            .color(FAINT),
        );
    });

    control_editor(ui, &mut system.sim.control, ACCENT);
    ui.add_space(4.0);

    ui.add_space(2.0);
    if ui
        .add_sized(
            [ui.available_width(), 30.0],
            Button::new(
                RichText::new("↺ Reiniciar simulación")
                    .size(11.0)
                    .color(TEXT_SOFT),
            )
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_STRONG)),
        )
        .clicked()
    {
        system.reset();
    }
    ui.add_space(2.0);
    ui.label(RichText::new(system.description()).size(9.0).color(FAINT));
}

fn controls_mas(ui: &mut Ui, system: &mut MasSystem, show_palette: bool) {
    if show_palette {
        component_palette(ui, Lab::Mas, system.count(), 5);
    }
    ui.add_space(4.0);
    section_card(
        ui,
        "Estructura",
        Some(&format!("ORDEN {}", system.order())),
        |ui| {
            ui.label(
                RichText::new(format!(
                    "{} masa{} · {} acoplamiento{}",
                    system.count(),
                    if system.count() == 1 { "" } else { "s" },
                    system.springs.len(),
                    if system.springs.len() == 1 { "" } else { "s" }
                ))
                .size(11.2)
                .color(TEXT_SOFT),
            );
            ui.label(
                RichText::new(format!(
                    "{} variables de estado: posiciones y velocidades",
                    2 * system.count()
                ))
                .size(9.6)
                .color(FAINT),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        system.count() < 5,
                        Button::new(
                            RichText::new("＋ Acoplar masa")
                                .font(semi(10.4))
                                .color(BG_DEEP),
                        )
                        .fill(ACCENT)
                        .stroke(Stroke::NONE)
                        .corner_radius(7)
                        .min_size(Vec2::new(0.0, 27.0)),
                    )
                    .clicked()
                {
                    system.add_mass();
                }
                if ui
                    .add_enabled(
                        system.count() > 1,
                        Button::new(RichText::new("− Quitar").size(10.0).color(MUTED))
                            .fill(CARD_ALT)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .corner_radius(7)
                            .min_size(Vec2::new(0.0, 27.0)),
                    )
                    .clicked()
                {
                    system.remove_mass();
                }
            });
            // Selector de masa.
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                for i in 0..system.count() {
                    let selected = i == system.output_index;
                    let color = if selected { BG_DEEP } else { MUTED };
                    let b = Button::new(
                        RichText::new(format!("m{}", sub(i + 1)))
                            .size(10.0)
                            .color(color),
                    )
                    .fill(if selected { CYAN } else { CARD_ALT })
                    .stroke(Stroke::new(1.0_f32, if selected { CYAN } else { BORDER }))
                    .corner_radius(6)
                    .min_size(Vec2::new(30.0, 22.0));
                    if ui.add(b).clicked() {
                        system.output_index = i;
                    }
                }
            });
            ui.label(
                RichText::new("Selecciona la masa de salida del modelo")
                    .size(9.1)
                    .color(FAINT),
            );
        },
    );

    drive_editor(ui, &mut system.drive, Lab::Mas);

    let idx = system.output_index.min(system.count() - 1);
    section_card(
        ui,
        "Parámetros mecánicos",
        Some(&format!("MASA {}", idx + 1)),
        |ui| {
            param_slider(
                ui,
                "Masa",
                &format!("m{}", sub(idx + 1)),
                &mut system.masses[idx],
                0.1..=8.0,
                "kg",
                true,
            );
            if idx == 0 {
                ui.label(RichText::new("Anclaje al muro").size(9.2).color(FAINT));
            } else {
                ui.label(
                    RichText::new(format!("Acoplamiento m{}–m{}", sub(idx), sub(idx + 1)))
                        .size(9.2)
                        .color(FAINT),
                );
            }
            param_slider(
                ui,
                "Resorte",
                &format!("k{}", sub(idx + 1)),
                &mut system.springs[idx],
                1.0..=300.0,
                "N/m",
                true,
            );
            param_slider(
                ui,
                "Amortiguador",
                &format!("c{}", sub(idx + 1)),
                &mut system.dampers[idx],
                0.01..=40.0,
                "N·s/m",
                true,
            );
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Salida del modelo").size(10.0).color(MUTED));
                ComboBox::from_id_salt("mas-output")
                    .selected_text(format!("x{}", sub(idx + 1)))
                    .width(80.0)
                    .show_ui(ui, |ui| {
                        for i in 0..system.count() {
                            if ui
                                .selectable_value(
                                    &mut system.output_index,
                                    i,
                                    format!("x{}", sub(i + 1)),
                                )
                                .changed()
                            {
                                // La clave del modelo incluye la salida.
                            }
                        }
                    });
            });
        },
    );

    section_card(ui, "Régimen dinámico", None, |ui| {
        ui.horizontal(|ui| {
            if preset_button(ui, "Subamortiguado", CORAL).clicked() {
                system.set_preset(MasPreset::Under);
            }
            if preset_button(ui, "Crítico", AMBER).clicked() {
                system.set_preset(MasPreset::Critical);
            }
            if preset_button(ui, "Sobreamortiguado", CYAN).clicked() {
                system.set_preset(MasPreset::Over);
            }
        });
        ui.add_space(3.0);
        ui.label(
            RichText::new(format!(
                "Anclaje: ζ = {:.3} · ωₙ = {:.2} rad/s",
                system.classic_zeta(),
                system.classic_wn()
            ))
            .size(9.4)
            .color(MUTED),
        );
        ui.label(
            RichText::new(format!(
                "Deformación estática estimada: {} m",
                fmt_num(system.static_deflection())
            ))
            .size(9.2)
            .color(FAINT),
        );
    });

    control_editor(ui, &mut system.sim.control, AMBER);
    ui.add_space(4.0);

    ui.add_space(2.0);
    if ui
        .add_sized(
            [ui.available_width(), 30.0],
            Button::new(
                RichText::new("↺ Reiniciar simulación")
                    .size(11.0)
                    .color(TEXT_SOFT),
            )
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_STRONG)),
        )
        .clicked()
    {
        system.reset();
    }
    ui.add_space(2.0);
    ui.label(RichText::new(system.description()).size(9.0).color(FAINT));
}

fn controls_motor(ui: &mut Ui, system: &mut MotorSystem, show_palette: bool) {
    if show_palette {
        component_palette(ui, Lab::Motor, if system.load.is_some() { 1 } else { 0 }, 1);
    }
    ui.add_space(4.0);
    section_card(
        ui,
        "Estructura",
        Some(&format!("ORDEN {}", system.order())),
        |ui| {
            ui.label(
                RichText::new(if system.load.is_some() {
                    "Motor + volante flexible"
                } else {
                    "Motor de continua · 2 estados"
                })
                .size(11.2)
                .color(TEXT_SOFT),
            );
            ui.label(
                RichText::new(if system.load.is_some() {
                    "Armadura, rotor, eje torsional y carga"
                } else {
                    "Armadura y velocidad mecánica"
                })
                .size(9.6)
                .color(FAINT),
            );
            ui.add_space(4.0);
            if system.load.is_some() {
                if ui
                    .add_sized(
                        [ui.available_width(), 27.0],
                        Button::new(RichText::new("Desacoplar volante").size(10.2).color(MUTED))
                            .fill(CARD_ALT)
                            .stroke(Stroke::new(1.0_f32, BORDER)),
                    )
                    .clicked()
                {
                    system.detach_load();
                }
            } else if ui
                .add_sized(
                    [ui.available_width(), 27.0],
                    Button::new(
                        RichText::new("＋ Acoplar volante flexible (orden 5)")
                            .font(semi(10.2))
                            .color(BG_DEEP),
                    )
                    .fill(ACCENT)
                    .stroke(Stroke::NONE),
                )
                .clicked()
            {
                system.attach_load();
            }
        },
    );

    drive_editor(ui, &mut system.drive, Lab::Motor);

    section_card(ui, "Parámetros del motor", None, |ui| {
        param_slider(ui, "Resistencia", "R", &mut system.r, 0.1..=10.0, "Ω", true);
        param_slider(
            ui,
            "Inductancia",
            "L",
            &mut system.l,
            0.005..=1.0,
            "H",
            true,
        );
        param_slider(
            ui,
            "Constante eléctrica",
            "Kₑ",
            &mut system.ke,
            0.01..=1.0,
            "V·s/rad",
            true,
        );
        param_slider(
            ui,
            "Constante de par",
            "Kₜ",
            &mut system.kt,
            0.01..=1.0,
            "N·m/A",
            true,
        );
        param_slider(
            ui,
            "Inercia rotor",
            "J",
            &mut system.j,
            0.002..=0.2,
            "kg·m²",
            true,
        );
        param_slider(
            ui,
            "Fricción viscosa",
            "b",
            &mut system.b,
            0.0001..=0.2,
            "N·m·s",
            true,
        );
    });

    if let Some(load) = &mut system.load {
        section_card(ui, "Volante flexible", Some("ORDEN +3"), |ui| {
            param_slider(
                ui,
                "Inercia carga",
                "Jₗ",
                &mut load.jl,
                0.005..=0.3,
                "kg·m²",
                true,
            );
            param_slider(
                ui,
                "Rigidez eje",
                "kₛ",
                &mut load.ks,
                0.05..=20.0,
                "N·m/rad",
                true,
            );
            param_slider(
                ui,
                "Amortiguación eje",
                "cₛ",
                &mut load.cs,
                0.001..=5.0,
                "N·m·s",
                true,
            );
            param_slider(
                ui,
                "Fricción carga",
                "bₗ",
                &mut load.bl,
                0.0001..=1.0,
                "N·m·s",
                true,
            );
            ui.label(
                RichText::new(
                    "La torsión del eje introduce modos oscilatorios y eleva el orden a 5.",
                )
                .size(9.2)
                .color(FAINT),
            );
        });
    } else {
        Frame::new()
            .fill(CARD_ALT)
            .corner_radius(12)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Acopla un volante flexible para convertir el motor en un sistema de 5.º orden con dinámica torsional.")
                        .size(9.6)
                        .color(MUTED),
                );
            });
    }

    control_editor(ui, &mut system.sim.control, CYAN);
    ui.add_space(4.0);

    ui.add_space(2.0);
    if ui
        .add_sized(
            [ui.available_width(), 30.0],
            Button::new(
                RichText::new("↺ Reiniciar simulación")
                    .size(11.0)
                    .color(TEXT_SOFT),
            )
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_STRONG)),
        )
        .clicked()
    {
        system.reset();
    }
    ui.add_space(2.0);
    ui.label(RichText::new(system.description()).size(9.0).color(FAINT));
}

fn controls_fluid(ui: &mut Ui, system: &mut FluidSystem, show_palette: bool) {
    let lab = match system.kind {
        FluidKind::Pneumatic => Lab::Pneumatic,
        FluidKind::Hydraulic => Lab::Hydraulic,
    };
    let accent = if system.kind == FluidKind::Pneumatic {
        VIOLET
    } else {
        CORAL
    };
    if show_palette {
        if system.kind == FluidKind::Pneumatic {
            pneumatic_palette(
                ui,
                system.stages.len(),
                system.nozzle.is_some(),
                system.bellows.is_some(),
            );
        } else {
            component_palette(ui, lab, system.stages.len(), 4);
        }
    }
    ui.add_space(4.0);

    section_card(
        ui,
        "Estructura",
        Some(&format!("ORDEN {}", system.order())),
        |ui| {
            ui.label(
                RichText::new(format!(
                    "{} etapa{} R–L–C fluida{}",
                    system.stages.len(),
                    if system.stages.len() == 1 { "" } else { "s" },
                    if system.stages.len() == 1 { "" } else { "s" }
                ))
                .size(11.2)
                .color(TEXT_SOFT),
            );
            ui.label(
                RichText::new(format!(
                    "{} variables de estado: presiones y caudales",
                    2 * system.stages.len()
                ))
                .size(9.6)
                .color(FAINT),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let can_add = system.stages.len() < 4;
                if ui
                    .add_enabled(
                        can_add,
                        Button::new(
                            RichText::new("＋ Añadir etapa R–L–C")
                                .font(semi(10.4))
                                .color(BG_DEEP),
                        )
                        .fill(accent)
                        .stroke(Stroke::NONE)
                        .corner_radius(7)
                        .min_size(Vec2::new(0.0, 27.0)),
                    )
                    .clicked()
                {
                    system.add_stage();
                }
                if ui
                    .add_enabled(
                        system.stages.len() > 1,
                        Button::new(RichText::new("− Quitar").size(10.0).color(MUTED))
                            .fill(CARD_ALT)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .corner_radius(7)
                            .min_size(Vec2::new(0.0, 27.0)),
                    )
                    .clicked()
                {
                    system.remove_stage();
                }
            });
            if system.stages.len() >= 4 {
                ui.label(
                    RichText::new("Máximo de 4 etapas · orden 8")
                        .size(9.0)
                        .color(AMBER),
                );
            }
        },
    );

    drive_editor(ui, &mut system.drive, lab);

    section_card(ui, "Parámetros del fluido", None, |ui| {
        ui.label(
            RichText::new(format!(
                "Medio: {} · modelo lineal equivalente",
                system.kind.medium()
            ))
            .size(9.2)
            .color(MUTED),
        );
        for k in 0..system.stages.len() {
            if k > 0 {
                ui.add_space(3.0);
                let rect = ui.available_rect_before_wrap();
                ui.painter().line_segment(
                    [rect.left_top(), egui::pos2(rect.right(), rect.top())],
                    Stroke::new(1.0_f32, BORDER),
                );
                ui.add_space(7.0);
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("ETAPA {}", k + 1))
                        .font(semi(8.7))
                        .color(if k == 0 { accent } else { MUTED }),
                );
                if k > 0 {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if tiny_button(ui, "×").clicked() {
                            system.stages.remove(k);
                            system.refresh(0.01, true);
                        }
                    });
                }
            });
            if k < system.stages.len() {
                let mut r = system.stages[k].r_display();
                if param_slider(
                    ui,
                    "Resistencia al flujo",
                    &format!("R{}", sub(k + 1)),
                    &mut r,
                    system.kind.r_range(),
                    "bar·s/L",
                    true,
                ) {
                    system.stages[k].set_r_display(r);
                }
                let mut l = system.stages[k].l_display();
                if param_slider(
                    ui,
                    "Inertancia",
                    &format!("L{}", sub(k + 1)),
                    &mut l,
                    system.kind.l_range(),
                    "bar·s²/L",
                    true,
                ) {
                    system.stages[k].set_l_display(l);
                }
                let mut c = system.stages[k].c_display();
                if param_slider(
                    ui,
                    "Capacitancia",
                    &format!("C{}", sub(k + 1)),
                    &mut c,
                    system.kind.c_range(),
                    "L/bar",
                    true,
                ) {
                    system.stages[k].set_c_display(c);
                }
            }
        }
        ui.add_space(4.0);
        ui.checkbox(
            &mut system.load_enabled,
            crate::i18n::t("Fuga / carga en la salida"),
        );
        if system.load_enabled {
            let mut r_load = system.r_load * 1.0e-8;
            if param_slider(
                ui,
                "Resistencia de carga",
                "R_L",
                &mut r_load,
                system.kind.load_range(),
                "bar·s/L",
                true,
            ) {
                system.r_load = r_load * 1.0e8;
            }
        }
    });

    section_card(ui, "Régimen dinámico", None, |ui| {
        ui.horizontal(|ui| {
            if preset_button(ui, "Subamortiguado", CORAL).clicked() {
                system.set_preset(FluidPreset::Under);
            }
            if preset_button(ui, "Crítico", AMBER).clicked() {
                system.set_preset(FluidPreset::Critical);
            }
            if preset_button(ui, "Sobreamortiguado", CYAN).clicked() {
                system.set_preset(FluidPreset::Over);
            }
        });
        ui.add_space(3.0);
        ui.label(
            RichText::new(format!(
                "polo dominante · ζ = {:.3} · ωₙ = {:.2} rad/s · fₙ = {:.2} Hz",
                system.damping_ratio(),
                system.natural_frequency(),
                system.natural_frequency() / (2.0 * std::f64::consts::PI)
            ))
            .size(9.4)
            .color(MUTED),
        );
        ui.label(
            RichText::new(
                "R–L–C fluido: la resistencia disipa, la inertancia almacena caudal y la capacitancia almacena presión.",
            )
            .size(9.0)
            .color(FAINT),
        );
    });

    if system.kind == FluidKind::Pneumatic {
        pneumatic_accessories(ui, system, accent);
        ui.add_space(4.0);
    }

    control_editor(ui, &mut system.sim.control, accent);
    ui.add_space(4.0);

    ui.add_space(2.0);
    if ui
        .add_sized(
            [ui.available_width(), 30.0],
            Button::new(
                RichText::new("↺ Reiniciar simulación")
                    .size(11.0)
                    .color(TEXT_SOFT),
            )
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_STRONG)),
        )
        .clicked()
    {
        system.reset();
    }
    ui.add_space(2.0);
    ui.label(RichText::new(system.description()).size(9.0).color(FAINT));
}

fn pneumatic_accessories(ui: &mut Ui, system: &mut FluidSystem, accent: Color32) {
    let bellows_x = system.bellows_displacement_mm().unwrap_or(0.0);
    let status = match (system.nozzle.is_some(), system.bellows.is_some()) {
        (true, true) => "TOBERA + FUELLE",
        (true, false) => "TOBERA–ALETA",
        (false, true) => "FUELLE",
        (false, false) => "SIN ACCESORIOS",
    };
    let mut add_nozzle = false;
    let mut remove_nozzle = false;
    let mut add_bellows = false;
    let mut remove_bellows = false;
    section_card(ui, "Accesorios neumáticos", Some(status), |ui| {
        if let Some(nozzle) = &mut system.nozzle {
            ui.horizontal(|ui| {
                ui.label(RichText::new("TOBERA–ALETA").font(semi(8.7)).color(accent));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tiny_button(ui, "×").clicked() {
                        remove_nozzle = true;
                    }
                });
            });
            let mut r_fixed = nozzle.r_fixed_display();
            if param_slider(
                ui,
                "Restrictor fijo",
                "R_f",
                &mut r_fixed,
                0.2..=30.0,
                "bar·s/L",
                true,
            ) {
                nozzle.set_r_fixed_display(r_fixed);
            }
            let mut r_nozzle = nozzle.r_nozzle_display();
            if param_slider(
                ui,
                "Resistencia de tobera",
                "R_n",
                &mut r_nozzle,
                0.2..=30.0,
                "bar·s/L",
                true,
            ) {
                nozzle.set_r_nozzle_display(r_nozzle);
            }
            let mut capacitance = nozzle.capacitance_display();
            if param_slider(
                ui,
                "Capacidad intermedia",
                "C_n",
                &mut capacitance,
                0.05..=30.0,
                "L/bar",
                true,
            ) {
                nozzle.set_capacitance_display(capacitance);
            }
            ui.label(
                RichText::new(format!(
                    "Ganancia estática p_n/p_s = R_n/(R_f+R_n) = {:.3} · τ = {:.2} ms",
                    nozzle.gain(),
                    nozzle.time_constant() * 1000.0
                ))
                .size(9.0)
                .color(FAINT),
            );
        } else {
            if ui
                .add_sized(
                    [ui.available_width(), 25.0],
                    Button::new(
                        RichText::new("＋ Añadir tobera–aleta")
                            .font(semi(10.0))
                            .color(BG_DEEP),
                    )
                    .fill(accent)
                    .stroke(Stroke::NONE),
                )
                .clicked()
            {
                add_nozzle = true;
            }
        }

        ui.add_space(3.0);
        if let Some(bellows) = &mut system.bellows {
            ui.horizontal(|ui| {
                ui.label(RichText::new("FUELLE").font(semi(8.7)).color(accent));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tiny_button(ui, "×").clicked() {
                        remove_bellows = true;
                    }
                });
            });
            let mut area = bellows.area * 1.0e4;
            if param_slider(
                ui,
                "Área efectiva",
                "A_b",
                &mut area,
                1.0..=100.0,
                "cm²",
                true,
            ) {
                bellows.area = area * 1.0e-4;
            }
            param_slider(
                ui,
                "Rigidez",
                "k_b",
                &mut bellows.stiffness,
                500.0..=5.0e5,
                "N/m",
                true,
            );
            param_slider(
                ui,
                "Amortiguamiento",
                "c_b",
                &mut bellows.damping,
                0.5..=200.0,
                "N·s/m",
                true,
            );
            param_slider(
                ui,
                "Masa móvil",
                "m_b",
                &mut bellows.mass,
                0.02..=3.0,
                "kg",
                true,
            );
            ui.label(
                RichText::new(format!(
                    "ωₙ = {:.1} rad/s · salida x_b = {} mm",
                    bellows.natural_frequency(),
                    fmt_num(bellows_x)
                ))
                .size(9.0)
                .color(FAINT),
            );
        } else {
            if ui
                .add_sized(
                    [ui.available_width(), 25.0],
                    Button::new(
                        RichText::new("＋ Añadir fuelle")
                            .font(semi(10.0))
                            .color(BG_DEEP),
                    )
                    .fill(accent)
                    .stroke(Stroke::NONE),
                )
                .clicked()
            {
                add_bellows = true;
            }
        }
        ui.label(
            RichText::new(
                "La tobera-aleta añade presión intermedia; el fuelle acopla la presión de salida a una masa móvil.",
            )
            .size(8.9)
            .color(FAINT),
        );
    });
    if remove_nozzle {
        system.remove_nozzle_flapper();
    }
    if remove_bellows {
        system.remove_bellows();
    }
    if add_nozzle {
        system.add_nozzle_flapper();
    }
    if add_bellows {
        system.add_bellows();
    }
}

fn preset_button(ui: &mut Ui, text: &str, color: Color32) -> egui::Response {
    ui.add(
        Button::new(RichText::new(crate::i18n::t(text)).size(9.4).color(color))
            .fill(color.gamma_multiply(0.07))
            .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.28)))
            .corner_radius(6)
            .min_size(Vec2::new(0.0, 23.0)),
    )
}

fn sub(n: usize) -> &'static str {
    match n {
        1 => "₁",
        2 => "₂",
        3 => "₃",
        4 => "₄",
        5 => "₅",
        _ => "",
    }
}

#[allow(dead_code)]
fn separator(ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [rect.left_top(), egui::pos2(rect.right(), rect.top())],
        Stroke::new(1.0_f32, BORDER),
    );
    ui.add_space(1.0);
}

#[allow(dead_code)]
fn outlined(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).size(10.5).color(TEXT_SOFT))
            .fill(CARD_ALT)
            .stroke(Stroke::new(1.0_f32, BORDER)),
    )
}

#[allow(dead_code)]
fn set_frame_fill(ui: &mut Ui, fill: Color32) {
    ui.painter()
        .rect_filled(ui.max_rect(), CornerRadius::same(8), fill);
    let _ = StrokeKind::Inside;
}

fn controls_pendulum(ui: &mut Ui, system: &mut PendulumSystem, show_palette: bool) {
    let _ = show_palette;
    section_card(
        ui,
        "Estructura",
        Some(&format!("ORDEN {}", system.order())),
        |ui| {
            ui.label(RichText::new("Modo").size(10.0).color(MUTED));
            ui.horizontal_wrapped(|ui| {
                for mode in PendulumMode::ALL {
                    let selected = system.mode == mode;
                    let b = Button::new(RichText::new(mode.label()).size(9.6).color(if selected {
                        BG_DEEP
                    } else {
                        MUTED
                    }))
                    .fill(if selected { GREEN } else { CARD_ALT })
                    .stroke(Stroke::new(1.0_f32, if selected { GREEN } else { BORDER }))
                    .corner_radius(6)
                    .min_size(Vec2::new(0.0, 23.0));
                    if ui.add(b).clicked() {
                        system.set_mode(mode);
                    }
                }
            });

            ui.add_space(5.0);
            ui.label(RichText::new("Serie de Taylor").size(10.0).color(MUTED));
            egui::ComboBox::from_id_salt("taylor-order")
                .selected_text(
                    RichText::new(system.taylor_order.label())
                        .size(9.6)
                        .color(ACCENT),
                )
                .show_ui(ui, |ui| {
                    for order in TaylorOrder::ALL {
                        ui.selectable_value(&mut system.taylor_order, order, order.label());
                    }
                });

            ui.add_space(5.0);
            ui.label(RichText::new("Perturbación").size(10.0).color(MUTED));
            ui.horizontal_wrapped(|ui| {
                for p in Perturbation::ALL {
                    let selected = system.perturbation == p;
                    let b = Button::new(RichText::new(p.label()).size(9.4).color(if selected {
                        BG_DEEP
                    } else {
                        MUTED
                    }))
                    .fill(if selected { AMBER } else { CARD_ALT })
                    .stroke(Stroke::new(1.0_f32, if selected { AMBER } else { BORDER }))
                    .corner_radius(6)
                    .min_size(Vec2::new(0.0, 22.0));
                    if ui.add(b).clicked() {
                        system.set_perturbation(p);
                    }
                }
            });
            if system.perturbation != Perturbation::None {
                param_slider(
                    ui,
                    "Amplitud de la perturbación",
                    "d",
                    &mut system.perturbation_amplitude,
                    0.1..=10.0,
                    "",
                    false,
                );
                if system.perturbation == Perturbation::Sine {
                    param_slider(
                        ui,
                        "Frecuencia de la perturbación",
                        "f_d",
                        &mut system.perturbation_frequency,
                        0.05..=8.0,
                        "Hz",
                        true,
                    );
                }
                if system.perturbation == Perturbation::Impulse {
                    if ui
                        .add_sized(
                            [ui.available_width(), 26.0],
                            Button::new(
                                RichText::new("⚡ Perturbar")
                                    .font(semi(10.0))
                                    .color(BG_DEEP),
                            )
                            .fill(AMBER)
                            .corner_radius(6),
                        )
                        .clicked()
                    {
                        system.trigger_perturbation();
                    }
                }
            }
        },
    );

    drive_editor(ui, &mut system.drive, Lab::Pendulum);

    match system.mode {
        PendulumMode::Simple => {
            section_card(ui, "Parámetros del péndulo", None, |ui| {
                param_slider(ui, "Masa", "m", &mut system.mass, 0.1..=8.0, "kg", false);
                param_slider(
                    ui,
                    "Longitud",
                    "L",
                    &mut system.length,
                    0.1..=3.0,
                    "m",
                    false,
                );
                param_slider(
                    ui,
                    "Gravedad",
                    "g",
                    &mut system.gravity,
                    1.0..=20.0,
                    "m/s²",
                    false,
                );
                param_slider(
                    ui,
                    "Amortiguamiento",
                    "b",
                    &mut system.damping,
                    0.0..=3.0,
                    "N·m·s",
                    false,
                );
            });
        }
        PendulumMode::Inverted => {
            section_card(ui, "Parámetros del carro–péndulo", None, |ui| {
                param_slider(
                    ui,
                    "Masa del carro",
                    "M",
                    &mut system.cart_mass,
                    0.2..=8.0,
                    "kg",
                    false,
                );
                param_slider(
                    ui,
                    "Masa del péndulo",
                    "m",
                    &mut system.pole_mass,
                    0.05..=2.0,
                    "kg",
                    false,
                );
                param_slider(
                    ui,
                    "Longitud del péndulo",
                    "l",
                    &mut system.pole_length,
                    0.1..=1.5,
                    "m",
                    false,
                );
                param_slider(
                    ui,
                    "Fricción del carro",
                    "b_x",
                    &mut system.cart_friction,
                    0.0..=3.0,
                    "N·s/m",
                    false,
                );
                param_slider(
                    ui,
                    "Fricción del pivote",
                    "b_θ",
                    &mut system.pole_friction,
                    0.0..=1.0,
                    "N·m·s",
                    false,
                );
            });
        }
    }

    control_editor(ui, &mut system.sim.control, GREEN);
    ui.add_space(4.0);
    if ui
        .add_sized(
            [ui.available_width(), 30.0],
            Button::new(
                RichText::new("↺ Reiniciar simulación")
                    .size(11.0)
                    .color(TEXT_SOFT),
            )
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_STRONG)),
        )
        .clicked()
    {
        system.reset();
    }
    ui.add_space(2.0);
    ui.label(RichText::new(system.description()).size(9.0).color(FAINT));
}
