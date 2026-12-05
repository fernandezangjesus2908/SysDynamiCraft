//! Ventana principal e integración de simulación, controles y análisis.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Button, Color32, CornerRadius, Frame, Id, Layout, Margin, Rect,
    RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};

use crate::analysis::Analysis;
use crate::systems::mas::MasSystem;
use crate::systems::motor::MotorSystem;
use crate::systems::rlc::RlcSystem;
use crate::systems::{Lab, Trace};
use crate::theme::*;
use crate::ui::analysis_panel::{draw_analysis_panel, AnalysisView};
use crate::ui::animation;
use crate::ui::controls::draw_controls;
use crate::ui::plotting::{self, ScopeStyle};

const SIM_HZ: f64 = 6000.0;
const SIM_STEP: f64 = 1.0 / SIM_HZ;

pub struct SysDynamicsApp {
    lab: Lab,
    rlc: RlcSystem,
    mas: MasSystem,
    motor: MotorSystem,
    playing: bool,
    speed: f64,
    time_window: f64,
    show_input: bool,
    analysis_view: AnalysisView,
    last_tick: Instant,
    accumulator: f64,
    fps: f32,
    last_order: usize,
    toast: Option<(String, Instant)>,
}

impl SysDynamicsApp {
    pub fn new(cc: &eframe::CreationContext<'_>, lab: Lab) -> Self {
        install_fonts(&cc.egui_ctx);
        apply_style(&cc.egui_ctx);
        let rlc = RlcSystem::new();
        let mas = MasSystem::new();
        let motor = MotorSystem::new();
        let order = rlc.order();
        Self {
            lab,
            rlc,
            mas,
            motor,
            playing: true,
            speed: 1.0,
            time_window: 8.0,
            show_input: true,
            analysis_view: AnalysisView::default(),
            last_tick: Instant::now(),
            accumulator: 0.0,
            fps: 60.0,
            last_order: order,
            toast: None,
        }
    }

    fn active_time(&self) -> f64 {
        match self.lab {
            Lab::Rlc => self.rlc.sim.time,
            Lab::Mas => self.mas.sim.time,
            Lab::Motor => self.motor.sim.time,
        }
    }

    fn active_order(&self) -> usize {
        match self.lab {
            Lab::Rlc => self.rlc.order(),
            Lab::Mas => self.mas.order(),
            Lab::Motor => self.motor.order(),
        }
    }

    fn active_analysis(&self) -> &Analysis {
        match self.lab {
            Lab::Rlc => &self.rlc.model.analysis,
            Lab::Mas => &self.mas.model.analysis,
            Lab::Motor => &self.motor.model.analysis,
        }
    }

    fn active_trace(&self) -> &Trace {
        match self.lab {
            Lab::Rlc => &self.rlc.sim.trace,
            Lab::Mas => &self.mas.sim.trace,
            Lab::Motor => &self.motor.sim.trace,
        }
    }

    fn refresh_active(&mut self) {
        let ts = self.analysis_view.ts;
        match self.lab {
            Lab::Rlc => self.rlc.refresh(ts, false),
            Lab::Mas => self.mas.refresh(ts, false),
            Lab::Motor => self.motor.refresh(ts, false),
        }
    }

    fn reset_active(&mut self) {
        match self.lab {
            Lab::Rlc => self.rlc.reset(),
            Lab::Mas => self.mas.reset(),
            Lab::Motor => self.motor.reset(),
        }
        self.accumulator = 0.0;
    }

    fn switch_lab(&mut self, lab: Lab) {
        if self.lab != lab {
            self.lab = lab;
            self.accumulator = 0.0;
            self.last_tick = Instant::now();
            self.toast = Some((
                format!("{} · modelo de orden {}", lab.title(), self.active_order()),
                Instant::now() + Duration::from_millis(1500),
            ));
        }
    }

    fn advance_active(&mut self, wall_dt: f64) {
        if !self.playing {
            self.accumulator = 0.0;
            return;
        }
        self.accumulator = (self.accumulator + wall_dt * self.speed).min(0.30);
        let mut steps = (self.accumulator / SIM_STEP).floor() as usize;
        if steps > 2600 {
            steps = 2600;
            self.accumulator = 0.0;
        } else {
            self.accumulator -= steps as f64 * SIM_STEP;
        }
        for _ in 0..steps {
            match self.lab {
                Lab::Rlc => self.rlc.advance(SIM_STEP),
                Lab::Mas => self.mas.advance(SIM_STEP),
                Lab::Motor => self.motor.advance(SIM_STEP),
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let (space, reset, one, two, three) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::R),
                i.key_pressed(egui::Key::Num1),
                i.key_pressed(egui::Key::Num2),
                i.key_pressed(egui::Key::Num3),
            )
        });
        if space {
            self.playing = !self.playing;
            self.accumulator = 0.0;
        }
        if reset {
            self.reset_active();
        }
        if one {
            self.switch_lab(Lab::Rlc);
        }
        if two {
            self.switch_lab(Lab::Mas);
        }
        if three {
            self.switch_lab(Lab::Motor);
        }
    }

    fn draw_top(&mut self, ctx: &egui::Context) {
        let active_time = self.active_time();
        let order = self.active_order();
        let playing = self.playing;
        let mut speed = self.speed;
        let pulse = (ctx.input(|i| i.time) * 2.0).sin() as f32 * 0.5 + 0.5;

        egui::TopBottomPanel::top("topbar")
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(15, 9))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                    draw_logo(ui.painter(), logo_rect);
                    ui.add_space(3.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            RichText::new("SysDynamincsCraft")
                                .font(semi(16.5))
                                .color(TEXT),
                        );
                        ui.label(
                            RichText::new("LABORATORIO DE SISTEMAS DINÁMICOS")
                                .font(semi(7.7))
                                .color(MUTED)
                                .extra_letter_spacing(1.0),
                        );
                    });
                    ui.add_space(9.0);
                    let sep_rect = Rect::from_min_size(
                        ui.cursor().min + Vec2::new(0.0, 5.0),
                        Vec2::new(1.0, 28.0),
                    );
                    ui.painter().rect_filled(sep_rect, CornerRadius::ZERO, BORDER);
                    ui.add_space(4.0);

                    for (lab, _key) in [(Lab::Rlc, "1"), (Lab::Mas, "2"), (Lab::Motor, "3")] {
                        if lab_tab(ui, lab, self.lab, _key).clicked() {
                            self.switch_lab(lab);
                        }
                        ui.add_space(2.0);
                    }

                    ui.add_space(4.0);
                    if icon_button(ui, "play", playing).clicked() {
                        self.playing = !self.playing;
                        self.accumulator = 0.0;
                    }
                    if icon_button(ui, "reset", false).clicked() {
                        self.reset_active();
                    }
                    egui::ComboBox::from_id_salt("speed")
                        .width(54.0)
                        .selected_text(
                            RichText::new(format!("{speed:.2}×"))
                                .font(mono(9.5))
                                .color(ACCENT),
                        )
                        .show_ui(ui, |ui| {
                            for v in [0.25, 0.5, 1.0, 2.0] {
                                if ui
                                    .selectable_value(&mut speed, v, format!("{v:.2}×"))
                                    .clicked()
                                {
                                    self.speed = v;
                                }
                            }
                        });
                    ui.label(
                        RichText::new("VEL.")
                            .font(semi(7.2))
                            .color(FAINT),
                    );

                    // Empuja el reloj y el indicador en vivo al extremo derecho.
                    let remaining = ui.available_width();
                    let right_width = 205.0;
                    if remaining > right_width {
                        ui.add_space(remaining - right_width);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.add_space(1.0);
                        ui.label(
                            RichText::new(format!("t = {active_time:.3} s"))
                                .font(mono(10.0))
                                .color(TEXT_SOFT),
                        );
                        ui.label(
                            RichText::new(format!("orden {order} · {:.0} FPS", self.fps))
                                .font(mono(8.2))
                                .color(FAINT),
                        );
                    });
                    ui.add_space(6.0);
                    live_badge(ui, playing, pulse);
                });
            });
        self.speed = speed;
    }

    fn draw_left(&mut self, ctx: &egui::Context) {
        let lab = self.lab;
        let analysis = self.active_analysis();
        let stable = analysis.metrics.stable;
        let marginal = analysis.metrics.marginal;
        let order = analysis.order();
        let compute = analysis.compute_us;
        let title = lab.title();
        let description = lab.description();
        let lab_color = lab_color(lab);
        let mut new_order = order;

        egui::SidePanel::left("controls-panel")
            .exact_width(292.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(12, 11))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("controls-scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            section_label(ui, "Sistema activo");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let (status_text, status_color) = if stable {
                                    ("● ESTABLE", GREEN)
                                } else if marginal {
                                    ("● MARGINAL", AMBER)
                                } else {
                                    ("● INESTABLE", CORAL)
                                };
                                badge(
                                    ui,
                                    status_text,
                                    status_color,
                                    status_color.gamma_multiply(0.08),
                                );
                            });
                        });
                        ui.horizontal(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(9.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 4.0, lab_color);
                            ui.label(RichText::new(title).font(semi(17.0)).color(TEXT));
                        });
                        ui.label(
                            RichText::new(description)
                                .size(9.8)
                                .color(MUTED),
                        );
                        ui.horizontal_wrapped(|ui| {
                            badge(
                                ui,
                                &format!("ORDEN {order}"),
                                lab_color,
                                lab_color.gamma_multiply(0.08),
                            );
                            badge(
                                ui,
                                &format!("{order} ESTADOS"),
                                CYAN,
                                CYAN_DEEP,
                            );
                            ui.label(
                                RichText::new(format!("{compute:.0} µs"))
                                    .font(mono(8.3))
                                    .color(FAINT),
                            );
                        });
                        ui.add_space(7.0);
                        draw_controls(
                            ui,
                            self.lab,
                            &mut self.rlc,
                            &mut self.mas,
                            &mut self.motor,
                        );
                        new_order = self.active_order();
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Atajos: Espacio pausa · R reinicia · 1/2/3 cambia de sistema",
                            )
                            .size(8.5)
                            .color(FAINT),
                        );
                    });
            });

        if new_order != self.last_order {
            self.toast = Some((
                format!(
                    "Modelo actualizado · la TF pasa a orden {}",
                    new_order
                ),
                Instant::now() + Duration::from_millis(2100),
            ));
            self.last_order = new_order;
        }
    }

    fn draw_right(&mut self, ctx: &egui::Context) {
        let lab = self.lab;
        let analysis_view = &mut self.analysis_view;
        let rlc_analysis = &self.rlc.model.analysis;
        let mas_analysis = &self.mas.model.analysis;
        let motor_analysis = &self.motor.model.analysis;
        egui::SidePanel::right("analysis-panel")
            .exact_width(456.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(12, 11))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| match lab {
                Lab::Rlc => draw_analysis_panel(ui, lab, rlc_analysis, analysis_view),
                Lab::Mas => draw_analysis_panel(ui, lab, mas_analysis, analysis_view),
                Lab::Motor => draw_analysis_panel(ui, lab, motor_analysis, analysis_view),
            });
    }

    fn draw_central(&mut self, ctx: &egui::Context) {
        let lab = self.lab;
        let analysis = self.active_analysis();
        let dc_gain = analysis.metrics.dc_gain.unwrap_or(1.0);
        let playing = self.playing;
        let time_window = self.time_window;
        let show_input = self.show_input;
        let rlc = &self.rlc;
        let mas = &self.mas;
        let motor = &self.motor;
        let trace = self.active_trace();
        let mut window = self.time_window;
        let mut show_input_local = self.show_input;
        let mut toast = self.toast.clone();
        let pulse = (ctx.input(|i| i.time) * 2.0).sin() as f32 * 0.5 + 0.5;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::same(12)))
            .show(ctx, |ui| {
                let avail = ui.available_height();
                let gap = 10.0;
                let anim_h = ((avail - gap) * 0.575).clamp(310.0, 570.0);
                let scope_h = (avail - gap - anim_h).max(238.0);

                match lab {
                    Lab::Rlc => draw_animation_card(
                        ui,
                        anim_h,
                        lab,
                        &rlc.model.analysis,
                        playing,
                        pulse,
                        |ui, rect| {
                            animation::draw_rlc(ui, rect, rlc, &rlc.model.analysis);
                        },
                    ),
                    Lab::Mas => draw_animation_card(
                        ui,
                        anim_h,
                        lab,
                        &mas.model.analysis,
                        playing,
                        pulse,
                        |ui, rect| {
                            animation::draw_mas(ui, rect, mas, &mas.model.analysis);
                        },
                    ),
                    Lab::Motor => draw_animation_card(
                        ui,
                        anim_h,
                        lab,
                        &motor.model.analysis,
                        playing,
                        pulse,
                        |ui, rect| {
                            animation::draw_motor(ui, rect, motor, &motor.model.analysis);
                        },
                    ),
                }
                ui.add_space(gap);
                draw_scope_card(
                    ui,
                    scope_h,
                    lab,
                    trace,
                    dc_gain,
                    time_window,
                    show_input,
                    &mut window,
                    &mut show_input_local,
                    playing,
                );
                let _ = analysis;
            });

        self.time_window = window;
        self.show_input = show_input_local;

        if let Some((text, until)) = toast.take() {
            if Instant::now() < until {
                toast_overlay(ctx, &text);
                self.toast = Some((text, until));
            }
        }
    }
}

impl eframe::App for SysDynamicsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let wall_dt = (now - self.last_tick).as_secs_f64().clamp(0.0, 0.08);
        self.last_tick = now;
        if wall_dt > 1e-5 {
            let inst = 1.0 / wall_dt;
            self.fps = self.fps * 0.92 + inst as f32 * 0.08;
        }

        self.handle_shortcuts(ctx);
        self.draw_top(ctx);
        self.draw_left(ctx);
        self.refresh_active();
        self.advance_active(wall_dt);
        self.draw_right(ctx);
        self.draw_central(ctx);

        if self.playing || self.toast.is_some() {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

// ---------------------------------------------------------------------------
// Cabecera
// ---------------------------------------------------------------------------

fn lab_color(lab: Lab) -> Color32 {
    match lab {
        Lab::Rlc => ACCENT,
        Lab::Mas => AMBER,
        Lab::Motor => CYAN,
    }
}

fn lab_tab(ui: &mut Ui, lab: Lab, current: Lab, key: &str) -> egui::Response {
    let active = lab == current;
    let color = lab_color(lab);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(116.0, 36.0), Sense::click());
    let hovered = response.hovered();
    if active {
        ui.painter().rect_filled(rect, CornerRadius::same(8), color.gamma_multiply(0.11));
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, color.gamma_multiply(0.42)),
            StrokeKind::Inside,
        );
    } else if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(8), CARD_ALT);
    }
    let dot = egui::pos2(rect.left() + 13.0, rect.center().y);
    ui.painter().circle_filled(dot, 3.4, if active { color } else { FAINT });
    ui.painter().text(
        egui::pos2(rect.left() + 23.0, rect.center().y),
        Align2::LEFT_CENTER,
        lab.title(),
        FontId::new(10.7, egui::FontFamily::Proportional),
        if active { TEXT } else { MUTED },
    );
    ui.painter().text(
        egui::pos2(rect.right() - 8.0, rect.center().y),
        Align2::RIGHT_CENTER,
        key,
        FontId::new(8.0, egui::FontFamily::Monospace),
        if active { color.gamma_multiply(0.7) } else { FAINT },
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn live_badge(ui: &mut Ui, playing: bool, pulse: f32) {
    let color = if playing { GREEN } else { MUTED };
    let text = if playing { "EN VIVO" } else { "EN PAUSA" };
    Frame::new()
        .fill(color.gamma_multiply(0.07))
        .corner_radius(20)
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.28)))
        .inner_margin(Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                let alpha = if playing { 0.35 + 0.65 * pulse } else { 0.4 };
                ui.painter().circle_filled(
                    rect.center(),
                    3.2,
                    color.gamma_multiply(alpha),
                );
                ui.label(
                    RichText::new(text)
                        .font(semi(8.7))
                        .color(color),
                );
            });
        });
}

fn icon_button(ui: &mut Ui, kind: &str, active: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    let hovered = response.hovered();
    let fill = if active {
        ACCENT_DEEP
    } else if hovered {
        CARD_ALT
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    if active {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, ACCENT_DARK),
            StrokeKind::Inside,
        );
    }
    if kind == "play" {
        if active {
            let c = rect.center();
            let bar = 2.6;
            ui.painter().rect_filled(
                Rect::from_center_size(c - Vec2::new(3.6, 0.0), Vec2::new(bar, 12.0)),
                CornerRadius::same(1),
                ACCENT,
            );
            ui.painter().rect_filled(
                Rect::from_center_size(c + Vec2::new(3.6, 0.0), Vec2::new(bar, 12.0)),
                CornerRadius::same(1),
                ACCENT,
            );
        } else {
            let c = rect.center();
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    c + Vec2::new(-4.0, -7.0),
                    c + Vec2::new(-4.0, 7.0),
                    c + Vec2::new(7.0, 0.0),
                ],
                ACCENT,
                Stroke::NONE,
            ));
        }
    } else {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "↺",
            FontId::new(16.0, egui::FontFamily::Proportional),
            if hovered { TEXT } else { MUTED },
        );
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

// ---------------------------------------------------------------------------
// Tarjetas centrales
// ---------------------------------------------------------------------------

fn draw_animation_card(
    ui: &mut Ui,
    height: f32,
    lab: Lab,
    analysis: &Analysis,
    playing: bool,
    pulse: f32,
    body: impl FnOnce(&mut Ui, Rect),
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    paint_card(ui.painter(), rect, CARD, BORDER);
    let header = Rect::from_min_size(rect.min + Vec2::new(14.0, 10.0), Vec2::new(rect.width() - 28.0, 26.0));
    let color = lab_color(lab);
    ui.painter().circle_filled(
        egui::pos2(header.left() + 4.0, header.center().y),
        3.0,
        color,
    );
    ui.painter().text(
        egui::pos2(header.left() + 14.0, header.center().y - 1.0),
        Align2::LEFT_CENTER,
        "Vista física en vivo",
        FontId::new(11.8, semibold_family()),
        TEXT,
    );
    ui.painter().text(
        egui::pos2(header.left() + 130.0, header.center().y - 1.0),
        Align2::LEFT_CENTER,
        lab.subtitle(),
        FontId::new(9.0, egui::FontFamily::Monospace),
        FAINT,
    );
    let status_color = if playing { GREEN } else { MUTED };
    let dot_alpha = if playing { 0.3 + 0.7 * pulse } else { 0.35 };
    ui.painter().circle_filled(
        egui::pos2(header.right() - 62.0, header.center().y - 5.0),
        2.4,
        status_color.gamma_multiply(dot_alpha),
    );
    ui.painter().text(
        egui::pos2(header.right(), header.center().y - 5.0),
        Align2::RIGHT_CENTER,
        if playing { "EN VIVO" } else { "PAUSA" },
        FontId::new(7.6, semibold_family()),
        status_color,
    );
    ui.painter().text(
        egui::pos2(header.right(), header.center().y + 8.0),
        Align2::RIGHT_CENTER,
        format!("RK4 · {:.0} Hz · {} estados", SIM_HZ, analysis.order()),
        FontId::new(7.5, egui::FontFamily::Monospace),
        FAINT,
    );

    let body_rect = Rect::from_min_max(
        rect.min + Vec2::new(10.0, 43.0),
        rect.max - Vec2::new(10.0, 10.0),
    );
    body(ui, body_rect);
}

#[allow(clippy::too_many_arguments)]
fn draw_scope_card(
    ui: &mut Ui,
    height: f32,
    lab: Lab,
    trace: &Trace,
    dc_gain: f64,
    time_window: f64,
    show_input: bool,
    window: &mut f64,
    show_input_state: &mut bool,
    playing: bool,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    paint_card(ui.painter(), rect, CARD, BORDER);
    let inner = rect.shrink(13.0);
    let header_rect = Rect::from_min_size(inner.min, Vec2::new(inner.width(), 28.0));

    {
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(header_rect)
                .id_salt("scope-header")
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.spacing_mut().item_spacing.x = 7.0;
        child.label(
            RichText::new("Monitor en vivo")
                .font(semi(12.4))
                .color(TEXT),
        );
        child.label(RichText::new("●").size(8.0).color(ACCENT));
        child.label(
            RichText::new(format!("{} [{}]", lab.output_name(), lab.output_unit()))
                .font(mono(8.8))
                .color(MUTED),
        );
        child.label(RichText::new("●").size(8.0).color(AMBER));
        let checkbox = child.checkbox(show_input_state, "Entrada");
        if checkbox.hovered() {
            child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        child.with_layout(Layout::right_to_left(Align::Center), |ui| {
            for (label, val) in [("16 s", 16.0), ("8 s", 8.0), ("4 s", 4.0)] {
                let active = (*window - val).abs() < 0.1;
                let b = Button::new(
                    RichText::new(label)
                        .font(mono(8.2))
                        .color(if active { BG_DEEP } else { MUTED }),
                )
                .fill(if active { ACCENT } else { CARD_ALT })
                .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
                .corner_radius(5)
                .min_size(Vec2::new(28.0, 20.0));
                if ui.add(b).clicked() {
                    *window = val;
                }
            }
            ui.label(
                RichText::new(format!("{} · {:.0} Hz · RK4", if playing { "EN VIVO" } else { "PAUSA" }, SIM_HZ))
                    .font(mono(7.6))
                    .color(FAINT),
            );
        });
    }

    let body_top = inner.top() + 33.0;
    let body = Rect::from_min_max(egui::pos2(inner.left(), body_top), inner.max);
    if body.width() < 40.0 || body.height() < 40.0 {
        return;
    }
    let gap = 8.0;
    let main_w = (body.width() * 0.68 - gap).max(80.0);
    let main_rect = Rect::from_min_size(body.min, Vec2::new(main_w, body.height()));
    let phase_rect = Rect::from_min_max(
        egui::pos2(main_rect.right() + gap, body.top()),
        body.max,
    );
    let response = ui.interact(main_rect, ui.id().with("live-scope"), Sense::hover());
    let style = ScopeStyle {
        lab,
        window: time_window,
        dc_gain,
        show_input,
    };
    plotting::draw_scope(ui, main_rect, trace, &style, &response);
    plotting::draw_phase_portrait(ui, phase_rect, trace, lab);
    if trace.is_empty() {
        ui.painter().text(
            main_rect.center(),
            Align2::CENTER_CENTER,
            "adquiriendo datos…",
            FontId::new(10.0, egui::FontFamily::Monospace),
            FAINT,
        );
    }
}

fn toast_overlay(ctx: &egui::Context, text: &str) {
    egui::Area::new(Id::new("model-toast"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 73.0))
        .interactable(false)
        .show(ctx, |ui| {
            Frame::new()
                .fill(ACCENT_DEEP)
                .corner_radius(20)
                .stroke(Stroke::new(1.0_f32, ACCENT_DARK))
                .inner_margin(Margin::symmetric(13, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("●").size(8.0).color(ACCENT));
                        ui.label(
                            RichText::new(text)
                                .font(semi(10.2))
                                .color(ACCENT),
                        );
                    });
                });
        });
}

// Reexport usado por el resto del módulo.
use eframe::egui::FontId;
