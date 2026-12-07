//! Miniatura animada de la planta para la vista **Osciloscopio y control**.
//!
//! Son escenas compactas dibujadas a mano con el painter de egui. No reutilizan
//! las animaciones grandes porque estas incluyen títulos, cotas y etiquetas que
//! se solaparían en una franja de poca altura.

use std::f32::consts::TAU;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Painter, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};

use crate::math::fmt_num;
use crate::systems::fluid::FluidSystem;
use crate::systems::mas::MasSystem;
use crate::systems::motor::MotorSystem;
use crate::systems::pendulum::{PendulumMode, PendulumSystem};
use crate::systems::rlc::RlcSystem;
use crate::systems::Lab;
use crate::theme::*;

pub fn draw_rlc(
    ui: &mut Ui,
    height: f32,
    system: &RlcSystem,
    playing: bool,
    pulse: f32,
) -> Response {
    let readout = format!(
        "{} = {} {}",
        Lab::Rlc.output_name(),
        fmt_num(system.output()),
        Lab::Rlc.output_unit()
    );
    panel(
        ui,
        height,
        Lab::Rlc,
        playing,
        pulse,
        &readout,
        |painter, rect| {
            scene_rlc(painter, rect, system);
        },
    )
}

pub fn draw_mas(
    ui: &mut Ui,
    height: f32,
    system: &MasSystem,
    playing: bool,
    pulse: f32,
) -> Response {
    let readout = format!(
        "{} = {} {}",
        Lab::Mas.output_name(),
        fmt_num(system.output()),
        Lab::Mas.output_unit()
    );
    panel(
        ui,
        height,
        Lab::Mas,
        playing,
        pulse,
        &readout,
        |painter, rect| {
            scene_mas(painter, rect, system);
        },
    )
}

pub fn draw_motor(
    ui: &mut Ui,
    height: f32,
    system: &MotorSystem,
    playing: bool,
    pulse: f32,
) -> Response {
    let readout = format!(
        "{} = {} {}",
        Lab::Motor.output_name(),
        fmt_num(system.output()),
        Lab::Motor.output_unit()
    );
    panel(
        ui,
        height,
        Lab::Motor,
        playing,
        pulse,
        &readout,
        |painter, rect| {
            scene_motor(painter, rect, system);
        },
    )
}

pub fn draw_fluid(
    ui: &mut Ui,
    height: f32,
    system: &FluidSystem,
    playing: bool,
    pulse: f32,
) -> Response {
    let lab = if system.kind == crate::systems::fluid::FluidKind::Pneumatic {
        Lab::Pneumatic
    } else {
        Lab::Hydraulic
    };
    let readout = format!(
        "{} = {} {}",
        lab.output_name(),
        fmt_num(system.output()),
        lab.output_unit()
    );
    panel(
        ui,
        height,
        lab,
        playing,
        pulse,
        &readout,
        |painter, rect| {
            scene_fluid(painter, rect, system, lab);
        },
    )
}

fn panel(
    ui: &mut Ui,
    height: f32,
    lab: Lab,
    playing: bool,
    pulse: f32,
    readout: &str,
    body: impl FnOnce(&Painter, Rect),
) -> Response {
    let width = ui.available_width();
    let (row, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    // La tarjeta también se mantiene compacta y centrada: no se estira como
    // una franja de lado a lado en pantallas grandes.
    let card_w = width.min(520.0).max(320.0);
    let rect = Rect::from_center_size(row.center(), Vec2::new(card_w, height));
    paint_card(ui.painter(), rect, CARD, BORDER);
    let inner = rect.shrink(12.0);
    let color = lab_color(lab);

    ui.painter().circle_filled(
        egui::pos2(inner.left() + 4.0, inner.top() + 9.0),
        3.0,
        color,
    );
    ui.painter().text(
        egui::pos2(inner.left() + 14.0, inner.top() + 2.0),
        Align2::LEFT_TOP,
        crate::i18n::t("Sistema activo en miniatura"),
        semi(11.6),
        TEXT,
    );
    if inner.width() > 560.0 {
        ui.painter().text(
            egui::pos2(inner.left() + 188.0, inner.top() + 4.0),
            Align2::LEFT_TOP,
            lab.subtitle(),
            FontId::new(8.6, egui::FontFamily::Monospace),
            FAINT,
        );
    }
    let live_color = if playing { GREEN } else { MUTED };
    let alpha = if playing { 0.35 + 0.65 * pulse } else { 0.4 };
    ui.painter().circle_filled(
        egui::pos2(inner.right() - 108.0, inner.top() + 20.0),
        2.6,
        live_color.gamma_multiply(alpha),
    );
    ui.painter().text(
        egui::pos2(inner.right(), inner.top() + 2.0),
        Align2::RIGHT_TOP,
        readout,
        FontId::new(9.2, egui::FontFamily::Monospace),
        color,
    );
    ui.painter().text(
        egui::pos2(inner.right(), inner.top() + 16.0),
        Align2::RIGHT_TOP,
        if playing {
            "EN VIVO · RK4 6 kHz"
        } else {
            "EN PAUSA · RK4 6 kHz"
        },
        FontId::new(7.8, egui::FontFamily::Monospace),
        live_color,
    );

    let body_rect = Rect::from_min_max(egui::pos2(inner.left(), inner.top() + 31.0), inner.max);
    if body_rect.width() < 40.0 || body_rect.height() < 24.0 {
        return response;
    }
    let painter = ui.painter_at(body_rect);
    painter.rect_filled(
        body_rect,
        CornerRadius::same(8),
        Color32::from_rgb(7, 12, 16),
    );
    painter.rect_stroke(
        body_rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, BORDER),
        StrokeKind::Inside,
    );

    // La escena se dibuja en un cuadro compacto y centrado. Antes ocupaba todo
    // el ancho de la tarjeta y el circuito quedaba aplastado como una franja.
    let viewport_h = (body_rect.height() - 8.0)
        .clamp(24.0, 112.0)
        .min(body_rect.height() - 4.0);
    // La escena llena el ancho útil de la tarjeta manteniendo una proporción
    // apaisada, para que el sistema se vea grande sin volver a ser una franja.
    let viewport_w = (viewport_h * 5.0)
        .min(body_rect.width() - 24.0)
        .max((body_rect.width() - 24.0).min(200.0));
    let viewport = Rect::from_center_size(
        body_rect.center(),
        Vec2::new(viewport_w.max(180.0), viewport_h),
    );
    if viewport.width() < 120.0 || viewport.height() < 32.0 {
        return response;
    }
    painter.rect_filled(
        viewport,
        CornerRadius::same(7),
        Color32::from_rgb(6, 10, 14),
    );
    painter.rect_stroke(
        viewport,
        CornerRadius::same(7),
        Stroke::new(1.0_f32, BORDER_STRONG.gamma_multiply(0.75)),
        StrokeKind::Inside,
    );
    // Retícula tenue y esquinas: el cuadro se lee como una microventana.
    for k in 1..4 {
        let f = k as f32 / 4.0;
        painter.line_segment(
            [
                egui::pos2(viewport.left() + viewport.width() * f, viewport.top() + 5.0),
                egui::pos2(
                    viewport.left() + viewport.width() * f,
                    viewport.bottom() - 5.0,
                ),
            ],
            Stroke::new(1.0_f32, GRID.gamma_multiply(0.55)),
        );
    }
    for k in 1..3 {
        let f = k as f32 / 3.0;
        painter.line_segment(
            [
                egui::pos2(
                    viewport.left() + 5.0,
                    viewport.top() + viewport.height() * f,
                ),
                egui::pos2(
                    viewport.right() - 5.0,
                    viewport.top() + viewport.height() * f,
                ),
            ],
            Stroke::new(1.0_f32, GRID.gamma_multiply(0.55)),
        );
    }
    let tick = Stroke::new(1.2_f32, color.gamma_multiply(0.65));
    let tick_len = 6.0;
    for (corner, dx, dy) in [
        (viewport.left_top(), 1.0, 1.0),
        (viewport.right_top(), -1.0, 1.0),
        (viewport.left_bottom(), 1.0, -1.0),
        (viewport.right_bottom(), -1.0, -1.0),
    ] {
        painter.line_segment([corner, corner + Vec2::new(dx * tick_len, 0.0)], tick);
        painter.line_segment([corner, corner + Vec2::new(0.0, dy * tick_len)], tick);
    }
    body(&painter, viewport.shrink(7.0));
    response
}

// ---------------------------------------------------------------------------
// Circuito RLC
// ---------------------------------------------------------------------------

fn scene_rlc(painter: &Painter, rect: Rect, system: &RlcSystem) {
    let cy = rect.center().y - 2.0;
    let ground_y = rect.bottom() - 12.0;
    let left = rect.left() + 8.0;
    let right = rect.right() - 8.0;
    let source = egui::pos2(left + 24.0, cy);
    let start = source.x + 24.0;
    let end = right - 26.0;
    let stages = system.stages.len().max(1);
    let stage_w = ((end - start) / stages as f32).max(46.0);
    let wire = Stroke::new(1.5_f32, BORDER_STRONG);
    let accent = Stroke::new(1.7_f32, ACCENT);

    // Fuente y masa.
    painter.circle_filled(source, 15.0, CARD_ALT);
    painter.circle_stroke(source, 15.0, Stroke::new(1.6_f32, AMBER));
    let u = system.drive.normalized(system.sim.time);
    let mut wave = Vec::new();
    for k in 0..=18 {
        let f = k as f32 / 18.0;
        wave.push(egui::pos2(
            source.x - 8.0 + f * 16.0,
            source.y
                + (f * TAU * 1.4 * u.signum() as f32 + system.sim.time as f32 * 3.0).sin() * 4.5,
        ));
    }
    painter.add(Shape::line(wave, Stroke::new(1.3_f32, AMBER)));
    painter.line_segment(
        [
            egui::pos2(source.x, source.y + 16.0),
            egui::pos2(source.x, ground_y),
        ],
        wire,
    );
    painter.line_segment(
        [
            egui::pos2(source.x - 7.0, ground_y),
            egui::pos2(source.x + 7.0, ground_y),
        ],
        wire,
    );
    painter.line_segment(
        [
            egui::pos2(source.x - 12.0, ground_y - 4.0),
            egui::pos2(source.x - 7.0, ground_y),
        ],
        wire,
    );
    painter.line_segment(
        [
            egui::pos2(source.x + 12.0, ground_y - 4.0),
            egui::pos2(source.x + 7.0, ground_y),
        ],
        wire,
    );
    painter.text(
        egui::pos2(source.x, source.y + 20.0),
        Align2::CENTER_TOP,
        "v_s",
        FontId::new(8.0, egui::FontFamily::Monospace),
        AMBER,
    );

    // Conexión superior y etapas.
    painter.line_segment(
        [egui::pos2(source.x + 16.0, cy), egui::pos2(start, cy)],
        wire,
    );
    let mut x = start;
    for k in 0..stages {
        // Inductor en serie.
        let lw = (stage_w * 0.38).max(18.0);
        zigzag_coil(painter, x, x + lw, cy, accent);
        x += lw;
        // Condensador en derivación.
        let cap_x = x + 4.0;
        painter.line_segment([egui::pos2(x, cy), egui::pos2(cap_x, cy)], wire);
        painter.line_segment(
            [
                egui::pos2(cap_x - 8.0, cy + 7.0),
                egui::pos2(cap_x + 8.0, cy + 7.0),
            ],
            accent,
        );
        painter.line_segment(
            [
                egui::pos2(cap_x - 8.0, cy + 12.0),
                egui::pos2(cap_x + 8.0, cy + 12.0),
            ],
            accent,
        );
        painter.line_segment(
            [egui::pos2(cap_x, cy + 12.0), egui::pos2(cap_x, ground_y)],
            wire,
        );
        painter.circle_filled(egui::pos2(cap_x, ground_y), 2.0, BORDER_STRONG);
        painter.text(
            egui::pos2(cap_x, cy - 7.0),
            Align2::CENTER_BOTTOM,
            format!("C{}", k + 1),
            FontId::new(7.2, egui::FontFamily::Monospace),
            FAINT,
        );
        if k + 1 < stages {
            painter.line_segment(
                [egui::pos2(cap_x + 8.0, cy), egui::pos2(x + stage_w, cy)],
                wire,
            );
        }
        x += stage_w;
    }

    // Línea de salida y sonda.
    let out_x = (x - stage_w * 0.15).min(end);
    painter.line_segment(
        [egui::pos2(x - stage_w + 8.0, cy), egui::pos2(out_x, cy)],
        wire,
    );
    painter.circle_filled(egui::pos2(out_x, cy), 3.0, ACCENT);
    painter.line_segment(
        [egui::pos2(out_x, cy), egui::pos2(out_x, cy + 18.0)],
        Stroke::new(1.2_f32, ACCENT.gamma_multiply(0.6)),
    );
    painter.line_segment(
        [
            egui::pos2(left + 2.0, ground_y),
            egui::pos2(right - 2.0, ground_y),
        ],
        Stroke::new(1.2_f32, BORDER_STRONG),
    );

    // Paquetes de carga viajando por la línea.
    let amp = system.drive.amplitude.abs().max(1e-9);
    let energy = (system.output().abs() / amp).clamp(0.0, 1.0) as f32;
    if energy > 0.02 {
        let spacing = 34.0;
        let offset = (system.sim.time as f32 * 36.0) % spacing;
        let mut dot_x = start + offset;
        while dot_x < out_x {
            painter.circle_filled(
                egui::pos2(dot_x, cy),
                1.4 + 1.2 * energy,
                AMBER.gamma_multiply(0.35 + 0.4 * energy),
            );
            dot_x += spacing;
        }
    }
    painter.text(
        egui::pos2(right, rect.bottom() - 2.0),
        Align2::RIGHT_BOTTOM,
        format!("{stages} etapa{}", if stages == 1 { "" } else { "s" }),
        FontId::new(7.6, egui::FontFamily::Monospace),
        FAINT,
    );
}

fn zigzag_coil(painter: &Painter, x0: f32, x1: f32, y: f32, stroke: Stroke) {
    let width = x1 - x0;
    if width < 6.0 {
        return;
    }
    let loops = ((width / 9.0).round() as usize).clamp(2, 6);
    let mut points = vec![egui::pos2(x0, y)];
    let step = width / loops as f32;
    for k in 0..loops {
        let cx = x0 + step * (k as f32 + 0.5);
        points.push(egui::pos2(cx - step * 0.28, y - 5.0));
        points.push(egui::pos2(cx + step * 0.28, y - 5.0));
    }
    points.push(egui::pos2(x1, y));
    painter.add(Shape::line(points, stroke));
}

// ---------------------------------------------------------------------------
// Masa–resorte
// ---------------------------------------------------------------------------

fn scene_mas(painter: &Painter, rect: Rect, system: &MasSystem) {
    let floor = rect.bottom() - 10.0;
    let wall_x = rect.left() + 12.0;
    let n = system.count().max(1);
    let scale = (rect.width() / 430.0).clamp(0.52, 1.05);
    let mass_w = 42.0_f32 * scale;
    let gap = 88.0_f32 * scale;
    let first_gap = 82.0_f32 * scale;
    let rest_first = rect.left() + 46.0 * scale + first_gap;
    let center_y = floor - 25.0;

    painter.rect_filled(
        Rect::from_min_max(
            egui::pos2(rect.left(), floor + 1.0),
            egui::pos2(rect.right(), floor + 4.0),
        ),
        CornerRadius::same(1),
        BORDER_STRONG,
    );
    painter.line_segment(
        [
            egui::pos2(wall_x, center_y - 28.0),
            egui::pos2(wall_x, floor),
        ],
        Stroke::new(2.0_f32, TEXT_SOFT),
    );
    for k in 0..4 {
        let y = center_y - 22.0 + k as f32 * 9.0;
        painter.line_segment(
            [egui::pos2(wall_x, y), egui::pos2(wall_x - 7.0, y + 6.0)],
            Stroke::new(1.0_f32, BORDER_STRONG),
        );
    }

    let disp = system.displacements();
    let static_def = system.static_deflection().abs().max(0.005);
    let max_disp = disp.iter().fold(static_def, |acc, x| acc.max(x.abs()));
    let scale = (20.0 / max_disp).clamp(0.0, 2200.0);
    let mut previous_right = wall_x;
    for k in 0..n {
        let d = disp.get(k).copied().unwrap_or(0.0);
        let shift = (d * scale).clamp(-24.0, 24.0) as f32;
        let left = rest_first + k as f32 * (mass_w + gap) + shift;
        let body = Rect::from_min_size(egui::pos2(left, center_y - 17.0), Vec2::new(mass_w, 34.0));
        spring(painter, previous_right, body.left(), center_y);
        let fill = if k == system.output_index {
            ACCENT.gamma_multiply(0.22)
        } else {
            CARD_ALT
        };
        painter.rect_filled(body, CornerRadius::same(4), fill);
        painter.rect_stroke(
            body,
            CornerRadius::same(4),
            Stroke::new(1.3_f32, ACCENT.gamma_multiply(0.8)),
            StrokeKind::Inside,
        );
        painter.text(
            body.center(),
            Align2::CENTER_CENTER,
            format!("m{}", k + 1),
            FontId::new(8.2, egui::FontFamily::Monospace),
            ACCENT,
        );
        painter.line_segment(
            [
                egui::pos2(body.center().x, body.bottom()),
                egui::pos2(body.center().x, floor),
            ],
            Stroke::new(1.0_f32, BORDER_STRONG),
        );
        previous_right = body.right();
    }
    let last_left = rest_first + (n - 1) as f32 * (mass_w + gap);
    painter.text(
        egui::pos2(last_left + mass_w * 0.5, rect.bottom() - 2.0),
        Align2::CENTER_BOTTOM,
        "x(t)",
        FontId::new(7.8, egui::FontFamily::Monospace),
        AMBER,
    );
}

fn spring(painter: &Painter, x0: f32, x1: f32, y: f32) {
    if x1 - x0 < 6.0 {
        return;
    }
    let mut points = vec![egui::pos2(x0, y)];
    let coils = 4;
    let step = (x1 - x0) / (coils * 2) as f32;
    for k in 0..coils * 2 {
        points.push(egui::pos2(
            x0 + step * (k as f32 + 0.5),
            y + if k % 2 == 0 { -5.0 } else { 5.0 },
        ));
    }
    points.push(egui::pos2(x1, y));
    painter.add(Shape::line(points, Stroke::new(1.2_f32, MUTED)));
}

// ---------------------------------------------------------------------------
// Motor DC
// ---------------------------------------------------------------------------

fn scene_motor(painter: &Painter, rect: Rect, system: &MotorSystem) {
    let cy = rect.center().y;
    let motor_c = egui::pos2(rect.center().x - 72.0, cy);
    let wheel_c = egui::pos2(rect.center().x + 74.0, cy);
    let wheel_r = (rect.height() * 0.26).clamp(18.0, 30.0);

    painter.circle_filled(motor_c, 29.0, CARD_ALT);
    painter.circle_stroke(motor_c, 29.0, Stroke::new(1.6_f32, CYAN));
    painter.text(motor_c, Align2::CENTER_CENTER, "M", semi(16.0), CYAN);
    painter.text(
        egui::pos2(motor_c.x, motor_c.y - 36.0),
        Align2::CENTER_BOTTOM,
        "motor",
        FontId::new(7.8, egui::FontFamily::Monospace),
        FAINT,
    );
    painter.line_segment(
        [
            egui::pos2(motor_c.x, motor_c.y - 45.0),
            egui::pos2(motor_c.x + 18.0, motor_c.y - 18.0),
        ],
        Stroke::new(1.3_f32, AMBER.gamma_multiply(0.8)),
    );
    painter.line_segment(
        [
            egui::pos2(motor_c.x, motor_c.y + 45.0),
            egui::pos2(motor_c.x + 18.0, motor_c.y + 18.0),
        ],
        Stroke::new(1.3_f32, TEXT_SOFT),
    );

    painter.line_segment(
        [
            egui::pos2(motor_c.x + 29.0, cy),
            egui::pos2(wheel_c.x - wheel_r, cy),
        ],
        Stroke::new(3.0_f32, BORDER_STRONG),
    );
    let angle = system.theta_load() as f32;
    painter.circle_filled(wheel_c, wheel_r, Color32::from_rgb(9, 16, 21));
    painter.circle_stroke(wheel_c, wheel_r, Stroke::new(1.6_f32, CYAN));
    painter.circle_filled(wheel_c, 4.0, CYAN);
    for k in 0..6 {
        let a = angle + k as f32 * TAU / 6.0;
        painter.line_segment(
            [
                egui::pos2(wheel_c.x + a.cos() * 5.0, wheel_c.y + a.sin() * 5.0),
                egui::pos2(
                    wheel_c.x + a.cos() * (wheel_r - 3.0),
                    wheel_c.y + a.sin() * (wheel_r - 3.0),
                ),
            ],
            Stroke::new(1.5_f32, CYAN.gamma_multiply(0.75)),
        );
    }
    let omega = system.speed();
    let arrow_dir = if omega >= 0.0 { 1.0 } else { -1.0 };
    let arc_y = wheel_c.y + wheel_r + 8.0;
    painter.line_segment(
        [
            egui::pos2(wheel_c.x - 18.0 * arrow_dir, arc_y),
            egui::pos2(wheel_c.x + 20.0 * arrow_dir, arc_y),
        ],
        Stroke::new(1.2_f32, AMBER.gamma_multiply(0.8)),
    );
    painter.text(
        egui::pos2(wheel_c.x, rect.bottom() - 2.0),
        Align2::CENTER_BOTTOM,
        format!("ω = {} rpm", fmt_num(system.rpm())),
        FontId::new(7.6, egui::FontFamily::Monospace),
        AMBER,
    );
    painter.text(
        egui::pos2(rect.right() - 6.0, rect.top() + 2.0),
        Align2::RIGHT_TOP,
        if system.load.is_some() {
            "con volante flexible"
        } else {
            "rotor simple"
        },
        FontId::new(7.6, egui::FontFamily::Monospace),
        FAINT,
    );
}

// ---------------------------------------------------------------------------
// Fluidos
// ---------------------------------------------------------------------------

fn scene_fluid(painter: &Painter, rect: Rect, system: &FluidSystem, lab: Lab) {
    let cy = rect.center().y - 2.0;
    let color = lab_color(lab);
    let left = rect.left() + 8.0;
    let right = rect.right() - 8.0;
    let source = egui::pos2(left + 24.0, cy);
    let start = source.x + 24.0;
    let end = right - 34.0;
    let stages = system.stages.len().max(1);
    let stage_w = ((end - start) / stages as f32).max(48.0);
    let wire = Stroke::new(1.6_f32, BORDER_STRONG);

    // Bomba / suministro.
    painter.circle_filled(source, 15.0, CARD_ALT);
    painter.circle_stroke(source, 15.0, Stroke::new(1.6_f32, color));
    let triangle = vec![
        egui::pos2(source.x - 5.0, source.y - 7.0),
        egui::pos2(source.x - 5.0, source.y + 7.0),
        egui::pos2(source.x + 7.0, source.y),
    ];
    painter.add(Shape::convex_polygon(triangle, color, Stroke::NONE));
    painter.text(
        egui::pos2(source.x, source.y + 19.0),
        Align2::CENTER_TOP,
        "p_s",
        FontId::new(7.8, egui::FontFamily::Monospace),
        color,
    );
    painter.line_segment(
        [egui::pos2(source.x + 15.0, cy), egui::pos2(start, cy)],
        wire,
    );

    let mut x = start;
    for k in 0..stages {
        // Restricción.
        let rw = (stage_w * 0.25).max(14.0);
        resistor(painter, x, x + rw, cy, color);
        x += rw;
        // Acumulador.
        let tank = Rect::from_min_size(egui::pos2(x + 8.0, cy - 17.0), Vec2::new(13.0, 30.0));
        painter.line_segment([egui::pos2(x, cy), egui::pos2(tank.left(), cy)], wire);
        painter.rect_filled(tank, CornerRadius::same(2), color.gamma_multiply(0.08));
        painter.rect_stroke(
            tank,
            CornerRadius::same(2),
            Stroke::new(1.2_f32, color),
            StrokeKind::Inside,
        );
        let fill_h = (tank.height() * 0.55).max(4.0);
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(tank.left() + 1.0, tank.bottom() - fill_h),
                egui::pos2(tank.right() - 1.0, tank.bottom() - 1.0),
            ),
            CornerRadius::same(1),
            color.gamma_multiply(0.35),
        );
        painter.text(
            egui::pos2(tank.center().x, cy + 20.0),
            Align2::CENTER_TOP,
            format!("C{}", k + 1),
            FontId::new(7.0, egui::FontFamily::Monospace),
            FAINT,
        );
        if k + 1 < stages {
            painter.line_segment(
                [egui::pos2(tank.right(), cy), egui::pos2(x + stage_w, cy)],
                wire,
            );
        }
        x += stage_w;
    }

    // Salida y manómetro.
    let gauge_c = egui::pos2(right - 16.0, cy);
    painter.line_segment(
        [
            egui::pos2(x - stage_w + 20.0, cy),
            egui::pos2(gauge_c.x - 14.0, cy),
        ],
        wire,
    );
    painter.circle_filled(gauge_c, 14.0, CARD_ALT);
    painter.circle_stroke(gauge_c, 14.0, Stroke::new(1.4_f32, color));
    let supply = system.drive.amplitude.abs().max(1e-9);
    let ratio = (system.output() / supply).clamp(0.0, 1.0) as f32;
    let needle = gauge_c + Vec2::new((ratio * 1.6 - 0.8) * 9.0, -(1.0 - ratio) * 8.0 - 2.0);
    painter.line_segment([gauge_c, needle], Stroke::new(1.6_f32, AMBER));
    painter.text(
        egui::pos2(gauge_c.x, gauge_c.y + 18.0),
        Align2::CENTER_TOP,
        "p_c",
        FontId::new(7.8, egui::FontFamily::Monospace),
        color,
    );

    // Flujo animado.
    let flow = (system.drive.normalized(system.sim.time).abs() as f32).clamp(0.0, 1.0);
    if flow > 0.02 {
        let spacing = 30.0;
        let offset = (system.sim.time as f32 * 42.0) % spacing;
        let mut dot_x = start + offset;
        while dot_x < gauge_c.x - 16.0 {
            painter.circle_filled(
                egui::pos2(dot_x, cy),
                1.3 + 1.2 * flow,
                color.gamma_multiply(0.4 + 0.4 * flow),
            );
            dot_x += spacing;
        }
    }
}

fn resistor(painter: &Painter, x0: f32, x1: f32, y: f32, color: Color32) {
    if x1 - x0 < 5.0 {
        return;
    }
    let mut points = vec![egui::pos2(x0, y)];
    let coils = 4;
    let step = (x1 - x0) / (coils * 2) as f32;
    for k in 0..coils * 2 {
        points.push(egui::pos2(
            x0 + step * (k as f32 + 0.5),
            y + if k % 2 == 0 { -5.0 } else { 5.0 },
        ));
    }
    points.push(egui::pos2(x1, y));
    painter.add(Shape::line(points, Stroke::new(1.3_f32, color)));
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

pub fn draw_pendulum(
    ui: &mut Ui,
    height: f32,
    system: &PendulumSystem,
    playing: bool,
    pulse: f32,
) -> Response {
    let readout = format!(
        "{} = {} {}",
        Lab::Pendulum.output_name(),
        fmt_num(system.output()),
        Lab::Pendulum.output_unit()
    );
    panel(
        ui,
        height,
        Lab::Pendulum,
        playing,
        pulse,
        &readout,
        |painter, rect| {
            scene_pendulum(painter, rect, system);
        },
    )
}

fn scene_pendulum(painter: &Painter, rect: Rect, system: &PendulumSystem) {
    let cx = rect.center().x;
    let theta = system.angle() as f32;
    match system.mode {
        PendulumMode::Simple => {
            let pivot = egui::pos2(cx, rect.top() + 14.0);
            let rod = rect.height() * 0.34;
            painter.line_segment(
                [
                    egui::pos2(cx - 14.0, pivot.y),
                    egui::pos2(cx + 14.0, pivot.y),
                ],
                Stroke::new(1.4_f32, GREEN.gamma_multiply(0.45)),
            );
            let bob = egui::pos2(pivot.x + rod * theta.sin(), pivot.y + rod * theta.cos());
            painter.line_segment([pivot, bob], Stroke::new(1.8_f32, GREEN));
            painter.circle_filled(bob, 6.0, GREEN);
        }
        PendulumMode::Inverted => {
            let rail_y = rect.bottom() - 10.0;
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 4.0, rail_y),
                    egui::pos2(rect.right() - 4.0, rail_y),
                ],
                Stroke::new(1.6_f32, BORDER_STRONG),
            );
            let px = (system.cart_position() / 3.0).clamp(-1.0, 1.0) as f32;
            let cc = egui::pos2(cx + px * rect.width() * 0.25, rail_y - 10.0);
            let cart = Rect::from_center_size(cc, Vec2::new(30.0, 16.0));
            painter.rect_filled(cart, CornerRadius::same(3), GREEN.gamma_multiply(0.2));
            painter.rect_stroke(
                cart,
                CornerRadius::same(3),
                Stroke::new(1.4_f32, GREEN),
                StrokeKind::Inside,
            );
            let rod = rect.height() * 0.4;
            let bob = egui::pos2(cc.x + rod * theta.sin(), cc.y - rod * theta.cos());
            painter.line_segment(
                [egui::pos2(cc.x, cart.top()), bob],
                Stroke::new(1.8_f32, AMBER),
            );
            painter.circle_filled(bob, 5.0, AMBER);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systems::rlc::RlcSystem;

    #[test]
    fn mini_renders_at_compact_height() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        crate::theme::apply_style(&ctx);
        let rlc = RlcSystem::new();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(900.0, 300.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                draw_rlc(ui, 104.0, &rlc, true, 0.5);
            });
        });
        assert!(!output.shapes.is_empty());
    }
}
