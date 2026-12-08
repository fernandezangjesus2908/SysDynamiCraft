//! Vista global **Osciloscopio y control**.
//!
//! Coloca dos osciloscopios grandes en la misma pantalla: uno con la respuesta
//! de la planta excitada en lazo abierto y otro con la simulación activa del
//! lazo de control. La simulación activa es exactamente la que ya existe en
//! **Sistemas dinámicos**; el lazo abierto se ejecuta en una réplica espejo.

use eframe::egui::{
    self, Align, Align2, Button, Color32, CornerRadius, FontId, Layout, Rect, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};

use crate::control::{ControlConfig, ControlMode};
use crate::i18n::t;
use crate::systems::{Lab, Trace};
use crate::theme::*;
use crate::ui::plotting::{self, LargeScopeStyle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeLayout {
    SideBySide,
    Stacked,
}

#[derive(Clone, Debug)]
pub struct ScopeSettings {
    pub layout: ScopeLayout,
    pub show_output: bool,
    pub show_effort: bool,
}

impl Default for ScopeSettings {
    fn default() -> Self {
        Self {
            layout: ScopeLayout::SideBySide,
            show_output: true,
            show_effort: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ScopeAction {
    pub enable_pid: bool,
}

pub struct ScopeWorkspace<'a> {
    pub lab: Lab,
    pub open_trace: &'a Trace,
    pub control_trace: &'a Trace,
    pub control: &'a ControlConfig,
    pub playing: &'a mut bool,
    pub history: &'a mut Option<f64>,
    pub time_window: &'a mut f64,
    pub show_reference: &'a mut bool,
    pub settings: &'a mut ScopeSettings,
    pub open_dc_gain: f64,
}

pub fn draw_workspace(ui: &mut Ui, workspace: ScopeWorkspace<'_>) -> ScopeAction {
    let mut action = ScopeAction::default();
    let ScopeWorkspace {
        lab,
        open_trace,
        control_trace,
        control,
        playing,
        history,
        time_window,
        show_reference,
        settings,
        open_dc_gain,
    } = workspace;

    let t_end = open_trace
        .t
        .last()
        .copied()
        .unwrap_or(0.0)
        .max(control_trace.t.last().copied().unwrap_or(0.0))
        .max(0.1);

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(t("Osciloscopio y control"))
                    .font(semi(17.0))
                    .color(TEXT),
            );
            ui.label(
                RichText::new(t(
                    "Lazo abierto y lazo de control ejecutándose a la vez sobre la misma planta y la misma excitación.",
                ))
                .size(9.8)
                .color(MUTED),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if toggle_chip(
                ui,
                t(if settings.layout == ScopeLayout::SideBySide {
                    "Lado a lado"
                } else {
                    "Apilado"
                }),
                true,
                CYAN,
            )
            .clicked()
            {
                settings.layout = match settings.layout {
                    ScopeLayout::SideBySide => ScopeLayout::Stacked,
                    ScopeLayout::Stacked => ScopeLayout::SideBySide,
                };
            }
            ui.label(RichText::new(t("DISTRIBUCIÓN")).font(semi(8.2)).color(FAINT));
        });
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("VENTANA")).font(semi(8.2)).color(FAINT));
        for (label, value) in [("4 s", 4.0), ("8 s", 8.0), ("16 s", 16.0)] {
            let active = (*time_window - value).abs() < 0.1;
            let b = Button::new(RichText::new(label).font(mono(8.4)).color(if active {
                BG_DEEP
            } else {
                MUTED
            }))
            .fill(if active { ACCENT } else { CARD_ALT })
            .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
            .corner_radius(5)
            .min_size(Vec2::new(32.0, 20.0));
            if ui.add(b).clicked() {
                *time_window = value;
            }
        }
        ui.add_space(5.0);
        if toggle_chip(ui, t("Salida"), settings.show_output, ACCENT).clicked() {
            settings.show_output = !settings.show_output;
        }
        if toggle_chip(ui, t("Entrada / referencia"), *show_reference, AMBER).clicked() {
            *show_reference = !*show_reference;
        }
        if toggle_chip(ui, t("Esfuerzo"), settings.show_effort, CORAL).clicked() {
            settings.show_effort = !settings.show_effort;
        }
        ui.label(
            RichText::new(t("· la configuración es un espejo de Sistemas dinámicos"))
                .size(8.8)
                .color(FAINT),
        );
    });
    ui.add_space(4.0);
    let mut history_active = history.is_some();
    ui.horizontal_wrapped(|ui| {
        if toggle_chip(ui, "◀ HISTORIAL", history_active, AMBER).clicked() {
            if history_active {
                *history = None;
                *playing = true;
            } else {
                *playing = false;
                *history = Some(t_end);
            }
            history_active = !history_active;
        }
        if history_active {
            if let Some(selected) = history.as_mut() {
                let mut value = *selected;
                let slider = egui::Slider::new(&mut value, 0.0..=t_end)
                    .show_value(false)
                    .trailing_fill(true);
                if ui
                    .add_sized(
                        Vec2::new((ui.available_width() * 0.34).clamp(110.0, 260.0), 18.0),
                        slider,
                    )
                    .changed()
                {
                    *playing = false;
                    *selected = value;
                }
                ui.label(RichText::new("t =").font(mono(8.6)).color(AMBER));
                let mut exact = *selected;
                let dv = egui::DragValue::new(&mut exact)
                    .speed(0.01)
                    .range(0.0..=t_end)
                    .fixed_decimals(3)
                    .suffix(" s");
                if ui.add_sized(Vec2::new(86.0, 18.0), dv).changed() {
                    *playing = false;
                    *selected = exact;
                }
                if ui
                    .add(
                        Button::new(
                            RichText::new(t("Volver a vivo"))
                                .font(semi(8.6))
                                .color(BG_DEEP),
                        )
                        .fill(GREEN)
                        .corner_radius(5)
                        .min_size(Vec2::new(0.0, 20.0)),
                    )
                    .clicked()
                {
                    *history = None;
                    *playing = true;
                    history_active = false;
                }
                ui.label(
                    RichText::new(t("el instante elegido queda en el centro del scope"))
                        .size(8.2)
                        .color(FAINT),
                );
            }
        } else {
            ui.label(
                RichText::new(t("pausa y elige un instante para revisar la traza"))
                    .size(8.2)
                    .color(FAINT),
            );
        }
    });
    ui.add_space(7.0);

    let width = ui.available_width();
    let height = ui.available_height();
    let gap = 10.0;
    let side_by_side = settings.layout == ScopeLayout::SideBySide
        && width >= 780.0
        && height < width * 0.82
        && height >= 300.0;
    let open_card = if side_by_side {
        Rect::from_min_size(ui.cursor().min, Vec2::new((width - gap) * 0.5, height))
    } else {
        Rect::from_min_size(ui.cursor().min, Vec2::new(width, (height - gap) * 0.5))
    };
    let control_card = if side_by_side {
        Rect::from_min_size(
            egui::pos2(open_card.right() + gap, open_card.top()),
            Vec2::new(open_card.width(), height),
        )
    } else {
        Rect::from_min_size(
            egui::pos2(open_card.left(), open_card.bottom() + gap),
            Vec2::new(width, open_card.height()),
        )
    };
    ui.allocate_space(Vec2::new(width, height));

    let closed_loop = control.is_closed_loop();
    let t_end = open_trace
        .t
        .last()
        .copied()
        .unwrap_or(0.0)
        .max(control_trace.t.last().copied().unwrap_or(0.0));
    let open_style = LargeScopeStyle {
        lab,
        window: *time_window,
        time_end: t_end,
        center: *history,
        dc_gain: open_dc_gain,
        show_reference: *show_reference,
        show_output: settings.show_output,
        show_effort: false,
        reference_name: t("Entrada"),
    };
    draw_scope_card(
        ui,
        open_card,
        t("Lazo abierto"),
        t("Planta excitada directamente · réplica espejo en tiempo real"),
        t("ABIERTO"),
        ACCENT,
        open_trace,
        &open_style,
        *playing,
        false,
        None,
    );

    let control_style = LargeScopeStyle {
        lab,
        window: *time_window,
        time_end: t_end,
        center: *history,
        dc_gain: if closed_loop { 1.0 } else { open_dc_gain },
        show_reference: *show_reference,
        show_output: settings.show_output,
        show_effort: settings.show_effort && closed_loop,
        reference_name: t(if closed_loop {
            "Referencia"
        } else {
            "Excitación"
        }),
    };
    let subtitle = if closed_loop {
        format!(
            "{} · {}",
            control.mode.label(),
            t("lazo cerrado con realimentación unitaria")
        )
    } else if control.mode == ControlMode::Off {
        t("Sin controlador: la planta sigue la excitación").to_string()
    } else {
        t("Lazo de control").to_string()
    };
    let note = if closed_loop {
        None
    } else {
        Some(t(
            "El controlador está en lazo abierto. Activa PID o adelanto/atraso para ver el esfuerzo de control y cerrar el lazo.",
        ))
    };
    if draw_scope_card(
        ui,
        control_card,
        t("Lazo de control"),
        &subtitle,
        if closed_loop {
            control.mode.short()
        } else {
            t("SIN CONTROL")
        },
        if closed_loop { AMBER } else { MUTED },
        control_trace,
        &control_style,
        *playing,
        !closed_loop,
        note,
    ) {
        action.enable_pid = true;
    }

    action
}

#[allow(clippy::too_many_arguments)]
fn draw_scope_card(
    ui: &mut Ui,
    rect: Rect,
    title: &str,
    subtitle: &str,
    badge_text: &str,
    accent: Color32,
    trace: &Trace,
    style: &LargeScopeStyle<'_>,
    playing: bool,
    allow_enable: bool,
    note: Option<&str>,
) -> bool {
    paint_card(ui.painter(), rect, CARD, BORDER);
    let inner = rect.shrink(13.0);
    let mut enable_clicked = false;

    ui.painter().text(
        egui::pos2(inner.left(), inner.top() + 2.0),
        Align2::LEFT_TOP,
        title,
        semi(13.2),
        TEXT,
    );
    ui.painter().circle_filled(
        egui::pos2(inner.left() + 3.0, inner.top() + 27.0),
        3.0,
        accent,
    );
    ui.painter().text(
        egui::pos2(inner.left() + 12.0, inner.top() + 27.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::new(8.7, egui::FontFamily::Monospace),
        MUTED,
    );

    let badge_color = if playing { GREEN } else { MUTED };
    ui.painter().text(
        egui::pos2(inner.right() - 4.0, inner.top() + 2.0),
        Align2::RIGHT_TOP,
        t(if playing {
            "● EN VIVO"
        } else {
            "● EN PAUSA"
        }),
        semi(8.6),
        badge_color,
    );
    ui.painter().text(
        egui::pos2(inner.right() - 4.0, inner.top() + 16.0),
        Align2::RIGHT_TOP,
        badge_text,
        FontId::new(8.4, egui::FontFamily::Monospace),
        accent,
    );

    let mut button_rect = Rect::NOTHING;
    if allow_enable {
        button_rect = Rect::from_min_size(
            egui::pos2(inner.right() - 92.0, inner.top() + 24.0),
            Vec2::new(92.0, 22.0),
        );
        let response = ui.interact(
            button_rect,
            ui.id().with(("scope-enable-pid", title)),
            Sense::click(),
        );
        let fill = if response.hovered() {
            ACCENT
        } else {
            ACCENT_DEEP
        };
        ui.painter()
            .rect_filled(button_rect, CornerRadius::same(6), fill);
        ui.painter().rect_stroke(
            button_rect,
            CornerRadius::same(6),
            Stroke::new(1.0_f32, ACCENT_DARK),
            StrokeKind::Inside,
        );
        ui.painter().text(
            button_rect.center(),
            Align2::CENTER_CENTER,
            t("Activar PID"),
            semi(8.8),
            if response.hovered() { BG_DEEP } else { ACCENT },
        );
        if response.clicked() {
            enable_clicked = true;
        }
    }

    // Leyenda de señales.
    let legend_y = inner.top() + 46.0;
    let mut x = inner.left();
    if style.show_output {
        x = legend(ui, x, legend_y, ACCENT, t("Salida"));
    }
    if style.show_reference {
        x = legend(ui, x, legend_y, AMBER, style.reference_name);
    }
    if style.show_effort {
        let _ = legend(ui, x, legend_y, CORAL, t("u de control"));
    }

    let bottom_pad = if note.is_some() { 38.0 } else { 12.0 };
    let plot_rect = Rect::from_min_max(
        egui::pos2(inner.left(), inner.top() + 57.0),
        egui::pos2(inner.right(), inner.bottom() - bottom_pad),
    );
    if plot_rect.width() < 40.0 || plot_rect.height() < 40.0 {
        return enable_clicked;
    }
    let response = ui.interact(
        plot_rect,
        ui.id().with(("large-scope", title)),
        Sense::hover(),
    );
    plotting::draw_large_scope(ui, plot_rect, trace, style, &response);
    if trace.is_empty() {
        ui.painter().text(
            plot_rect.center(),
            Align2::CENTER_CENTER,
            t("adquiriendo datos…"),
            FontId::new(10.0, egui::FontFamily::Monospace),
            FAINT,
        );
    }

    if let Some(note) = note {
        let note_rect = Rect::from_min_max(
            egui::pos2(inner.left(), inner.bottom() - 32.0),
            egui::pos2(
                if allow_enable {
                    button_rect.left() - 8.0
                } else {
                    inner.right()
                },
                inner.bottom(),
            ),
        );
        let galley = ui.painter().layout(
            note.to_string(),
            FontId::new(8.8, egui::FontFamily::Proportional),
            FAINT,
            note_rect.width().max(60.0),
        );
        ui.painter()
            .galley(note_rect.left_top() + Vec2::new(0.0, 2.0), galley, FAINT);
    }

    enable_clicked
}

fn legend(ui: &mut Ui, x: f32, y: f32, color: Color32, text: &str) -> f32 {
    ui.painter()
        .circle_filled(egui::pos2(x + 3.0, y), 3.0, color);
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        FontId::new(8.6, egui::FontFamily::Monospace),
        color,
    );
    ui.painter()
        .galley(egui::pos2(x + 10.0, y - 6.0), galley.clone(), color);
    x + 16.0 + galley.size().x
}

fn toggle_chip(ui: &mut Ui, text: &str, active: bool, color: Color32) -> egui::Response {
    let response = ui.add(
        Button::new(RichText::new(text).font(semi(8.8)).color(if active {
            BG_DEEP
        } else {
            MUTED
        }))
        .fill(if active { color } else { CARD_ALT })
        .stroke(Stroke::new(1.0_f32, if active { color } else { BORDER }))
        .corner_radius(6)
        .min_size(Vec2::new(0.0, 20.0)),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_workspace_renders_with_empty_traces() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        crate::theme::apply_style(&ctx);
        let open_trace = Trace::default();
        let control_trace = Trace::default();
        let control = ControlConfig::default();
        let mut time_window = 8.0;
        let mut show_reference = true;
        let mut playing = true;
        let mut history = None;
        let mut settings = ScopeSettings::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1200.0, 700.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                draw_workspace(
                    ui,
                    ScopeWorkspace {
                        lab: Lab::Rlc,
                        open_trace: &open_trace,
                        control_trace: &control_trace,
                        control: &control,
                        playing: &mut playing,
                        history: &mut history,
                        time_window: &mut time_window,
                        show_reference: &mut show_reference,
                        settings: &mut settings,
                        open_dc_gain: 1.0,
                    },
                );
            });
        });
        assert!(!output.shapes.is_empty());
    }
}
