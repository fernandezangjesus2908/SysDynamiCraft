//! Vista global **Diagrama de bloques**.
//!
//! Todos los diagramas se dibujan con formas vectoriales de egui. No se usan
//! capturas, logos, plantillas ni assets de herramientas comerciales.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Rect, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};

use crate::analysis::Analysis;
use crate::control::{ClosedLoopAnalysis, ControlConfig};
use crate::i18n::t;
use crate::math::{fmt_num, fmt_poly, Poly, TransferFunction};
use crate::systems::sensors::{SensorConfig, SensorKind};
use crate::systems::{Lab, Trace, Waveform, DEFAULT_TS};
use crate::theme::*;

#[allow(clippy::too_many_arguments)]
pub fn draw_tab(
    ui: &mut Ui,
    lab: Lab,
    analysis: &Analysis,
    control: &ControlConfig,
    closed: Option<&ClosedLoopAnalysis>,
    sensor: &mut SensorConfig,
    waveform: Waveform,
    trace: &Trace,
    visit: u64,
) {
    egui::ScrollArea::vertical()
        .id_salt(("block-diagram-scroll", visit))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            header(ui, lab, analysis, control, sensor);
            ui.add_space(8.0);
            open_loop_card(ui, lab, analysis, waveform);
            ui.add_space(8.0);
            closed_loop_card(ui, lab, control, closed, sensor, waveform, trace);
            ui.add_space(8.0);
            sensor_library(ui, lab, sensor);
            ui.add_space(10.0);
        });
}

fn header(
    ui: &mut Ui,
    lab: Lab,
    analysis: &Analysis,
    control: &ControlConfig,
    sensor: &SensorConfig,
) {
    let narrow = ui.available_width() < 640.0;
    if narrow {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(t("Diagrama de bloques"))
                    .font(semi(17.0))
                    .color(TEXT),
            );
            ui.label(
                RichText::new(t(
                    "Lazo abierto, lazo cerrado y biblioteca de sensores genéricos. Diseño vectorial original.",
                ))
                .size(9.8)
                .color(MUTED),
            );
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            header_badges(ui, lab, analysis, control, sensor);
        });
    } else {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(t("Diagrama de bloques"))
                        .font(semi(17.0))
                        .color(TEXT),
                );
                ui.label(
                    RichText::new(t(
                        "Lazo abierto, lazo cerrado y biblioteca de sensores genéricos. Diseño vectorial original.",
                    ))
                    .size(9.8)
                    .color(MUTED),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                badge(
                    ui,
                    &format!("SENSOR · {}", sensor.kind.short()),
                    VIOLET,
                    VIOLET_DEEP,
                );
                badge(ui, control.mode.short(), ACCENT, ACCENT_DEEP);
                badge(
                    ui,
                    &format!("ORDEN {}", analysis.order()),
                    CYAN,
                    CYAN_DEEP,
                );
                badge(ui, lab.short(), lab_color(lab), lab_color(lab).gamma_multiply(0.08));
            });
        });
    }
}

fn header_badges(
    ui: &mut Ui,
    lab: Lab,
    analysis: &Analysis,
    control: &ControlConfig,
    sensor: &SensorConfig,
) {
    badge(
        ui,
        lab.short(),
        lab_color(lab),
        lab_color(lab).gamma_multiply(0.08),
    );
    badge(ui, &format!("ORDEN {}", analysis.order()), CYAN, CYAN_DEEP);
    badge(ui, control.mode.short(), ACCENT, ACCENT_DEEP);
    badge(
        ui,
        &format!("SENSOR · {}", sensor.kind.short()),
        VIOLET,
        VIOLET_DEEP,
    );
}

fn open_loop_card(ui: &mut Ui, lab: Lab, analysis: &Analysis, waveform: Waveform) {
    card(
        ui,
        "Lazo abierto",
        "La excitación entra directamente en la planta. No hay realimentación.",
        |ui| {
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 196.0), Sense::hover());
            draw_open_loop(ui, rect, lab, analysis, waveform);
            ui.add_space(4.0);
            formula_box(
                ui,
                &format!(
                    "Y(s) = P(s) · U(s)      P(s) = [ {} ] / [ {} ]",
                    fmt_poly(&analysis.tf.num, "s"),
                    fmt_poly(&analysis.tf.den, "s")
                ),
                ACCENT,
            );
            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                info_chip(ui, t("Entrada"), lab.input_name(), CYAN);
                info_chip(ui, t("Salida"), lab.output_name(), ACCENT);
                if let Some(dc) = analysis.metrics.dc_gain {
                    info_chip(ui, t("Ganancia DC"), &fmt_num(dc), AMBER);
                }
                info_chip(
                    ui,
                    t("Estabilidad"),
                    t(if analysis.metrics.stable {
                        "estable"
                    } else {
                        "inestable"
                    }),
                    if analysis.metrics.stable {
                        GREEN
                    } else {
                        CORAL
                    },
                );
            });
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn closed_loop_card(
    ui: &mut Ui,
    lab: Lab,
    control: &ControlConfig,
    closed: Option<&ClosedLoopAnalysis>,
    sensor: &SensorConfig,
    waveform: Waveform,
    trace: &Trace,
) {
    card(
        ui,
        "Lazo cerrado",
        "Referencia, comparador, controlador, planta y sensor en la realimentación.",
        |ui| {
            let (custom_plant, custom_closed) =
                draw_closed_loop(ui, lab, control, sensor, waveform, trace);
            let effective_closed = custom_closed.as_ref().or(closed);
            ui.add_space(4.0);
            let controller = if control.is_closed_loop() {
                control
                    .controller_tf()
                    .map(|tf| {
                        format!(
                            "C(s) = [ {} ] / [ {} ]",
                            fmt_poly(&tf.num, "s"),
                            fmt_poly(&tf.den, "s")
                        )
                    })
                    .unwrap_or_else(|| "C(s) = 0".to_string())
            } else {
                "C(s) = 1  ·  sin controlador activo".to_string()
            };
            formula_box(ui, &controller, ACCENT);
            if let Some(plant) = &custom_plant {
                ui.add_space(3.0);
                formula_box(
                    ui,
                    &format!(
                        "P(s) editada = [ {} ] / [ {} ]",
                        fmt_poly(&plant.num, "s"),
                        fmt_poly(&plant.den, "s")
                    ),
                    AMBER,
                );
            }
            ui.add_space(3.0);
            formula_box(
                ui,
                &format!(
                    "L_s(s) = C(s)·P(s)·H_s(s)      T_s(s) = C(s)·P(s) / (1 + C(s)·P(s)·H_s(s))      {}",
                    sensor.formula()
                ),
                AMBER,
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new(
                    "H_s(s) es el sensor seleccionado. El análisis de la pestaña Control usa realimentación unitaria (H_s=1).",
                )
                .size(8.8)
                .color(FAINT),
            );
            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(closed) = effective_closed {
                    badge(
                        ui,
                        t(if closed.stable() {
                            "● LAZO ESTABLE"
                        } else {
                            "● LAZO INESTABLE"
                        }),
                        if closed.stable() { GREEN } else { CORAL },
                        if closed.stable() {
                            GREEN.gamma_multiply(0.08)
                        } else {
                            CORAL.gamma_multiply(0.08)
                        },
                    );
                    if let Some(pm) = closed.phase_margin_deg {
                        info_chip(ui, t("Margen fase (H=1)"), &format!("{pm:.1}°"), CYAN);
                    }
                    if let Some(gm) = closed.gain_margin_db {
                        info_chip(
                            ui,
                            t("Margen ganancia (H=1)"),
                            &format!("{gm:.1} dB"),
                            VIOLET,
                        );
                    }
                } else {
                    info_chip(ui, t("Controlador"), control.mode.label(), MUTED);
                }
            });
        },
    );
}

fn sensor_library(ui: &mut Ui, lab: Lab, sensor: &mut SensorConfig) {
    card(
        ui,
        "Sensores genéricos",
        "Selecciona el bloque de realimentación. Nombres técnicos genéricos e iconos vectoriales originales.",
        |ui| {
            let width = ui.available_width();
            // En pantallas de móvil una sola columna evita que las tarjetas
            // fuercen un ancho mayor que el panel y recorten el contenido.
            let columns: usize = if width > 920.0 {
                3
            } else if width > 520.0 {
                2
            } else {
                1
            };
            let gap = 7.0;
            let card_w = (width - (columns as f32 - 1.0) * gap) / columns as f32;
            for row_start in (0..SensorKind::ALL.len()).step_by(columns) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for &kind in SensorKind::ALL.iter().skip(row_start).take(columns) {
                        let selected = sensor.kind == kind;
                        let response = sensor_card(ui, kind, lab, selected, card_w);
                        if response.clicked() {
                            sensor.select(kind);
                        }
                    }
                });
                ui.add_space(gap);
            }

            ui.add_space(3.0);
            Frame::new()
                .fill(CARD_ALT)
                .corner_radius(10)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .inner_margin(egui::Margin::same(11))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(sensor.kind.label())
                                .font(semi(12.0))
                                .color(TEXT),
                        );
                        badge(ui, sensor.kind.short(), VIOLET, VIOLET_DEEP);
                        if sensor.kind.recommended_for(lab) {
                            badge(ui, "RECOMENDADO", GREEN, GREEN.gamma_multiply(0.08));
                        }
                    });
                    ui.label(
                        RichText::new(format!(
                            "mide {} · salida {}",
                            sensor.kind.variable(),
                            sensor.kind.output_unit()
                        ))
                        .font(FontId::new(8.7, egui::FontFamily::Monospace))
                        .color(FAINT),
                    );
                    ui.add_space(3.0);
                    formula_box(ui, &sensor.formula(), VIOLET);
                    if sensor.kind.needs_dynamics() {
                        ui.add_space(3.0);
                        param_slider(
                            ui,
                            "Ganancia del sensor",
                            "K_s",
                            &mut sensor.gain,
                            0.001..=100.0,
                            sensor.kind.output_unit(),
                            true,
                        );
                        param_slider(
                            ui,
                            "Constante de tiempo",
                            "τ_s",
                            &mut sensor.tau,
                            0.000001..=5.0,
                            "s",
                            true,
                        );
                        if let Some(bw) = sensor.bandwidth_hz() {
                            info_chip(ui, "Ancho de banda", &format!("{bw:.2} Hz"), CYAN);
                        }
                    }
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(sensor.kind.note())
                            .size(9.1)
                            .color(MUTED),
                    );
                    ui.label(
                        RichText::new(
                            "Biblioteca didáctica: no se incluyen marcas, datasheets ni recursos de terceros.",
                        )
                        .size(8.5)
                        .color(FAINT),
                    );
                });
        },
    );
}

fn sensor_card(
    ui: &mut Ui,
    kind: SensorKind,
    lab: Lab,
    selected: bool,
    width: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 66.0), Sense::click());
    let hovered = response.hovered();
    let border = if selected {
        VIOLET
    } else if hovered {
        BORDER_STRONG
    } else {
        BORDER
    };
    paint_card(
        ui.painter(),
        rect,
        if selected { CARD_STRONG } else { CARD },
        border,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let icon_rect = Rect::from_min_size(rect.min + Vec2::new(9.0, 13.0), Vec2::splat(34.0));
    ui.painter()
        .rect_filled(icon_rect, CornerRadius::same(8), VIOLET_DEEP);
    draw_sensor_icon(ui.painter(), icon_rect.shrink(8.0), kind, VIOLET);
    ui.painter().text(
        rect.min + Vec2::new(52.0, 10.0),
        Align2::LEFT_TOP,
        kind.label(),
        semi(9.8),
        if selected { TEXT } else { TEXT_SOFT },
    );
    ui.painter().text(
        rect.min + Vec2::new(52.0, 27.0),
        Align2::LEFT_TOP,
        kind.model_short(),
        FontId::new(8.3, egui::FontFamily::Monospace),
        VIOLET,
    );
    ui.painter().text(
        rect.min + Vec2::new(52.0, 43.0),
        Align2::LEFT_TOP,
        kind.variable(),
        FontId::new(8.1, egui::FontFamily::Proportional),
        MUTED,
    );
    if kind.recommended_for(lab) {
        ui.painter().text(
            rect.right_top() + Vec2::new(-8.0, 8.0),
            Align2::RIGHT_TOP,
            "★",
            FontId::new(10.0, egui::FontFamily::Proportional),
            AMBER,
        );
    }
    response.on_hover_text(kind.note())
}

fn draw_open_loop(ui: &mut Ui, rect: Rect, lab: Lab, analysis: &Analysis, waveform: Waveform) {
    let time = ui.input(|i| i.time) as f32;
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(9), BG_DEEP);
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0_f32, BORDER),
        StrokeKind::Inside,
    );

    // Retícula discreta para dar profundidad sin imitar ninguna herramienta.
    let step = 34.0;
    let mut x = rect.left();
    while x < rect.right() {
        painter.line_segment(
            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
            Stroke::new(1.0_f32, GRID),
        );
        x += step;
    }
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            Stroke::new(1.0_f32, GRID),
        );
        y += step;
    }

    let cy = rect.center().y;
    let left = rect.left() + 24.0;
    let right = rect.right() - 24.0;
    // En paneles estrechos los bloques de tamaño fijo se montaban unos sobre
    // otros; reducimos solo el ancho para conservar la altura de los textos.
    let narrow = rect.width() < 520.0;
    let (src_w, plant_w, out_w, side_off, plant_off) = if narrow {
        (80.0, 120.0, 80.0, 44.0, 0.0)
    } else {
        (116.0, 196.0, 116.0, 62.0, 18.0)
    };
    let src = Rect::from_center_size(egui::pos2(left + side_off, cy), Vec2::new(src_w, 58.0));
    let plant = Rect::from_center_size(
        egui::pos2(rect.center().x + plant_off, cy),
        Vec2::new(plant_w, 78.0),
    );
    let out = Rect::from_center_size(egui::pos2(right - side_off, cy), Vec2::new(out_w, 58.0));

    block(
        &painter,
        src,
        "Excitación",
        lab.input_name(),
        &format!("u(t) · {}", lab.input_unit()),
        CYAN,
    );
    block(&painter, plant, "Planta", lab.subtitle(), "P(s)", AMBER);
    block(
        &painter,
        out,
        "Salida",
        lab.output_name(),
        &format!("y(t) · {}", lab.output_unit()),
        ACCENT,
    );
    let u_from = src.right_center() + Vec2::new(6.0, 0.0);
    let u_to = plant.left_center() - Vec2::new(6.0, 0.0);
    let y_from = plant.right_center() + Vec2::new(6.0, 0.0);
    let y_to = out.left_center() - Vec2::new(6.0, 0.0);
    arrow(&painter, u_from, u_to, TEXT_SOFT);
    arrow(&painter, y_from, y_to, TEXT_SOFT);
    let f = (time * 0.5) % 1.0;
    painter.circle_filled(u_from + (u_to - u_from) * f, 2.2, CYAN);
    painter.circle_filled(y_from + (y_to - y_from) * ((f + 0.35) % 1.0), 2.2, ACCENT);
    painter.text(
        egui::pos2((src.right() + plant.left()) * 0.5, cy - 9.0),
        Align2::CENTER_BOTTOM,
        "u(t)",
        FontId::new(8.8, egui::FontFamily::Monospace),
        CYAN,
    );
    painter.text(
        egui::pos2((plant.right() + out.left()) * 0.5, cy - 9.0),
        Align2::CENTER_BOTTOM,
        "y(t)",
        FontId::new(8.8, egui::FontFamily::Monospace),
        ACCENT,
    );
    draw_scrolling_wave(
        &painter,
        Rect::from_min_max(
            egui::pos2(src.left() + 10.0, src.bottom() - 16.0),
            egui::pos2(src.right() - 10.0, src.bottom() - 6.0),
        ),
        waveform,
        time,
        CYAN,
    );
    draw_scrolling_wave(
        &painter,
        Rect::from_min_max(
            egui::pos2(plant.left() + 12.0, plant.bottom() - 16.0),
            egui::pos2(plant.right() - 12.0, plant.bottom() - 6.0),
        ),
        Waveform::Sine,
        time * 0.8,
        AMBER,
    );
    painter.text(
        rect.left_top() + Vec2::new(12.0, 10.0),
        Align2::LEFT_TOP,
        "PLANTA SIN REALIMENTACIÓN",
        semi(8.0),
        FAINT,
    );
    painter.text(
        rect.right_top() + Vec2::new(-12.0, 10.0),
        Align2::RIGHT_TOP,
        format!("orden {} · RK4 6 kHz", analysis.order()),
        FontId::new(8.0, egui::FontFamily::Monospace),
        FAINT,
    );
}

fn draw_closed_loop_old(
    ui: &mut Ui,
    rect: Rect,
    lab: Lab,
    control: &ControlConfig,
    sensor: &SensorConfig,
) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(9), BG_DEEP);
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0_f32, BORDER),
        StrokeKind::Inside,
    );
    let step = 34.0;
    let mut x = rect.left();
    while x < rect.right() {
        painter.line_segment(
            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
            Stroke::new(1.0_f32, GRID),
        );
        x += step;
    }
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            Stroke::new(1.0_f32, GRID),
        );
        y += step;
    }

    let cy = rect.top() + 83.0;
    let feedback_y = rect.bottom() - 55.0;
    let left = rect.left() + 22.0;
    let right = rect.right() - 22.0;
    let width = right - left;
    let sum_c = egui::pos2(left + 126.0, cy);
    let src = Rect::from_center_size(egui::pos2(left + 48.0, cy), Vec2::new(86.0, 54.0));
    let controller =
        Rect::from_center_size(egui::pos2(left + 0.36 * width, cy), Vec2::new(128.0, 60.0));
    let plant = Rect::from_center_size(egui::pos2(left + 0.61 * width, cy), Vec2::new(152.0, 66.0));
    let sensor_rect = Rect::from_center_size(
        egui::pos2(left + 0.61 * width, feedback_y),
        Vec2::new(152.0, 46.0),
    );
    let tap = egui::pos2(plant.right() + 34.0, cy);
    let out = Rect::from_center_size(egui::pos2(right - 48.0, cy), Vec2::new(88.0, 50.0));

    block(
        &painter,
        src,
        "Referencia",
        "r(t)",
        &format!("consigna · {}", lab.output_unit()),
        CYAN,
    );
    summing_junction(&painter, sum_c, 18.0);
    block(
        &painter,
        controller,
        "Controlador",
        control.mode.label(),
        "C(s)",
        ACCENT,
    );
    block(&painter, plant, "Planta", lab.short(), "P(s)", AMBER);
    block(&painter, out, "Salida", lab.output_name(), "y(t)", GREEN);
    block(
        &painter,
        sensor_rect,
        "Sensor",
        sensor.kind.label(),
        "H_s(s)",
        VIOLET,
    );

    // Camino directo.
    arrow(
        &painter,
        src.right_center() + Vec2::new(4.0, 0.0),
        egui::pos2(sum_c.x - 18.0, cy),
        TEXT_SOFT,
    );
    arrow(
        &painter,
        egui::pos2(sum_c.x + 18.0, cy),
        controller.left_center() - Vec2::new(5.0, 0.0),
        TEXT_SOFT,
    );
    arrow(
        &painter,
        controller.right_center() + Vec2::new(5.0, 0.0),
        plant.left_center() - Vec2::new(5.0, 0.0),
        TEXT_SOFT,
    );
    arrow(
        &painter,
        plant.right_center() + Vec2::new(5.0, 0.0),
        out.left_center() - Vec2::new(5.0, 0.0),
        TEXT_SOFT,
    );
    junction(&painter, tap, AMBER);

    // Realimentación por el sensor.
    painter.line_segment(
        [egui::pos2(tap.x, cy), egui::pos2(tap.x, feedback_y)],
        Stroke::new(1.5_f32, VIOLET),
    );
    arrow(
        &painter,
        egui::pos2(tap.x, feedback_y),
        sensor_rect.right_center() + Vec2::new(4.0, 0.0),
        VIOLET,
    );
    arrow(
        &painter,
        sensor_rect.left_center() - Vec2::new(4.0, 0.0),
        egui::pos2(sum_c.x, feedback_y),
        VIOLET,
    );
    arrow(
        &painter,
        egui::pos2(sum_c.x, feedback_y),
        egui::pos2(sum_c.x, sum_c.y + 18.0),
        VIOLET,
    );

    // Etiquetas de señales.
    painter.text(
        egui::pos2((sum_c.x + 18.0 + controller.left()) * 0.5, cy - 9.0),
        Align2::CENTER_BOTTOM,
        "e(t)",
        FontId::new(8.8, egui::FontFamily::Monospace),
        ACCENT,
    );
    painter.text(
        egui::pos2((controller.right() + plant.left()) * 0.5, cy - 9.0),
        Align2::CENTER_BOTTOM,
        "u(t)",
        FontId::new(8.8, egui::FontFamily::Monospace),
        CORAL,
    );
    painter.text(
        egui::pos2((plant.right() + out.left()) * 0.5, cy - 9.0),
        Align2::CENTER_BOTTOM,
        "y(t)",
        FontId::new(8.8, egui::FontFamily::Monospace),
        GREEN,
    );
    painter.text(
        egui::pos2(sensor_rect.left() - 7.0, feedback_y - 10.0),
        Align2::RIGHT_BOTTOM,
        "y_m(t)",
        FontId::new(8.6, egui::FontFamily::Monospace),
        VIOLET,
    );
    painter.text(
        egui::pos2(sum_c.x - 15.0, sum_c.y + 26.0),
        Align2::CENTER_CENTER,
        "−",
        FontId::new(13.0, egui::FontFamily::Monospace),
        VIOLET,
    );
    painter.text(
        rect.left_top() + Vec2::new(12.0, 10.0),
        Align2::LEFT_TOP,
        "REALIMENTACIÓN CON SENSOR",
        semi(8.0),
        FAINT,
    );
    painter.text(
        rect.right_top() + Vec2::new(-12.0, 10.0),
        Align2::RIGHT_TOP,
        sensor.kind.model_short(),
        FontId::new(8.0, egui::FontFamily::Monospace),
        VIOLET,
    );
}

// ---------------------------------------------------------------------------
// Lienzo interactivo del lazo cerrado
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum NodeKind {
    Source,
    Sum,
    Controller,
    Plant,
    Sensor,
    Output,
    Gain,
    Integrator,
    Derivative,
    Scope,
}

impl NodeKind {
    const BASE: [Self; 6] = [
        Self::Source,
        Self::Sum,
        Self::Controller,
        Self::Plant,
        Self::Sensor,
        Self::Output,
    ];
    const LIBRARY: [Self; 5] = [
        Self::Sum,
        Self::Gain,
        Self::Integrator,
        Self::Derivative,
        Self::Scope,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Source => t("Referencia"),
            Self::Sum => t("Suma"),
            Self::Controller => t("Controlador"),
            Self::Plant => t("Planta"),
            Self::Sensor => t("Sensor"),
            Self::Output => t("Salida"),
            Self::Gain => t("Ganancia"),
            Self::Integrator => t("Integrador"),
            Self::Derivative => t("Derivador"),
            Self::Scope => t("Registro"),
        }
    }

    fn color(self) -> Color32 {
        match self {
            Self::Source => CYAN,
            Self::Sum => TEXT_SOFT,
            Self::Controller => ACCENT,
            Self::Plant => AMBER,
            Self::Sensor => VIOLET,
            Self::Output => GREEN,
            Self::Gain => CORAL,
            Self::Integrator => CYAN,
            Self::Derivative => VIOLET,
            Self::Scope => GREEN,
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            Self::Source => "∿",
            Self::Sum => "",
            Self::Controller => "C",
            Self::Plant => "P",
            Self::Sensor => "H",
            Self::Output => "→",
            Self::Gain => "K",
            Self::Integrator => "∫",
            Self::Derivative => "d",
            Self::Scope => "◎",
        }
    }

    fn size(self) -> Vec2 {
        match self {
            Self::Source => Vec2::new(104.0, 60.0),
            Self::Sum => Vec2::splat(38.0),
            Self::Controller => Vec2::new(136.0, 64.0),
            Self::Plant => Vec2::new(164.0, 70.0),
            Self::Sensor => Vec2::new(154.0, 48.0),
            Self::Output => Vec2::new(92.0, 52.0),
            Self::Gain | Self::Integrator | Self::Derivative => Vec2::new(110.0, 58.0),
            Self::Scope => Vec2::new(120.0, 64.0),
        }
    }

    fn ports(self) -> &'static [PortSide] {
        match self {
            Self::Sum => &[PortSide::In, PortSide::InMinus, PortSide::Out],
            Self::Output => &[PortSide::In],
            _ => &[PortSide::In, PortSide::Out],
        }
    }
}

#[derive(Clone, Debug)]
struct DiagramNode {
    id: u32,
    kind: NodeKind,
    center: egui::Pos2,
}

impl DiagramNode {
    fn rect(&self) -> Rect {
        Rect::from_center_size(self.center, self.kind.size())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PortSide {
    In,
    InMinus,
    Out,
}

impl PortSide {
    fn index(self) -> usize {
        match self {
            Self::In => 0,
            Self::InMinus => 1,
            Self::Out => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PortId {
    node: u32,
    side: PortSide,
}

#[derive(Clone)]
struct DiagramState {
    nodes: Vec<DiagramNode>,
    initialized: bool,
    canvas_origin: Option<egui::Pos2>,
    next_id: u32,
    links: Vec<(PortId, PortId)>,
    pending: Option<PortId>,
    num_text: String,
    den_text: String,
    custom: Option<TransferFunction>,
    custom_key: u64,
    custom_closed: Option<ClosedLoopAnalysis>,
}

impl Default for DiagramState {
    fn default() -> Self {
        let port = |node, side| PortId { node, side };
        Self {
            nodes: Vec::new(),
            initialized: false,
            canvas_origin: None,
            next_id: 6,
            links: vec![
                (port(0, PortSide::Out), port(1, PortSide::In)),
                (port(1, PortSide::Out), port(2, PortSide::In)),
                (port(2, PortSide::Out), port(3, PortSide::In)),
                (port(3, PortSide::Out), port(5, PortSide::In)),
                (port(3, PortSide::Out), port(4, PortSide::In)),
                (port(4, PortSide::Out), port(1, PortSide::InMinus)),
            ],
            pending: None,
            num_text: String::new(),
            den_text: String::new(),
            custom: None,
            custom_key: 0,
            custom_closed: None,
        }
    }
}

fn seed_nodes(canvas: Rect) -> Vec<DiagramNode> {
    let cy = canvas.top() + 84.0;
    let feedback_y = canvas.top() + 196.0;
    let left = canvas.left() + 24.0;
    let right = canvas.right() - 24.0;
    let width = (right - left).max(560.0);
    let positions = [
        egui::pos2(left + 52.0, cy),
        egui::pos2(left + 132.0, cy),
        egui::pos2(left + 0.35 * width, cy),
        egui::pos2(left + 0.62 * width, cy),
        egui::pos2(left + 0.62 * width + 44.0, feedback_y),
        egui::pos2(right - 52.0, cy),
    ];
    NodeKind::BASE
        .iter()
        .zip(positions)
        .enumerate()
        .map(|(id, (kind, center))| DiagramNode {
            id: id as u32,
            kind: *kind,
            center,
        })
        .collect()
}

fn ensure_nodes(state: &mut DiagramState, canvas: Rect) {
    if !state.initialized {
        state.nodes = seed_nodes(canvas);
        state.initialized = true;
        state.canvas_origin = Some(canvas.min);
    } else if let Some(prev_origin) = state.canvas_origin {
        // Las posiciones de los nodos están en coordenadas de pantalla: si el
        // área de scroll vertical u horizontal desplaza el lienzo, trasladamos
        // todos los bloques junto con el origen del lienzo.
        let delta = canvas.min - prev_origin;
        if delta != Vec2::ZERO {
            for node in &mut state.nodes {
                node.center += delta;
            }
        }
        state.canvas_origin = Some(canvas.min);
    } else {
        state.canvas_origin = Some(canvas.min);
    }
}

fn clamp_node_center(center: egui::Pos2, size: Vec2, canvas: Rect) -> egui::Pos2 {
    let half = size * 0.5;
    let bounds = canvas.shrink(6.0);
    egui::pos2(
        center
            .x
            .clamp(bounds.left() + half.x, bounds.right() - half.x),
        center
            .y
            .clamp(bounds.top() + half.y, bounds.bottom() - half.y),
    )
}

fn add_node(state: &mut DiagramState, kind: NodeKind, canvas: Rect, at: Option<egui::Pos2>) -> u32 {
    let center = at.unwrap_or_else(|| {
        let n = state.nodes.len() as f32;
        canvas.center() + Vec2::new(((n % 3.0) - 1.0) * 150.0, 54.0 + (n / 3.0) * 26.0)
    });
    let id = state.next_id;
    state.next_id += 1;
    state.nodes.push(DiagramNode {
        id,
        kind,
        center: clamp_node_center(center, kind.size(), canvas),
    });
    id
}

/// Elimina un nodo del diagrama junto con todos sus enlaces, de modo que no
/// queden conexiones huérfanas apuntando a un nodo inexistente.
fn remove_diagram_node(state: &mut DiagramState, node_id: u32) {
    state.nodes.retain(|node| node.id != node_id);
    state
        .links
        .retain(|(from, to)| from.node != node_id && to.node != node_id);
    if state.pending.is_some_and(|port| port.node == node_id) {
        state.pending = None;
    }
}

fn port_position(kind: NodeKind, side: PortSide, rect: Rect) -> egui::Pos2 {
    match (kind, side) {
        (NodeKind::Sum, PortSide::In) => egui::pos2(rect.left(), rect.center().y - 7.0),
        (NodeKind::Sum, PortSide::InMinus) => egui::pos2(rect.center().x, rect.bottom()),
        (NodeKind::Sum, PortSide::Out) => egui::pos2(rect.right(), rect.center().y),
        // El sensor vive en el camino de realimentación: entra por la derecha
        // y sale por la izquierda.
        (NodeKind::Sensor, PortSide::In) => rect.right_center(),
        (NodeKind::Sensor, PortSide::Out) => rect.left_center(),
        (_, PortSide::In) | (_, PortSide::InMinus) => rect.left_center(),
        (_, PortSide::Out) => rect.right_center(),
    }
}

fn port_dir(kind: NodeKind, side: PortSide) -> Vec2 {
    match (kind, side) {
        (NodeKind::Sum, PortSide::In) => Vec2::new(-1.0, 0.0),
        (NodeKind::Sum, PortSide::InMinus) => Vec2::new(0.0, 1.0),
        (NodeKind::Sensor, PortSide::In) => Vec2::new(1.0, 0.0),
        (_, PortSide::In) | (_, PortSide::InMinus) => Vec2::new(-1.0, 0.0),
        (_, PortSide::Out) => Vec2::new(1.0, 0.0),
    }
}

fn route(
    from: egui::Pos2,
    to: egui::Pos2,
    from_kind: NodeKind,
    from_side: PortSide,
    to_kind: NodeKind,
    to_side: PortSide,
) -> Vec<egui::Pos2> {
    // Salida y entrada con un pequeño tramo recto en la dirección del puerto:
    // así el cable siempre nace y muere perpendicular a la caja y el trazado
    // ortogonal queda limpio aunque se arrastren los bloques.
    let a = from + port_dir(from_kind, from_side) * 15.0;
    let b = to + port_dir(to_kind, to_side) * 15.0;
    let mut path = vec![from, a];
    if (a.y - b.y).abs() < 0.5 {
        path.push(b);
    } else if (a.x - b.x).abs() < 0.5 {
        // Sin desplazamiento horizontal: un único tramo vertical.
        path.push(b);
    } else {
        let mid_x = (a.x + b.x) * 0.5;
        path.push(egui::pos2(mid_x, a.y));
        path.push(egui::pos2(mid_x, b.y));
        path.push(b);
    }
    path.push(to);
    path.dedup_by(|p, q| (*p - *q).length() < 0.5);
    path
}

fn polyline_point(path: &[egui::Pos2], fraction: f32) -> egui::Pos2 {
    let total: f32 = path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let mut target = total * fraction.clamp(0.0, 1.0);
    for pair in path.windows(2) {
        let segment = (pair[1] - pair[0]).length();
        if target <= segment || segment < 1e-6 {
            let f = if segment > 1e-6 {
                target / segment
            } else {
                0.0
            };
            return pair[0] + (pair[1] - pair[0]) * f;
        }
        target -= segment;
    }
    *path.last().unwrap_or(&egui::Pos2::ZERO)
}

fn draw_wire(painter: &egui::Painter, path: &[egui::Pos2], color: Color32) {
    // Cable rígido: tramos rectos y gruesos, sin partículas móviles.
    for pair in path.windows(2) {
        painter.line_segment(
            [pair[0], pair[1]],
            Stroke::new(2.4_f32, color.gamma_multiply(0.82)),
        );
    }
    if path.len() >= 2 {
        let a = path[path.len() - 2];
        let b = path[path.len() - 1];
        let delta = b - a;
        if delta.length() > 2.0 {
            let dir = delta.normalized();
            let normal = Vec2::new(-dir.y, dir.x);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    b,
                    b - dir * 9.0 + normal * 4.6,
                    b - dir * 9.0 - normal * 4.6,
                ],
                color,
                Stroke::NONE,
            ));
        }
    }
}

fn draw_scrolling_wave(
    painter: &egui::Painter,
    rect: Rect,
    waveform: Waveform,
    time: f32,
    color: Color32,
) {
    if rect.width() < 8.0 || rect.height() < 3.0 {
        return;
    }
    let mut points = Vec::with_capacity(48);
    for i in 0..48 {
        let f = i as f32 / 47.0;
        let phase = (f * 2.0 - time * 0.55).rem_euclid(1.0);
        let value = match waveform {
            Waveform::Step => {
                if phase < 0.5 {
                    -0.6
                } else {
                    0.6
                }
            }
            Waveform::Sine => (phase * std::f32::consts::TAU).sin() * 0.7,
            Waveform::Square => {
                if phase < 0.5 {
                    0.7
                } else {
                    -0.7
                }
            }
            Waveform::Triangle => (1.0 - 4.0 * (phase - 0.5).abs()) * 0.7,
        };
        points.push(egui::pos2(
            rect.left() + f * rect.width(),
            rect.center().y - value * rect.height() * 0.5,
        ));
    }
    painter.add(egui::Shape::line(
        points,
        Stroke::new(1.0_f32, color.gamma_multiply(0.85)),
    ));
}

fn draw_sparkline(painter: &egui::Painter, rect: Rect, values: &[f64], color: Color32) {
    if rect.width() < 8.0 || values.len() < 2 {
        return;
    }
    let start = values.len().saturating_sub(140);
    let values = &values[start..];
    let max = values.iter().fold(1e-9_f64, |acc, v| acc.max(v.abs())) as f32;
    let mut points = Vec::with_capacity(values.len());
    for (i, v) in values.iter().enumerate() {
        let x = rect.left() + rect.width() * i as f32 / (values.len().max(2) - 1) as f32;
        let y = rect.center().y - (*v as f32 / max) * rect.height() * 0.42;
        points.push(egui::pos2(x, y));
    }
    painter.add(egui::Shape::line(points, Stroke::new(1.0_f32, color)));
}

fn draw_summing_node(painter: &egui::Painter, rect: Rect) {
    let center = rect.center();
    let radius = rect.width() * 0.5;
    painter.circle_filled(center, radius, CARD_ALT);
    painter.circle_stroke(center, radius, Stroke::new(1.8_f32, TEXT_SOFT));
    painter.line_segment(
        [
            egui::pos2(center.x - radius * 0.45, center.y),
            egui::pos2(center.x + radius * 0.45, center.y),
        ],
        Stroke::new(1.6_f32, TEXT_SOFT),
    );
    painter.line_segment(
        [
            egui::pos2(center.x, center.y - radius * 0.45),
            egui::pos2(center.x, center.y + radius * 0.45),
        ],
        Stroke::new(1.6_f32, TEXT_SOFT),
    );
    // Solo se marca la entrada negativa de realimentación; el signo "+" de la
    // entrada directa se sobreentiende y recargaba el símbolo.
    painter.text(
        egui::pos2(center.x - 7.0, rect.bottom() - 5.0),
        Align2::CENTER_CENTER,
        "−",
        FontId::new(9.0, egui::FontFamily::Monospace),
        VIOLET,
    );
}

fn draw_node(
    painter: &egui::Painter,
    rect: Rect,
    kind: NodeKind,
    lab: Lab,
    control: &ControlConfig,
    sensor: &SensorConfig,
    waveform: Waveform,
    trace: &Trace,
    time: f32,
    custom_active: bool,
) {
    if kind == NodeKind::Sum {
        draw_summing_node(painter, rect);
        return;
    }
    let color = kind.color();
    painter.rect_filled(
        rect.translate(Vec2::new(0.0, 3.0)),
        CornerRadius::same(10),
        Color32::from_black_alpha(55),
    );
    painter.rect_filled(rect, CornerRadius::same(10), CARD_ALT);
    painter.line_segment(
        [
            egui::pos2(rect.left() + 14.0, rect.top() + 1.0),
            egui::pos2(rect.right() - 14.0, rect.top() + 1.0),
        ],
        Stroke::new(1.0_f32, Color32::from_white_alpha(9)),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, color.gamma_multiply(0.5)),
        StrokeKind::Inside,
    );
    painter.rect_filled(
        Rect::from_min_size(rect.min + Vec2::new(10.0, 9.0), Vec2::new(22.0, 2.5)),
        CornerRadius::same(2),
        color,
    );
    painter.text(
        rect.right_top() + Vec2::new(-11.0, 11.0),
        Align2::RIGHT_TOP,
        kind.glyph(),
        FontId::new(10.0, egui::FontFamily::Monospace),
        color.gamma_multiply(0.85),
    );

    let (title, subtitle, formula) = match kind {
        NodeKind::Source => (t("Referencia"), "r(t)", t("consigna")),
        NodeKind::Controller => (t("Controlador"), control.mode.label(), "C(s)"),
        NodeKind::Plant => (
            t("Planta"),
            lab.short(),
            if custom_active {
                "P(s) · editada"
            } else {
                "P(s)"
            },
        ),
        NodeKind::Sensor => (t("Sensor"), sensor.kind.short(), "H_s(s)"),
        NodeKind::Output => (t("Salida"), lab.output_name(), "y(t)"),
        NodeKind::Gain => (t("Ganancia"), "K", "K"),
        NodeKind::Integrator => (t("Integrador"), "1/s", "∫ e dt"),
        NodeKind::Derivative => (t("Derivador"), "s", "d/dt"),
        NodeKind::Scope => (t("Registro"), "señal", "y(t)"),
        NodeKind::Sum => ("", "", ""),
    };
    painter.text(
        egui::pos2(rect.center().x, rect.center().y - 15.0),
        Align2::CENTER_CENTER,
        title,
        semi(10.4),
        TEXT,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.center().y + 1.0),
        Align2::CENTER_CENTER,
        subtitle,
        FontId::new(8.3, egui::FontFamily::Monospace),
        color,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.center().y + 15.0),
        Align2::CENTER_CENTER,
        formula,
        FontId::new(8.0, egui::FontFamily::Monospace),
        MUTED,
    );

    // Micro-animación dentro de cada bloque.
    let wave_rect = Rect::from_min_max(
        egui::pos2(rect.left() + 10.0, rect.bottom() - 17.0),
        egui::pos2(rect.right() - 10.0, rect.bottom() - 6.0),
    );
    match kind {
        NodeKind::Source => draw_scrolling_wave(painter, wave_rect, waveform, time, CYAN),
        NodeKind::Plant => draw_sparkline(painter, wave_rect, &trace.output, AMBER),
        NodeKind::Controller => {
            let n = 14;
            for k in 0..n {
                let f = k as f32 / (n - 1) as f32;
                let amp = ((f * 3.0 - time * 0.9).rem_euclid(1.0) * std::f32::consts::TAU)
                    .sin()
                    .abs();
                let x = wave_rect.left() + f * wave_rect.width();
                let h = 2.0 + amp * wave_rect.height() * 0.8;
                painter.line_segment(
                    [
                        egui::pos2(x, wave_rect.bottom()),
                        egui::pos2(x, wave_rect.bottom() - h),
                    ],
                    Stroke::new(1.2_f32, ACCENT.gamma_multiply(0.75)),
                );
            }
        }
        NodeKind::Sensor => {
            draw_scrolling_wave(painter, wave_rect, Waveform::Sine, time * 1.3, VIOLET)
        }
        NodeKind::Integrator => {
            draw_scrolling_wave(painter, wave_rect, Waveform::Triangle, time * 0.8, CYAN)
        }
        NodeKind::Derivative => {
            draw_scrolling_wave(painter, wave_rect, Waveform::Square, time * 1.1, VIOLET)
        }
        NodeKind::Scope => draw_sparkline(painter, wave_rect, &trace.output, GREEN),
        _ => {}
    }
}

fn draw_mini_scope(ui: &Ui, rect: Rect, values: &[f64], color: Color32, title: &str, active: bool) {
    if rect.width() < 60.0 || rect.height() < 34.0 {
        return;
    }
    let painter = ui.painter_at(rect);
    // Canal alfa: el fondo de la retícula del lienzo se transparenta.
    painter.rect_filled(
        rect,
        CornerRadius::same(9),
        Color32::from_rgba_unmultiplied(10, 16, 22, 160),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(
            1.0_f32,
            color.gamma_multiply(if active { 0.55 } else { 0.22 }),
        ),
        StrokeKind::Inside,
    );
    let plot = Rect::from_min_max(
        egui::pos2(rect.left() + 9.0, rect.top() + 17.0),
        egui::pos2(rect.right() - 9.0, rect.bottom() - 7.0),
    );
    for k in 1..4 {
        let f = k as f32 / 4.0;
        painter.line_segment(
            [
                egui::pos2(plot.left(), plot.top() + plot.height() * f),
                egui::pos2(plot.right(), plot.top() + plot.height() * f),
            ],
            Stroke::new(1.0_f32, GRID),
        );
        painter.line_segment(
            [
                egui::pos2(plot.left() + plot.width() * f, plot.top()),
                egui::pos2(plot.left() + plot.width() * f, plot.bottom()),
            ],
            Stroke::new(1.0_f32, GRID),
        );
    }
    painter.text(
        egui::pos2(rect.left() + 9.0, rect.top() + 5.0),
        Align2::LEFT_TOP,
        title,
        FontId::new(8.2, egui::FontFamily::Monospace),
        color.gamma_multiply(0.9),
    );
    if !active {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "conecta el sensor para ver la señal",
            FontId::new(8.2, egui::FontFamily::Proportional),
            FAINT,
        );
        return;
    }
    if values.len() < 2 {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            t("adquiriendo datos…"),
            FontId::new(8.2, egui::FontFamily::Monospace),
            FAINT,
        );
        return;
    }
    let start = values.len().saturating_sub(220);
    let values = &values[start..];
    let max = values.iter().fold(1e-9_f64, |acc, v| acc.max(v.abs())) as f32;
    let mut points = Vec::with_capacity(values.len());
    for (i, v) in values.iter().enumerate() {
        let x = plot.left() + plot.width() * i as f32 / (values.len().max(2) - 1) as f32;
        let y = plot.center().y - (*v as f32 / max) * plot.height() * 0.45;
        points.push(egui::pos2(x, y));
    }
    painter.add(egui::Shape::line(points, Stroke::new(1.2_f32, color)));
}

fn parse_coeffs(text: &str) -> Option<Vec<f64>> {
    let values: Vec<f64> = text
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<f64>().ok())
        .collect::<Option<Vec<_>>>()?;
    if values.is_empty() || values.iter().any(|v| !v.is_finite()) {
        None
    } else {
        Some(values)
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_closed_loop(
    ui: &mut Ui,
    lab: Lab,
    control: &ControlConfig,
    sensor: &SensorConfig,
    waveform: Waveform,
    trace: &Trace,
) -> (Option<TransferFunction>, Option<ClosedLoopAnalysis>) {
    let id = ui.id().with(("closed-loop-editor", lab as usize));
    let time = ui.input(|i| i.time) as f32;
    let mut state = ui
        .data(|data| data.get_temp::<DiagramState>(id))
        .unwrap_or_default();

    // Biblioteca de bloques: se puede pulsar para añadir o arrastrar al
    // lienzo para colocarlo en el punto de suelte.
    let mut requested: Option<NodeKind> = None;
    Frame::new()
        .fill(CARD_ALT)
        .corner_radius(9)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(9, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(t("BIBLIOTECA")).font(semi(8.2)).color(FAINT));
                for kind in NodeKind::LIBRARY {
                    let response = library_chip(ui, kind);
                    if response.clicked() {
                        requested = Some(kind);
                    }
                }
                ui.label(
                    RichText::new(t("arrastra o pulsa para añadir · × para borrar"))
                        .size(8.2)
                        .color(FAINT),
                );
            });
        });
    ui.add_space(6.0);

    // El lienzo conserva la geometría de escritorio (720 px lógicos) y se
    // desplaza en horizontal dentro de paneles estrechos. Así los bloques y
    // sus etiquetas no se recortan ni se montan unos sobre otros en móvil.
    let viewport_width = ui.available_width();
    let canvas_width = viewport_width.max(720.0);
    egui::ScrollArea::horizontal()
        .id_salt(("closed-loop-canvas", lab as usize))
        .max_width(viewport_width)
        .auto_shrink([false, true])
        .scroll_source(egui::scroll_area::ScrollSource {
            scroll_bar: true,
            // En táctil se arrastra para recorrer el lienzo; con ratón el
            // arrastre mueve los bloques y queda la barra de desplazamiento.
            drag: ui.input(|i| i.any_touches()),
            mouse_wheel: false,
        })
        .show(ui, |ui| {
            ui.set_width(canvas_width);
            let width = canvas_width;
            let (rect, canvas_response) =
                ui.allocate_exact_size(Vec2::new(width, 448.0), Sense::hover());
            ensure_nodes(&mut state, rect);
            if let Some(kind) = canvas_response.dnd_release_payload::<NodeKind>() {
                let at = ui.input(|i| i.pointer.interact_pos());
                add_node(&mut state, *kind, rect, at);
            }
            if let Some(kind) = requested {
                add_node(&mut state, kind, rect, None);
            }

            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(9), BG_DEEP);
            painter.rect_stroke(
                rect,
                CornerRadius::same(9),
                Stroke::new(1.0_f32, BORDER),
                StrokeKind::Inside,
            );
            let step = 34.0;
            let mut x = rect.left();
            while x < rect.right() {
                painter.line_segment(
                    [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                    Stroke::new(1.0_f32, GRID),
                );
                x += step;
            }
            let mut y = rect.top();
            while y < rect.bottom() {
                painter.line_segment(
                    [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                    Stroke::new(1.0_f32, GRID),
                );
                y += step;
            }
            painter.text(
                rect.left_top() + Vec2::new(12.0, 10.0),
                Align2::LEFT_TOP,
                t("REALIMENTACIÓN CON SENSOR · arrastra, conecta y edita"),
                semi(8.0),
                FAINT,
            );
            painter.text(
                rect.right_top() + Vec2::new(-12.0, 10.0),
                Align2::RIGHT_TOP,
                sensor.kind.model_short(),
                FontId::new(8.0, egui::FontFamily::Monospace),
                VIOLET,
            );

            // 1. Arrastrar bloques y preparar sus botones de borrado.
            let mut remove_node = None;
            let mut delete_badges: Vec<(Rect, bool)> = Vec::new();
            for node in state.nodes.iter_mut() {
                let node_rect = node.rect();
                let response = ui.interact(
                    node_rect,
                    id.with(("node", node.id)),
                    Sense::click_and_drag(),
                );
                if response.dragged() {
                    node.center = clamp_node_center(
                        node.center + response.drag_delta(),
                        node.kind.size(),
                        rect,
                    );
                }
                if response.hovered() || response.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }
                let badge = Rect::from_center_size(
                    node.rect().right_top() + Vec2::new(-2.0, 2.0),
                    Vec2::splat(18.0),
                );
                let badge_response =
                    ui.interact(badge, id.with(("delete-node", node.id)), Sense::click());
                if badge_response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if badge_response.clicked() {
                    remove_node = Some(node.id);
                }
                if response.hovered() || badge_response.hovered() {
                    delete_badges.push((badge, badge_response.hovered()));
                }
            }
            if let Some(node_id) = remove_node {
                remove_diagram_node(&mut state, node_id);
            }

            let kind_of = |state: &DiagramState, node_id: u32| {
                state
                    .nodes
                    .iter()
                    .find(|node| node.id == node_id)
                    .map(|node| node.kind)
            };
            let rect_of = |state: &DiagramState, node_id: u32| {
                state
                    .nodes
                    .iter()
                    .find(|node| node.id == node_id)
                    .map(|node| node.rect())
            };

            // 2. Puertos y conexiones.
            let mut ports: Vec<(PortId, egui::Pos2)> = Vec::new();
            for node in &state.nodes {
                for side in node.kind.ports() {
                    ports.push((
                        PortId {
                            node: node.id,
                            side: *side,
                        },
                        port_position(node.kind, *side, node.rect()),
                    ));
                }
            }
            for (port, position) in &ports {
                let response = ui.interact(
                    Rect::from_center_size(*position, Vec2::splat(18.0)),
                    id.with(("port", port.node, port.side.index())),
                    Sense::drag(),
                );
                if response.drag_started() {
                    state.pending = Some(*port);
                }
                if response.hovered() || response.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
            if state.pending.is_some() {
                if let (Some(pointer), Some((_, start))) = (
                    ui.input(|i| i.pointer.interact_pos()),
                    ports.iter().find(|(port, _)| Some(*port) == state.pending),
                ) {
                    painter.line_segment([*start, pointer], Stroke::new(2.0_f32, ACCENT));
                }
                if ui.input(|i| i.pointer.any_released()) {
                    let target = ui.input(|i| i.pointer.interact_pos()).and_then(|pointer| {
                        ports
                            .iter()
                            .find(|(_, position)| (*position - pointer).length() < 18.0)
                            .map(|(port, _)| *port)
                    });
                    if let (Some(pending), Some(target)) = (state.pending, target) {
                        if pending.node != target.node {
                            let pair = if pending.side == PortSide::Out
                                && target.side != PortSide::Out
                            {
                                Some((pending, target))
                            } else if target.side == PortSide::Out && pending.side != PortSide::Out
                            {
                                Some((target, pending))
                            } else {
                                None
                            };
                            if let Some((from, to)) = pair {
                                state.links.retain(|(_, existing)| *existing != to);
                                state.links.push((from, to));
                            }
                        }
                    }
                    state.pending = None;
                }
            }

            // 3. Borrar conexiones con el botón que aparece en el centro del cable.
            let mut remove_link = None;
            for (index, (from, to)) in state.links.iter().enumerate() {
                let (Some(from_kind), Some(to_kind), Some(from_rect), Some(to_rect)) = (
                    kind_of(&state, from.node),
                    kind_of(&state, to.node),
                    rect_of(&state, from.node),
                    rect_of(&state, to.node),
                ) else {
                    continue;
                };
                let path = route(
                    port_position(from_kind, from.side, from_rect),
                    port_position(to_kind, to.side, to_rect),
                    from_kind,
                    from.side,
                    to_kind,
                    to.side,
                );
                let middle = polyline_point(&path, 0.5);
                let response = ui.interact(
                    Rect::from_center_size(middle, Vec2::splat(16.0)),
                    id.with(("link", index)),
                    Sense::click(),
                );
                if response.hovered() {
                    painter.circle_filled(middle, 7.0, CORAL_DEEP);
                    painter.text(middle, Align2::CENTER_CENTER, "×", semi(10.0), CORAL);
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if response.clicked() {
                    remove_link = Some(index);
                }
            }
            if let Some(index) = remove_link {
                state.links.remove(index);
            }

            // 4. Cables rígidos y ortogonales.
            for (from, to) in &state.links {
                let (Some(from_kind), Some(to_kind), Some(from_rect), Some(to_rect)) = (
                    kind_of(&state, from.node),
                    kind_of(&state, to.node),
                    rect_of(&state, from.node),
                    rect_of(&state, to.node),
                ) else {
                    continue;
                };
                let path = route(
                    port_position(from_kind, from.side, from_rect),
                    port_position(to_kind, to.side, to_rect),
                    from_kind,
                    from.side,
                    to_kind,
                    to.side,
                );
                draw_wire(&painter, &path, from_kind.color());
            }

            // 5. Bloques.
            let custom_active = state.custom.is_some();
            for node in &state.nodes {
                draw_node(
                    &painter,
                    node.rect(),
                    node.kind,
                    lab,
                    control,
                    sensor,
                    waveform,
                    trace,
                    time,
                    custom_active,
                );
            }

            // 6. Botones de borrado y puertos por encima de los bloques.
            for (badge, hovered) in &delete_badges {
                painter.circle_filled(
                    badge.center(),
                    7.5,
                    if *hovered { CORAL_DEEP } else { BG_DEEP },
                );
                painter.circle_stroke(
                    badge.center(),
                    7.5,
                    Stroke::new(
                        1.0_f32,
                        if *hovered {
                            CORAL
                        } else {
                            BORDER_STRONG.gamma_multiply(0.7)
                        },
                    ),
                );
                painter.text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    "×",
                    semi(9.0),
                    if *hovered { CORAL } else { FAINT },
                );
            }
            for (port, position) in &ports {
                let color = kind_of(&state, port.node)
                    .map(|kind| kind.color())
                    .unwrap_or(TEXT_SOFT);
                painter.circle_filled(*position, 4.8, BG_DEEP);
                painter.circle_stroke(*position, 4.8, Stroke::new(1.6_f32, color));
                painter.circle_filled(*position, 2.2, color);
            }

            // 7. Mini osciloscopios con canal alfa y altura suficiente para leer la
            // señal sin quedar aplastados.
            let sensor_connected = state.links.iter().any(|(from, to)| {
                kind_of(&state, from.node) == Some(NodeKind::Plant)
                    && from.side == PortSide::Out
                    && kind_of(&state, to.node) == Some(NodeKind::Sensor)
                    && to.side == PortSide::In
            });
            let scope_gap = 10.0;
            let scope_w = (rect.width() - 3.0 * 16.0 - scope_gap) * 0.5;
            let scope_h = 116.0;
            let scope_y = rect.bottom() - scope_h - 14.0;
            let pre_rect = Rect::from_min_size(
                egui::pos2(rect.left() + 16.0, scope_y),
                Vec2::new(scope_w, scope_h),
            );
            let post_rect = Rect::from_min_size(
                egui::pos2(pre_rect.right() + scope_gap, scope_y),
                Vec2::new(scope_w, scope_h),
            );
            draw_mini_scope(
                ui,
                pre_rect,
                &trace.output,
                AMBER,
                t("y(t) · salida de planta (pre-realimentación)"),
                true,
            );
            let sensor_signal: Vec<f64> = trace.output.iter().map(|v| v * sensor.gain).collect();
            draw_mini_scope(
                ui,
                post_rect,
                &sensor_signal,
                VIOLET,
                t("y_m(t) · salida del sensor (post-realimentación)"),
                sensor_connected,
            );
        });

    // 8. Editor de la función de transferencia de la planta.
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("P(s)").font(semi(9.6)).color(AMBER));
        ui.add(
            egui::TextEdit::singleline(&mut state.num_text)
                .hint_text("num: 1, 2")
                .desired_width(96.0)
                .font(mono(9.4)),
        );
        ui.add(
            egui::TextEdit::singleline(&mut state.den_text)
                .hint_text("den: 1, 0.8, 1")
                .desired_width(116.0)
                .font(mono(9.4)),
        );
        if ui
            .add(
                egui::Button::new(
                    RichText::new(t("Aplicar P(s)"))
                        .font(semi(9.0))
                        .color(BG_DEEP),
                )
                .fill(AMBER)
                .corner_radius(6)
                .min_size(Vec2::new(0.0, 22.0)),
            )
            .clicked()
        {
            if let (Some(num), Some(den)) =
                (parse_coeffs(&state.num_text), parse_coeffs(&state.den_text))
            {
                if den.iter().any(|v| v.abs() > 1e-12) {
                    let tf = TransferFunction {
                        num: Poly::from_descending(&num),
                        den: Poly::from_descending(&den),
                    };
                    state.custom_key = 0;
                    state.custom = Some(tf);
                }
            }
        }
        if state.custom.is_some()
            && ui
                .add(
                    egui::Button::new(RichText::new(t("Restablecer")).font(semi(9.0)).color(MUTED))
                        .fill(CARD_ALT)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .corner_radius(6)
                        .min_size(Vec2::new(0.0, 22.0)),
                )
                .clicked()
        {
            state.custom = None;
            state.custom_key = 0;
            state.custom_closed = None;
            state.num_text.clear();
            state.den_text.clear();
        }
        ui.label(
            RichText::new(t("edita num/den en potencias descendentes de s"))
                .size(8.4)
                .color(FAINT),
        );
    });

    // Recalcula el lazo cerrado de la P(s) editada solo si cambió el
    // controlador o el tiempo de muestreo.
    if let Some(tf) = state.custom.clone() {
        let key = control.key(&tf, DEFAULT_TS);
        if key != state.custom_key {
            state.custom_key = key;
            state.custom_closed = if control.is_closed_loop() {
                ClosedLoopAnalysis::build(&tf, control, DEFAULT_TS)
            } else {
                None
            };
        }
    }
    let result = (state.custom.clone(), state.custom_closed.clone());
    ui.data_mut(|data| {
        *data.get_temp_mut_or_default::<DiagramState>(id) = state;
    });
    result
}

fn library_chip(ui: &mut Ui, kind: NodeKind) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(kind.label().to_string(), semi(8.4), TEXT_SOFT);
    let pad = Vec2::new(7.0, 3.0);
    let dot_w = 6.0;
    let gap = 5.0;
    let size = Vec2::new(
        pad.x * 2.0 + dot_w + gap + galley.size().x,
        pad.y * 2.0 + galley.size().y.max(dot_w),
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    response.dnd_set_drag_payload(kind);
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(7),
        CARD,
        Stroke::new(1.0_f32, kind.color().gamma_multiply(0.42)),
        StrokeKind::Inside,
    );
    let dot_center = egui::pos2(rect.left() + pad.x + dot_w * 0.5, rect.center().y);
    painter.circle_filled(dot_center, 2.4, kind.color());
    let text_pos = egui::pos2(
        rect.left() + pad.x + dot_w + gap,
        rect.center().y - galley.size().y * 0.5,
    );
    painter.galley(text_pos, galley, TEXT_SOFT);
    response
}

fn block(
    painter: &egui::Painter,
    rect: Rect,
    title: &str,
    subtitle: &str,
    formula: &str,
    color: Color32,
) {
    painter.rect_filled(
        rect.translate(Vec2::new(0.0, 3.0)),
        CornerRadius::same(9),
        Color32::from_black_alpha(50),
    );
    painter.rect_filled(rect, CornerRadius::same(9), CARD_ALT);
    painter.line_segment(
        [
            egui::pos2(rect.left() + 14.0, rect.top() + 1.0),
            egui::pos2(rect.right() - 14.0, rect.top() + 1.0),
        ],
        Stroke::new(1.0_f32, Color32::from_white_alpha(8)),
    );
    painter.rect_filled(
        Rect::from_min_size(rect.min + Vec2::new(9.0, 8.0), Vec2::new(20.0, 2.5)),
        CornerRadius::same(2),
        color,
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0_f32, color.gamma_multiply(0.55)),
        StrokeKind::Inside,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.center().y - 14.0),
        Align2::CENTER_CENTER,
        title,
        semi(10.2),
        TEXT,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.center().y + 1.0),
        Align2::CENTER_CENTER,
        subtitle,
        FontId::new(8.2, egui::FontFamily::Monospace),
        color,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.center().y + 15.0),
        Align2::CENTER_CENTER,
        formula,
        FontId::new(8.0, egui::FontFamily::Monospace),
        MUTED,
    );
}

fn arrow(painter: &egui::Painter, from: egui::Pos2, to: egui::Pos2, color: Color32) {
    let delta = to - from;
    if delta.length() < 2.0 {
        return;
    }
    painter.line_segment([from, to], Stroke::new(1.5_f32, color));
    let dir = delta.normalized();
    let normal = Vec2::new(-dir.y, dir.x);
    let tip = to;
    let base = to - dir * 7.0;
    painter.add(egui::Shape::convex_polygon(
        vec![tip, base + normal * 4.0, base - normal * 4.0],
        color,
        Stroke::NONE,
    ));
}

fn junction(painter: &egui::Painter, pos: egui::Pos2, color: Color32) {
    painter.circle_filled(pos, 3.6, color);
    painter.circle_stroke(pos, 7.0, Stroke::new(1.0_f32, color.gamma_multiply(0.3)));
}

fn summing_junction(painter: &egui::Painter, center: egui::Pos2, radius: f32) {
    painter.circle_filled(center, radius, CARD);
    painter.circle_stroke(center, radius, Stroke::new(1.4_f32, TEXT_SOFT));
    painter.line_segment(
        [
            egui::pos2(center.x - radius * 0.45, center.y),
            egui::pos2(center.x + radius * 0.45, center.y),
        ],
        Stroke::new(1.4_f32, TEXT_SOFT),
    );
    painter.line_segment(
        [
            egui::pos2(center.x, center.y - radius * 0.45),
            egui::pos2(center.x, center.y + radius * 0.45),
        ],
        Stroke::new(1.4_f32, TEXT_SOFT),
    );
}

fn draw_sensor_icon(painter: &egui::Painter, rect: Rect, kind: SensorKind, color: Color32) {
    let c = rect.center();
    let s = rect.width() * 0.5;
    let stroke = Stroke::new(1.4_f32, color);
    match kind {
        SensorKind::Ideal => {
            painter.line_segment(
                [egui::pos2(rect.left(), c.y), egui::pos2(rect.right(), c.y)],
                stroke,
            );
            painter.text(
                egui::pos2(c.x, c.y - 5.0),
                Align2::CENTER_CENTER,
                "1",
                FontId::new(9.0, egui::FontFamily::Monospace),
                color,
            );
        }
        SensorKind::Voltage => {
            let mut pts = Vec::new();
            for i in 0..=16 {
                let f = i as f32 / 16.0;
                pts.push(egui::pos2(
                    rect.left() + f * rect.width(),
                    c.y + (f * std::f32::consts::TAU).sin() * s * 0.45,
                ));
            }
            painter.add(egui::Shape::line(pts, stroke));
        }
        SensorKind::Hall => {
            painter.circle_stroke(c, s * 0.72, stroke);
            painter.text(c, Align2::CENTER_CENTER, "H", semi(9.5), color);
        }
        SensorKind::Encoder => {
            painter.circle_stroke(c, s * 0.75, stroke);
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU;
                painter.line_segment(
                    [
                        egui::pos2(c.x + a.cos() * s * 0.35, c.y + a.sin() * s * 0.35),
                        egui::pos2(c.x + a.cos() * s * 0.7, c.y + a.sin() * s * 0.7),
                    ],
                    stroke,
                );
            }
        }
        SensorKind::Tachometer => {
            painter.circle_stroke(c, s * 0.72, stroke);
            painter.line_segment([c, egui::pos2(c.x + s * 0.42, c.y - s * 0.48)], stroke);
            painter.circle_filled(c, 2.0, color);
        }
        SensorKind::Potentiometer => {
            painter.line_segment(
                [egui::pos2(rect.left(), c.y), egui::pos2(rect.right(), c.y)],
                stroke,
            );
            let mut pts = vec![egui::pos2(rect.left() + 3.0, c.y)];
            for k in 0..4 {
                let x = rect.left() + 5.0 + k as f32 * 5.0;
                pts.push(egui::pos2(x + 2.5, c.y - 5.0));
                pts.push(egui::pos2(x + 5.0, c.y + 5.0));
            }
            pts.push(egui::pos2(rect.right() - 2.0, c.y));
            painter.add(egui::Shape::line(pts, stroke));
            painter.line_segment(
                [
                    egui::pos2(c.x, c.y - s * 0.9),
                    egui::pos2(c.x + s * 0.3, c.y - s * 0.25),
                ],
                stroke,
            );
        }
        SensorKind::Lvdt => {
            painter.line_segment(
                [egui::pos2(rect.left(), c.y), egui::pos2(rect.right(), c.y)],
                stroke,
            );
            for k in 0..3 {
                let x = rect.left() + 5.0 + k as f32 * 8.0;
                painter.circle_stroke(egui::pos2(x, c.y), 3.5, stroke);
            }
            painter.rect_filled(
                Rect::from_center_size(egui::pos2(c.x + s * 0.35, c.y), Vec2::new(5.0, 12.0)),
                CornerRadius::same(1),
                color,
            );
        }
        SensorKind::StrainGauge => {
            let mut pts = vec![egui::pos2(rect.left(), c.y)];
            for k in 0..4 {
                let x = rect.left() + 4.0 + k as f32 * 5.0;
                pts.push(egui::pos2(x + 2.5, c.y - 6.0));
                pts.push(egui::pos2(x + 5.0, c.y + 6.0));
            }
            pts.push(egui::pos2(rect.right(), c.y));
            painter.add(egui::Shape::line(pts, stroke));
        }
        SensorKind::Thermocouple => {
            painter.line_segment([egui::pos2(rect.left(), c.y - s * 0.4), c], stroke);
            painter.line_segment(
                [egui::pos2(rect.right(), c.y - s * 0.4), c],
                Stroke::new(1.4_f32, AMBER),
            );
            painter.circle_filled(c, 3.0, color);
            painter.line_segment(
                [egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x, rect.bottom())],
                stroke,
            );
        }
        SensorKind::Pressure => {
            painter.circle_stroke(c, s * 0.72, stroke);
            painter.line_segment(
                [c, egui::pos2(c.x + s * 0.4, c.y - s * 0.35)],
                Stroke::new(1.8_f32, AMBER),
            );
            painter.text(
                egui::pos2(c.x, c.y + s * 0.3),
                Align2::CENTER_CENTER,
                "p",
                FontId::new(7.8, egui::FontFamily::Proportional),
                color,
            );
        }
        SensorKind::Flow => {
            for k in 0..3 {
                let y = rect.top() + 3.0 + k as f32 * 5.5;
                painter.line_segment(
                    [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                    stroke,
                );
                let tip = egui::pos2(rect.right(), y);
                painter.add(egui::Shape::convex_polygon(
                    vec![tip, tip - Vec2::new(5.0, 2.5), tip - Vec2::new(5.0, -2.5)],
                    color,
                    Stroke::NONE,
                ));
            }
        }
        SensorKind::Accelerometer => {
            painter.line_segment(
                [egui::pos2(rect.left(), c.y), egui::pos2(c.x - 3.0, c.y)],
                stroke,
            );
            for k in 0..4 {
                let x = c.x - 2.0 + k as f32 * 3.0;
                painter.line_segment(
                    [egui::pos2(x, c.y - 4.0), egui::pos2(x + 2.0, c.y + 4.0)],
                    stroke,
                );
            }
            painter.rect_filled(
                Rect::from_min_size(egui::pos2(c.x + 8.0, c.y - 6.0), Vec2::new(10.0, 12.0)),
                CornerRadius::same(2),
                color.gamma_multiply(0.7),
            );
        }
    }
}

fn formula_box(ui: &mut Ui, text: &str, color: Color32) {
    Frame::new()
        .fill(BG_DEEP)
        .corner_radius(7)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(9, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(text)
                    .font(FontId::new(9.6, egui::FontFamily::Monospace))
                    .color(color),
            );
        });
}

fn info_chip(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    let label_galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), semi(8.5), MUTED);
    let value_galley = ui.painter().layout_no_wrap(
        value.to_string(),
        FontId::new(8.6, egui::FontFamily::Monospace),
        color,
    );
    let pad = Vec2::new(8.0, 3.0);
    let gap = 5.0;
    let content_w = label_galley.size().x + gap + value_galley.size().x;
    let content_h = label_galley.size().y.max(value_galley.size().y);
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(content_w, content_h) + pad * 2.0, Sense::hover());
    ui.painter().rect(
        rect,
        CornerRadius::same(20),
        color.gamma_multiply(0.07),
        Stroke::new(1.0_f32, color.gamma_multiply(0.28)),
        StrokeKind::Inside,
    );
    let y_label = rect.center().y - label_galley.size().y * 0.5;
    let y_val = rect.center().y - value_galley.size().y * 0.5;
    let x_label = rect.left() + pad.x;
    let x_val = x_label + label_galley.size().x + gap;
    ui.painter()
        .galley(egui::pos2(x_label, y_label), label_galley, MUTED);
    ui.painter()
        .galley(egui::pos2(x_val, y_val), value_galley, color);
}

fn card(ui: &mut Ui, title: &str, subtitle: &str, body: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(CARD)
        .corner_radius(12)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // En una fila horizontal las etiquetas no se parten, así que un
            // subtítulo largo ensanchaba la tarjeta y recortaba todo el panel
            // en móvil. En estrecho se apila título y subtítulo.
            if ui.available_width() < 620.0 {
                ui.label(RichText::new(t(title)).font(semi(13.2)).color(TEXT));
                ui.label(RichText::new(t(subtitle)).size(9.0).color(MUTED));
            } else {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t(title)).font(semi(13.2)).color(TEXT));
                    ui.label(RichText::new(t(subtitle)).size(9.0).color(MUTED));
                });
            }
            ui.add_space(5.0);
            body(ui);
        });
}

fn lab_color(lab: Lab) -> Color32 {
    match lab {
        Lab::Rlc => ACCENT,
        Lab::Mas => AMBER,
        Lab::Motor => CYAN,
        Lab::Pneumatic => VIOLET,
        Lab::Hydraulic => CORAL,
        Lab::Pendulum => GREEN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_transfer_function_coefficients() {
        assert_eq!(parse_coeffs("1, 0.8; 13.333"), Some(vec![1.0, 0.8, 13.333]));
        assert_eq!(parse_coeffs("  "), None);
        assert_eq!(parse_coeffs("1, nope"), None);
    }

    #[test]
    fn block_diagram_renders_without_panicking() {
        use crate::systems::rlc::RlcSystem;

        let ctx = egui::Context::default();
        install_fonts(&ctx);
        apply_style(&ctx);
        let analysis = RlcSystem::new().model.analysis;
        let control = ControlConfig::default();
        let mut sensor = SensorConfig::default_for(Lab::Rlc);
        let trace = Trace::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1200.0, 900.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                draw_tab(
                    ui,
                    Lab::Rlc,
                    &analysis,
                    &control,
                    None,
                    &mut sensor,
                    Waveform::Sine,
                    &trace,
                    0,
                );
            });
        });
        assert!(!output.shapes.is_empty());
    }

    #[test]
    fn library_adds_dynamic_nodes_with_unique_ids() {
        let canvas = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1200.0, 720.0));
        let mut state = DiagramState::default();
        ensure_nodes(&mut state, canvas);
        let seeded = state.nodes.len();
        assert!(seeded >= 6);

        let first = add_node(&mut state, NodeKind::Integrator, canvas, None);
        let second = add_node(&mut state, NodeKind::Integrator, canvas, None);
        assert_ne!(first, second);
        assert_eq!(state.nodes.len(), seeded + 2);
        assert_eq!(state.nodes.last().map(|n| n.id), Some(second));
        // Los nodos nuevos se limitan al lienzo.
        for node in &state.nodes {
            assert!(canvas.contains_rect(node.rect()));
        }
    }

    #[test]
    fn removing_node_prunes_its_links_and_pending_port() {
        let canvas = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1200.0, 720.0));
        let mut state = DiagramState::default();
        ensure_nodes(&mut state, canvas);
        let source = state.nodes[0].id;
        let extra = add_node(&mut state, NodeKind::Gain, canvas, None);
        state.links.push((
            PortId {
                node: source,
                side: PortSide::Out,
            },
            PortId {
                node: extra,
                side: PortSide::In,
            },
        ));
        state.pending = Some(PortId {
            node: extra,
            side: PortSide::Out,
        });
        let before = state.nodes.len();

        remove_diagram_node(&mut state, extra);

        assert_eq!(state.nodes.len(), before - 1);
        assert!(state.nodes.iter().all(|node| node.id != extra));
        assert!(state
            .links
            .iter()
            .all(|(from, to)| from.node != extra && to.node != extra));
        assert!(state.pending.is_none());
    }
}
