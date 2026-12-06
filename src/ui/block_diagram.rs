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
use crate::math::{fmt_num, fmt_poly};
use crate::systems::sensors::{SensorConfig, SensorKind};
use crate::systems::Lab;
use crate::theme::*;

pub fn draw_tab(
    ui: &mut Ui,
    lab: Lab,
    analysis: &Analysis,
    control: &ControlConfig,
    closed: Option<&ClosedLoopAnalysis>,
    sensor: &mut SensorConfig,
) {
    egui::ScrollArea::vertical()
        .id_salt("block-diagram-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            header(ui, lab, analysis, control, sensor);
            ui.add_space(8.0);
            open_loop_card(ui, lab, analysis);
            ui.add_space(8.0);
            closed_loop_card(ui, lab, control, closed, sensor);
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
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Diagrama de bloques")
                    .font(semi(17.0))
                    .color(TEXT),
            );
            ui.label(
                RichText::new(
                    "Lazo abierto, lazo cerrado y biblioteca de sensores genéricos. Diseño vectorial original.",
                )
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

fn open_loop_card(ui: &mut Ui, lab: Lab, analysis: &Analysis) {
    card(
        ui,
        "Lazo abierto",
        "La excitación entra directamente en la planta. No hay realimentación.",
        |ui| {
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 192.0), Sense::hover());
            draw_open_loop(ui, rect, lab, analysis);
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
                info_chip(ui, "Entrada", lab.input_name(), CYAN);
                info_chip(ui, "Salida", lab.output_name(), ACCENT);
                if let Some(dc) = analysis.metrics.dc_gain {
                    info_chip(ui, "Ganancia DC", &fmt_num(dc), AMBER);
                }
                info_chip(
                    ui,
                    "Estabilidad",
                    if analysis.metrics.stable {
                        "estable"
                    } else {
                        "inestable"
                    },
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

fn closed_loop_card(
    ui: &mut Ui,
    lab: Lab,
    control: &ControlConfig,
    closed: Option<&ClosedLoopAnalysis>,
    sensor: &SensorConfig,
) {
    card(
        ui,
        "Lazo cerrado",
        "Referencia, comparador, controlador, planta y sensor en la realimentación.",
        |ui| {
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 286.0), Sense::hover());
            draw_closed_loop(ui, rect, lab, control, sensor);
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
                if let Some(closed) = closed {
                    badge(
                        ui,
                        if closed.stable() {
                            "● LAZO ESTABLE"
                        } else {
                            "● LAZO INESTABLE"
                        },
                        if closed.stable() { GREEN } else { CORAL },
                        if closed.stable() {
                            GREEN.gamma_multiply(0.08)
                        } else {
                            CORAL.gamma_multiply(0.08)
                        },
                    );
                    if let Some(pm) = closed.phase_margin_deg {
                        info_chip(ui, "Margen fase (H=1)", &format!("{pm:.1}°"), CYAN);
                    }
                    if let Some(gm) = closed.gain_margin_db {
                        info_chip(ui, "Margen ganancia (H=1)", &format!("{gm:.1} dB"), VIOLET);
                    }
                } else {
                    info_chip(ui, "Controlador", control.mode.label(), MUTED);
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
            let columns: usize = if width > 920.0 { 3 } else { 2 };
            let gap = 7.0;
            let card_w = ((width - (columns as f32 - 1.0) * gap) / columns as f32).max(210.0);
            for row_start in (0..SensorKind::ALL.len()).step_by(columns) {
                ui.horizontal(|ui| {
                    for &kind in SensorKind::ALL.iter().skip(row_start).take(columns) {
                        let selected = sensor.kind == kind;
                        let response = sensor_card(ui, kind, lab, selected, card_w);
                        if response.clicked() {
                            sensor.select(kind);
                        }
                        ui.add_space(gap);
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
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(sensor.kind.label())
                                .font(semi(12.0))
                                .color(TEXT),
                        );
                        badge(ui, sensor.kind.short(), VIOLET, VIOLET_DEEP);
                        if sensor.kind.recommended_for(lab) {
                            badge(ui, "RECOMENDADO", GREEN, GREEN.gamma_multiply(0.08));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "mide {} · salida {}",
                                    sensor.kind.variable(),
                                    sensor.kind.output_unit()
                                ))
                                .font(FontId::new(8.7, egui::FontFamily::Monospace))
                                .color(FAINT),
                            );
                        });
                    });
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

fn draw_open_loop(ui: &mut Ui, rect: Rect, lab: Lab, analysis: &Analysis) {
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
    let src = Rect::from_center_size(egui::pos2(left + 62.0, cy), Vec2::new(116.0, 58.0));
    let plant = Rect::from_center_size(
        egui::pos2(rect.center().x + 18.0, cy),
        Vec2::new(196.0, 78.0),
    );
    let out = Rect::from_center_size(egui::pos2(right - 62.0, cy), Vec2::new(116.0, 58.0));

    block(
        &painter,
        src,
        "Excitación",
        lab.input_name(),
        &format!("u(t) · {}", lab.input_unit()),
        CYAN,
    );
    block(
        &painter,
        plant,
        "Planta",
        lab.subtitle(),
        "P(s)",
        AMBER,
    );
    block(
        &painter,
        out,
        "Salida",
        lab.output_name(),
        &format!("y(t) · {}", lab.output_unit()),
        ACCENT,
    );
    arrow(
        &painter,
        src.right_center() + Vec2::new(6.0, 0.0),
        plant.left_center() - Vec2::new(6.0, 0.0),
        TEXT_SOFT,
    );
    arrow(
        &painter,
        plant.right_center() + Vec2::new(6.0, 0.0),
        out.left_center() - Vec2::new(6.0, 0.0),
        TEXT_SOFT,
    );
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

fn draw_closed_loop(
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
    let controller = Rect::from_center_size(
        egui::pos2(left + 0.36 * width, cy),
        Vec2::new(128.0, 60.0),
    );
    let plant = Rect::from_center_size(
        egui::pos2(left + 0.61 * width, cy),
        Vec2::new(152.0, 66.0),
    );
    let sensor_rect = Rect::from_center_size(
        egui::pos2(left + 0.61 * width, feedback_y),
        Vec2::new(152.0, 46.0),
    );
    let tap = egui::pos2(plant.right() + 34.0, cy);
    let out = Rect::from_center_size(
        egui::pos2(right - 48.0, cy),
        Vec2::new(88.0, 50.0),
    );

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
    block(
        &painter,
        plant,
        "Planta",
        lab.short(),
        "P(s)",
        AMBER,
    );
    block(
        &painter,
        out,
        "Salida",
        lab.output_name(),
        "y(t)",
        GREEN,
    );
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

fn block(
    painter: &egui::Painter,
    rect: Rect,
    title: &str,
    subtitle: &str,
    formula: &str,
    color: Color32,
) {
    painter.rect_filled(rect, CornerRadius::same(9), CARD_ALT);
    painter.rect_filled(
        Rect::from_min_size(rect.min + Vec2::new(9.0, 8.0), Vec2::new(18.0, 2.0)),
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
            painter.line_segment(
                [egui::pos2(rect.left(), c.y - s * 0.4), c],
                stroke,
            );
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
                    vec![
                        tip,
                        tip - Vec2::new(5.0, 2.5),
                        tip - Vec2::new(5.0, -2.5),
                    ],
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
                    [
                        egui::pos2(x, c.y - 4.0),
                        egui::pos2(x + 2.0, c.y + 4.0),
                    ],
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
    Frame::new()
        .fill(color.gamma_multiply(0.07))
        .corner_radius(20)
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.28)))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).font(semi(8.5)).color(MUTED));
                ui.label(
                    RichText::new(value)
                        .font(FontId::new(8.6, egui::FontFamily::Monospace))
                        .color(color),
                );
            });
        });
}

fn card(ui: &mut Ui, title: &str, subtitle: &str, body: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(CARD)
        .corner_radius(12)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).font(semi(13.2)).color(TEXT));
                ui.label(RichText::new(subtitle).size(9.0).color(MUTED));
            });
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
    }
}
