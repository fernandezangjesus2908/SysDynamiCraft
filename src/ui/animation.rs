//! Animaciones físicas 2D de los tres sistemas.
//!
//! Todo se dibuja con líneas y formas vectoriales; no hay texturas ni webview.

use std::f64::consts::PI;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Shape, Stroke, Ui, Vec2,
};

use crate::analysis::Analysis;
use crate::math::fmt_num;
use crate::systems::fluid::{FluidKind, FluidSystem};
use crate::systems::pendulum::{PendulumMode, PendulumSystem};
use crate::systems::{mas::MasSystem, motor::MotorSystem, rlc::RlcSystem, Drive, Waveform};
use crate::theme::*;

// ---------------------------------------------------------------------------
// Fondo de lienzo
// ---------------------------------------------------------------------------

fn canvas_background(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, CornerRadius::same(11), Color32::from_rgb(7, 12, 16));
    let step = 32.0;
    let mut x = rect.left();
    while x < rect.right() {
        painter.line_segment(
            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
            Stroke::new(1.0_f32, Color32::from_rgb(15, 24, 31)),
        );
        x += step;
    }
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            Stroke::new(1.0_f32, Color32::from_rgb(15, 24, 31)),
        );
        y += step;
    }
    // Halos de color muy suaves.
    painter.circle_filled(
        egui::pos2(rect.left() + rect.width() * 0.8, rect.top() + 20.0),
        rect.width() * 0.35,
        Color32::from_rgba_unmultiplied(77, 225, 191, 5),
    );
    painter.circle_filled(
        egui::pos2(rect.left() + rect.width() * 0.15, rect.bottom()),
        rect.width() * 0.3,
        Color32::from_rgba_unmultiplied(255, 183, 92, 4),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(11),
        Stroke::new(1.0_f32, BORDER),
        egui::StrokeKind::Inside,
    );
}

fn title_chip(painter: &egui::Painter, pos: Pos2, text: &str, color: Color32, bg: Color32) {
    let galley = painter.layout_no_wrap(text.to_string(), semi(9.2), color);
    let rect = Rect::from_min_size(pos, galley.size() + Vec2::new(14.0, 6.0));
    painter.rect_filled(rect, CornerRadius::same(20), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(20),
        Stroke::new(1.0_f32, color.gamma_multiply(0.3)),
        egui::StrokeKind::Inside,
    );
    painter.galley(pos + Vec2::new(7.0, 3.0), galley, color);
}

fn tag_value(painter: &egui::Painter, pos: Pos2, label: &str, value: &str, color: Color32) {
    painter.text(
        pos,
        Align2::LEFT_TOP,
        label,
        FontId::new(8.8, egui::FontFamily::Monospace),
        MUTED,
    );
    painter.text(
        pos + Vec2::new(0.0, 12.0),
        Align2::LEFT_TOP,
        value,
        FontId::new(10.7, egui::FontFamily::Monospace),
        color,
    );
}

/// Telemetría inferior de las animaciones. Reparte las etiquetas en una o dos
/// filas según el ancho disponible para que no se pisen en ventanas estrechas.
fn telemetry(painter: &egui::Painter, inner: Rect, items: &[(&str, String, Color32)]) {
    let count = items.len();
    if count == 0 {
        return;
    }
    let cols = if count <= 2 || inner.width() >= 470.0 {
        count
    } else {
        2
    };
    let rows = count.div_ceil(cols);
    let col_w = inner.width() / cols as f32;
    let bottom = inner.bottom() - 3.0;
    for (i, (label, value, color)) in items.iter().enumerate() {
        let row = i / cols;
        let col = i % cols;
        let y = bottom - (rows - 1 - row) as f32 * 30.0 - 24.0;
        tag_value(
            painter,
            egui::pos2(inner.left() + 3.0 + col as f32 * col_w, y),
            label,
            value,
            *color,
        );
    }
}

fn wire(painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) {
    painter.line_segment([a, b], Stroke::new(1.6_f32, color));
}

fn node(painter: &egui::Painter, pos: Pos2, color: Color32) {
    painter.circle_filled(pos, 3.2, color);
    painter.circle_stroke(pos, 6.0, Stroke::new(1.0_f32, color.gamma_multiply(0.22)));
}

fn ground_symbol(painter: &egui::Painter, center: Pos2, color: Color32) {
    painter.line_segment(
        [
            egui::pos2(center.x - 12.0, center.y),
            egui::pos2(center.x + 12.0, center.y),
        ],
        Stroke::new(1.5_f32, color),
    );
    painter.line_segment(
        [
            egui::pos2(center.x - 8.0, center.y + 4.0),
            egui::pos2(center.x + 8.0, center.y + 4.0),
        ],
        Stroke::new(1.4_f32, color),
    );
    painter.line_segment(
        [
            egui::pos2(center.x - 4.0, center.y + 8.0),
            egui::pos2(center.x + 4.0, center.y + 8.0),
        ],
        Stroke::new(1.3_f32, color),
    );
}

fn waveform_points(
    center: Pos2,
    width: f32,
    amplitude: f32,
    wave: Waveform,
    t: f64,
    freq: f64,
    color: Color32,
    painter: &egui::Painter,
) {
    let n = 36;
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let f = i as f32 / n as f32;
        let phase = 2.0 * PI * freq * t - (1.0 - f as f64) * 4.0 * PI;
        let v = match wave {
            Waveform::Step => {
                if f < 0.42 {
                    -0.55
                } else if f < 0.5 {
                    -0.55 + (f - 0.42) / 0.08 * 1.1
                } else {
                    0.55
                }
            }
            Waveform::Sine => (phase.sin() as f32) * 0.72,
            Waveform::Square => {
                if phase.sin() >= 0.0 {
                    0.72
                } else {
                    -0.72
                }
            }
            Waveform::Triangle => (2.0 / PI * phase.sin()).clamp(-1.0, 1.0).asin() as f32 * 0.72,
        };
        pts.push(egui::pos2(
            center.x - width * 0.5 + width * f,
            center.y - v * amplitude,
        ));
    }
    painter.add(Shape::line(pts, Stroke::new(1.5_f32, color)));
}

fn glow(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32, intensity: f32) {
    let a = (intensity.clamp(0.0, 1.0) * 80.0) as u8;
    if a == 0 {
        return;
    }
    painter.circle_filled(
        center,
        radius,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a / 3),
    );
    painter.circle_filled(
        center,
        radius * 0.55,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a),
    );
}

fn draw_arrow(painter: &egui::Painter, from: Pos2, to: Pos2, color: Color32, width: f32) {
    painter.line_segment([from, to], Stroke::new(width, color));
    let dir = (to - from).normalized();
    let n = Vec2::new(-dir.y, dir.x);
    let tip = to;
    let base = to - dir * 9.0;
    painter.add(Shape::convex_polygon(
        vec![tip, base + n * 4.0, base - n * 4.0],
        color,
        Stroke::NONE,
    ));
}

// ---------------------------------------------------------------------------
// RLC
// ---------------------------------------------------------------------------

pub fn draw_rlc(ui: &mut Ui, rect: Rect, system: &RlcSystem, analysis: &Analysis) {
    let painter = ui.painter_at(rect);
    canvas_background(&painter, rect);
    let inner = rect.shrink(18.0);
    let m = system.stages.len();

    title_chip(
        &painter,
        inner.min + Vec2::new(2.0, 0.0),
        "CIRCUITO RLC · RED ESCALERA",
        ACCENT,
        ACCENT_DEEP,
    );
    title_chip(
        &painter,
        inner.min + Vec2::new(218.0, 0.0),
        &format!("ORDEN {}", analysis.order()),
        VIOLET,
        VIOLET_DEEP,
    );

    let top_y = inner.top() + inner.height() * 0.36;
    let ground_y = inner.bottom() - 34.0;
    let left = inner.left() + 30.0;
    let source_x = left + 26.0;
    let bus_left = left - 4.0;
    let bus_right = inner.right() - 8.0;

    // Suelo / bus de referencia.
    wire(
        &painter,
        egui::pos2(bus_left, ground_y),
        egui::pos2(bus_right, ground_y),
        BORDER_STRONG,
    );
    let mut gx = bus_left + 22.0;
    while gx < bus_right {
        painter.line_segment(
            [
                egui::pos2(gx, ground_y),
                egui::pos2(gx + 6.0, ground_y + 7.0),
            ],
            Stroke::new(1.0_f32, BORDER_STRONG),
        );
        gx += 13.0;
    }
    ground_symbol(&painter, egui::pos2(source_x, ground_y + 2.0), MUTED);

    // Fuente vertical.
    let source_center = egui::pos2(source_x, (top_y + ground_y) * 0.5);
    wire(
        &painter,
        egui::pos2(source_x, top_y),
        egui::pos2(source_x, source_center.y - 25.0),
        BORDER_STRONG,
    );
    wire(
        &painter,
        egui::pos2(source_x, source_center.y + 25.0),
        egui::pos2(source_x, ground_y),
        BORDER_STRONG,
    );
    let amplitude = system.drive.amplitude.abs().max(1e-6);
    let u_now = system.drive.normalized(system.sim.time);
    let source_intensity = (u_now.abs() / 1.0).clamp(0.0, 1.0) as f32;
    glow(
        &painter,
        source_center,
        32.0,
        if u_now >= 0.0 { AMBER } else { CORAL },
        source_intensity * 0.45,
    );
    painter.circle_filled(source_center, 24.0, CARD);
    painter.circle_stroke(source_center, 24.0, Stroke::new(1.8_f32, AMBER));
    waveform_points(
        source_center,
        30.0,
        10.0,
        system.drive.waveform,
        system.sim.time,
        system.drive.frequency,
        AMBER,
        &painter,
    );
    // A la derecha de la fuente: debajo chocaba con la telemetría inferior y
    // encima se cruzaba con el signo de polaridad y el bus superior.
    painter.text(
        source_center + Vec2::new(28.0, 0.0),
        Align2::LEFT_CENTER,
        format!("v_s = {} V", fmt_num(system.drive.value(system.sim.time))),
        FontId::new(9.0, egui::FontFamily::Monospace),
        AMBER,
    );
    painter.text(
        egui::pos2(source_x - 15.0, source_center.y - 26.0),
        Align2::RIGHT_CENTER,
        "+",
        FontId::new(11.0, egui::FontFamily::Monospace),
        MUTED,
    );

    // Tramo superior y hueco para R + m etapas.
    let start_x = source_x + 45.0;
    let usable = bus_right - start_x - 10.0;
    let unit = usable / (m as f32 + 1.05);
    let r_width = unit * 0.85;
    let r_center = egui::pos2(start_x + r_width * 0.5, top_y);
    wire(
        &painter,
        egui::pos2(source_x, top_y),
        egui::pos2(start_x, top_y),
        BORDER_STRONG,
    );

    // Resistencia de fuente.
    let res_power = (system.aux().powi(2) * system.r).max(0.0);
    let heat = (res_power / (system.drive.amplitude.abs().powi(2) / system.r + 1e-9))
        .clamp(0.0, 1.0) as f32;
    glow(&painter, r_center, 24.0, AMBER, heat * 0.25);
    let rw = r_width * 0.56;
    let rleft = r_center.x - rw * 0.5;
    let mut zig = Vec::new();
    zig.push(egui::pos2(rleft, top_y));
    for k in 0..7 {
        let x = rleft + rw * (k as f32 + 0.5) / 7.0;
        let y = top_y + if k % 2 == 0 { -8.0 } else { 8.0 };
        zig.push(egui::pos2(x, y));
    }
    zig.push(egui::pos2(rleft + rw, top_y));
    painter.add(Shape::line(zig, Stroke::new(1.6_f32, TEXT_SOFT)));
    painter.text(
        egui::pos2(r_center.x, top_y - 24.0),
        Align2::CENTER_BOTTOM,
        "R_s",
        FontId::new(9.6, semi_font()),
        TEXT,
    );
    painter.text(
        egui::pos2(r_center.x, top_y - 12.0),
        Align2::CENTER_BOTTOM,
        format!("{} Ω", fmt_num(system.r)),
        FontId::new(8.7, egui::FontFamily::Monospace),
        MUTED,
    );
    wire(
        &painter,
        egui::pos2(rleft, top_y),
        egui::pos2(start_x + r_width, top_y),
        Color32::TRANSPARENT,
    );

    let stage_start = start_x + r_width;
    let mut prev_node = stage_start;
    let cap_voltages = system.capacitor_voltages();
    let currents = system.inductor_currents();
    let t = system.sim.time;

    for k in 0..m {
        let x_start = stage_start + unit * k as f32;
        let x_end = x_start + unit;
        let l_left = x_start + unit * 0.10;
        let l_right = x_start + unit * 0.52;
        let c_x = x_start + unit * 0.78;
        wire(
            &painter,
            egui::pos2(prev_node, top_y),
            egui::pos2(l_left, top_y),
            BORDER_STRONG,
        );
        wire(
            &painter,
            egui::pos2(l_right, top_y),
            egui::pos2(c_x, top_y),
            BORDER_STRONG,
        );
        wire(
            &painter,
            egui::pos2(c_x, top_y),
            egui::pos2(x_end, top_y),
            BORDER_STRONG,
        );
        node(&painter, egui::pos2(c_x, top_y), MUTED);

        // Bobina.
        let coil_y = top_y - 1.0;
        let coils = 4;
        let cw = (l_right - l_left) / coils as f32;
        let mut arc_pts = Vec::new();
        for c in 0..coils {
            let cx = l_left + cw * (c as f32 + 0.5);
            for s in 0..=8 {
                let th = std::f32::consts::PI * s as f32 / 8.0;
                arc_pts.push(egui::pos2(
                    cx - cw * 0.5 * th.cos(),
                    coil_y - cw * 0.5 * th.sin(),
                ));
            }
        }
        painter.add(Shape::line(arc_pts, Stroke::new(1.5_f32, TEXT_SOFT)));
        let i_abs = currents.get(k).copied().unwrap_or(0.0).abs();
        let i_norm = (i_abs / (system.drive.amplitude.abs() / (system.r + 0.5) + 1e-9))
            .clamp(0.0, 1.0) as f32;
        glow(
            &painter,
            egui::pos2((l_left + l_right) * 0.5, top_y - 5.0),
            22.0,
            CYAN,
            i_norm * 0.35,
        );
        painter.text(
            egui::pos2((l_left + l_right) * 0.5, top_y - 24.0),
            Align2::CENTER_BOTTOM,
            format!("L{}", sub(k + 1)),
            FontId::new(9.4, semi_font()),
            TEXT,
        );
        painter.text(
            egui::pos2((l_left + l_right) * 0.5, top_y - 12.0),
            Align2::CENTER_BOTTOM,
            format!("{} H", fmt_num(system.stages[k].l)),
            FontId::new(8.3, egui::FontFamily::Monospace),
            MUTED,
        );

        // Condensador vertical.
        let c = system.stages[k].c;
        let v = cap_voltages.get(k).copied().unwrap_or(0.0);
        let charge =
            (v.abs() / (system.drive.amplitude.abs().max(1.0) * 1.3)).clamp(0.0, 1.0) as f32;
        let plate_gap = 10.0;
        let plate_center = (top_y + ground_y) * 0.5 + 10.0;
        wire(
            &painter,
            egui::pos2(c_x, top_y),
            egui::pos2(c_x, plate_center - plate_gap * 0.5),
            BORDER_STRONG,
        );
        wire(
            &painter,
            egui::pos2(c_x, plate_center + plate_gap * 0.5),
            egui::pos2(c_x, ground_y),
            BORDER_STRONG,
        );
        let charge_color = if v >= 0.0 { CYAN } else { CORAL };
        glow(
            &painter,
            egui::pos2(c_x, plate_center),
            22.0,
            charge_color,
            charge * 0.55,
        );
        let plate_w = 15.0;
        painter.line_segment(
            [
                egui::pos2(c_x - plate_w, plate_center - plate_gap * 0.5),
                egui::pos2(c_x + plate_w, plate_center - plate_gap * 0.5),
            ],
            Stroke::new(2.2_f32, if v >= 0.0 { CYAN } else { CORAL }),
        );
        painter.line_segment(
            [
                egui::pos2(c_x - plate_w, plate_center + plate_gap * 0.5),
                egui::pos2(c_x + plate_w, plate_center + plate_gap * 0.5),
            ],
            Stroke::new(2.2_f32, if v >= 0.0 { CYAN } else { CORAL }),
        );
        // Cargas (+ / −) sobre las placas.
        let sign = if v >= 0.0 { "+" } else { "−" };
        painter.text(
            egui::pos2(c_x, plate_center - plate_gap * 0.5 - 10.0),
            Align2::CENTER_BOTTOM,
            sign.repeat(3),
            FontId::new(8.0, egui::FontFamily::Monospace),
            charge_color.gamma_multiply(0.35 + 0.65 * charge),
        );
        painter.text(
            egui::pos2(c_x + 22.0, plate_center - 2.0),
            Align2::LEFT_CENTER,
            format!("C{}", sub(k + 1)),
            FontId::new(9.2, semi_font()),
            TEXT,
        );
        painter.text(
            egui::pos2(c_x + 22.0, plate_center + 10.0),
            Align2::LEFT_CENTER,
            format!("{} F", fmt_num(c)),
            FontId::new(8.2, egui::FontFamily::Monospace),
            MUTED,
        );
        painter.text(
            egui::pos2(c_x + 22.0, plate_center + 24.0),
            Align2::LEFT_CENTER,
            format!("{} V", fmt_num(v)),
            FontId::new(8.5, egui::FontFamily::Monospace),
            charge_color,
        );

        // Flujo de electrones por el tramo superior.
        let current = currents.get(k).copied().unwrap_or(0.0);
        draw_electrons(&painter, l_right, c_x, top_y, current, t, k, CYAN);

        prev_node = x_end;
        // Etiqueta de etapa tenue.
        painter.text(
            egui::pos2(x_start + unit * 0.5, inner.bottom() - 12.0),
            Align2::CENTER_BOTTOM,
            format!("ETAPA {}", k + 1),
            FontId::new(8.2, semi_font()),
            FAINT,
        );
    }

    // Carga opcional en la última etapa.
    if system.load_enabled {
        let x = stage_start + unit * (m as f32 - 0.78);
        let load_y = (top_y + ground_y) * 0.55;
        wire(
            &painter,
            egui::pos2(x, top_y),
            egui::pos2(x, load_y - 18.0),
            BORDER_STRONG,
        );
        wire(
            &painter,
            egui::pos2(x, load_y + 18.0),
            egui::pos2(x, ground_y),
            BORDER_STRONG,
        );
        painter.rect_stroke(
            Rect::from_center_size(egui::pos2(x, load_y), Vec2::new(12.0, 34.0)),
            CornerRadius::same(2),
            Stroke::new(1.4_f32, AMBER),
            egui::StrokeKind::Inside,
        );
        painter.text(
            egui::pos2(x + 10.0, load_y),
            Align2::LEFT_CENTER,
            format!("R_L {}", fmt_num(system.r_load)),
            FontId::new(8.4, egui::FontFamily::Monospace),
            AMBER,
        );
    }

    // Continúa la línea hasta el extremo (punta de medida).
    let out_x = stage_start + unit * m as f32 + 10.0;
    wire(
        &painter,
        egui::pos2(stage_start + unit * m as f32, top_y),
        egui::pos2(out_x.min(bus_right - 10.0), top_y),
        BORDER_STRONG,
    );
    let last_c_x = stage_start + unit * (m as f32 - 0.22);
    painter.text(
        egui::pos2(last_c_x.min(bus_right - 60.0), top_y + 28.0),
        Align2::CENTER_TOP,
        "PROBE",
        FontId::new(8.0, semi_font()),
        ACCENT,
    );

    // Flujo de entrada / retorno.
    draw_electrons(
        &painter,
        source_x,
        start_x,
        top_y,
        currents.first().copied().unwrap_or(0.0),
        t,
        7,
        AMBER,
    );

    // Telemetría inferior.
    telemetry(
        &painter,
        inner,
        &[
            (
                "SALIDA",
                format!("v_C = {} V", fmt_num(system.output())),
                ACCENT,
            ),
            (
                "CORRIENTE",
                format!("i_L = {} A", fmt_num(system.aux())),
                CYAN,
            ),
            (
                "ENERGÍA C",
                format!(
                    "E = {} J",
                    fmt_num(
                        system
                            .capacitor_voltages()
                            .iter()
                            .zip(system.stages.iter())
                            .map(|(v, s)| 0.5 * s.c * v * v)
                            .sum()
                    )
                ),
                VIOLET,
            ),
        ],
    );
    let _ = amplitude;
}

#[allow(clippy::too_many_arguments)]
fn draw_electrons(
    painter: &egui::Painter,
    x0: f32,
    x1: f32,
    y: f32,
    current: f64,
    t: f64,
    seed: usize,
    color: Color32,
) {
    if x1 - x0 < 12.0 || current.abs() < 1e-4 {
        return;
    }
    let speed = 0.18 + current.abs().min(8.0) * 0.035;
    let dir = if current >= 0.0 { 1.0 } else { -1.0 };
    for k in 0..4 {
        let base = (k as f64 / 4.0 + seed as f64 * 0.11) % 1.0;
        let phase = (base + t * speed * dir).rem_euclid(1.0);
        let x = x0 + (x1 - x0) * phase as f32;
        let alpha = if current >= 0.0 { 150 } else { 125 };
        painter.circle_filled(
            egui::pos2(x, y),
            1.8,
            color.gamma_multiply(alpha as f32 / 255.0),
        );
        painter.circle_filled(
            egui::pos2(x, y),
            4.2,
            color.gamma_multiply(alpha as f32 / 900.0),
        );
    }
}

fn sub(n: usize) -> &'static str {
    match n {
        1 => "₁",
        2 => "₂",
        3 => "₃",
        4 => "₄",
        _ => "",
    }
}

fn semi_font() -> FontFamily {
    semibold_family()
}

// ---------------------------------------------------------------------------
// Masa–resorte
// ---------------------------------------------------------------------------

pub fn draw_mas(ui: &mut Ui, rect: Rect, system: &MasSystem, analysis: &Analysis) {
    let painter = ui.painter_at(rect);
    canvas_background(&painter, rect);
    let inner = rect.shrink(18.0);
    let n = system.count();
    title_chip(
        &painter,
        inner.min,
        "CADENA MECÁNICA · MASA–RESORTE",
        ACCENT,
        ACCENT_DEEP,
    );
    title_chip(
        &painter,
        inner.min + Vec2::new(256.0, 0.0),
        &format!("ORDEN {}", analysis.order()),
        VIOLET,
        VIOLET_DEEP,
    );

    let floor_y = inner.bottom() - 28.0;
    let wall_x = inner.left() + 12.0;
    let usable = inner.width() - 70.0;
    let mass_w = 54.0;
    let mass_h = 62.0;
    let gap = ((usable - n as f32 * mass_w) / (n as f32 + 0.2)).clamp(34.0, 140.0);
    let rest_first_left = wall_x + gap;
    let center_y = floor_y - 42.0;

    let disp = system.displacements();
    let vel = system.velocities();
    let static_def = system.static_deflection().abs().max(0.005);
    let expected = (static_def * 2.2).max(0.025) as f32;
    let px_per_m = (gap * 0.58 / expected).min(2200.0);
    let disp_px: Vec<f32> = disp
        .iter()
        .map(|x| (*x * px_per_m as f64).clamp(-gap as f64 * 1.4, gap as f64 * 0.9) as f32)
        .collect();

    // Suelo.
    painter.rect_filled(
        Rect::from_min_max(
            egui::pos2(inner.left(), floor_y + 2.0),
            egui::pos2(inner.right(), floor_y + 6.0),
        ),
        CornerRadius::same(2),
        BORDER_STRONG,
    );
    let mut hx = inner.left();
    while hx < inner.right() {
        painter.line_segment(
            [
                egui::pos2(hx, floor_y + 2.0),
                egui::pos2(hx - 8.0, floor_y + 10.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(28, 41, 50)),
        );
        hx += 14.0;
    }

    // Muro.
    painter.rect_filled(
        Rect::from_min_max(
            egui::pos2(wall_x - 9.0, center_y - 66.0),
            egui::pos2(wall_x, floor_y),
        ),
        CornerRadius::same(2),
        Color32::from_rgb(31, 45, 55),
    );
    let mut wy = center_y - 60.0;
    while wy < floor_y - 4.0 {
        painter.line_segment(
            [
                egui::pos2(wall_x - 9.0, wy),
                egui::pos2(wall_x - 17.0, wy + 8.0),
            ],
            Stroke::new(1.0_f32, BORDER_STRONG),
        );
        wy += 12.0;
    }
    painter.text(
        egui::pos2(wall_x - 12.0, center_y - 78.0),
        Align2::CENTER_BOTTOM,
        "MURO",
        FontId::new(7.8, semi_font()),
        FAINT,
    );

    // Posiciones.
    let mut mass_centers: Vec<Pos2> = Vec::new();
    for i in 0..n {
        let rest_left = rest_first_left + i as f32 * (mass_w + gap);
        let left = rest_left + disp_px[i];
        mass_centers.push(egui::pos2(left + mass_w * 0.5, center_y));
    }
    // Masas y uniones.
    for i in 0..n {
        let left = rest_first_left + i as f32 * (mass_w + gap) + disp_px[i];
        let attach_left = egui::pos2(left, center_y);
        let prev_x = if i == 0 {
            egui::pos2(wall_x, center_y)
        } else {
            egui::pos2(
                rest_first_left + (i - 1) as f32 * (mass_w + gap) + disp_px[i - 1] + mass_w,
                center_y,
            )
        };
        // Resorte.
        draw_spring(
            &painter,
            prev_x,
            attach_left,
            center_y,
            system.springs[i],
            i == 0,
        );
        // Amortiguador en paralelo.
        if i == 0 {
            draw_damper(
                &painter,
                egui::pos2(wall_x, center_y + 22.0),
                egui::pos2(left, center_y + 22.0),
                system.dampers[i],
            );
        } else {
            draw_damper(
                &painter,
                prev_x + Vec2::new(0.0, 22.0),
                attach_left + Vec2::new(0.0, 22.0),
                system.dampers[i],
            );
        }

        // Bloque.
        let block = Rect::from_center_size(
            egui::pos2(left + mass_w * 0.5, center_y),
            Vec2::new(mass_w, mass_h),
        );
        let accent = if i == system.output_index {
            CYAN
        } else if i % 2 == 0 {
            ACCENT
        } else {
            VIOLET
        };
        painter.rect_filled(
            block.translate(Vec2::new(0.0, 4.0)),
            CornerRadius::same(7),
            Color32::from_black_alpha(55),
        );
        painter.rect_filled(block, CornerRadius::same(7), Color32::from_rgb(23, 35, 44));
        painter.rect_stroke(
            block,
            CornerRadius::same(7),
            Stroke::new(1.4_f32, accent.gamma_multiply(0.8)),
            egui::StrokeKind::Inside,
        );
        painter.rect_filled(
            Rect::from_min_max(
                block.left_top() + Vec2::new(3.0, 3.0),
                egui::pos2(block.right() - 3.0, block.top() + 6.0),
            ),
            CornerRadius::same(4),
            accent.gamma_multiply(0.55),
        );
        painter.text(
            block.center() + Vec2::new(0.0, -13.0),
            Align2::CENTER_CENTER,
            format!("m{}", subscript(i + 1)),
            FontId::new(12.0, semi_font()),
            TEXT,
        );
        painter.text(
            block.center() + Vec2::new(0.0, 4.0),
            Align2::CENTER_CENTER,
            format!("{} kg", fmt_num(system.masses[i])),
            FontId::new(8.2, egui::FontFamily::Monospace),
            MUTED,
        );
        painter.text(
            block.center() + Vec2::new(0.0, 18.0),
            Align2::CENTER_CENTER,
            format!("{:.3} m", disp[i]),
            FontId::new(8.0, egui::FontFamily::Monospace),
            accent,
        );
        if i == system.output_index {
            painter.text(
                egui::pos2(block.center().x, block.top() - 10.0),
                Align2::CENTER_BOTTOM,
                "SALIDA",
                FontId::new(7.8, semi_font()),
                CYAN,
            );
            painter.circle_stroke(
                block.center(),
                35.0,
                Stroke::new(0.8_f32, CYAN.gamma_multiply(0.25)),
            );
        }
        // Velocidad.
        let v = vel[i];
        if v.abs() > 1e-4 {
            let len = (v.abs() * 9.0).clamp(8.0, 28.0) as f32 * v.signum() as f32;
            let p0 = egui::pos2(block.center().x, block.bottom() + 16.0);
            draw_arrow(
                &painter,
                p0,
                p0 + Vec2::new(len, 0.0),
                accent.gamma_multiply(0.65),
                1.3,
            );
        }

        // Riel deslizante bajo la masa.
        painter.line_segment(
            [
                egui::pos2(block.left() + 8.0, floor_y - 2.0),
                egui::pos2(block.right() - 8.0, floor_y - 2.0),
            ],
            Stroke::new(2.0_f32, accent.gamma_multiply(0.25)),
        );
    }

    // Fuerza aplicada sobre m1.
    let force = system.drive.value(system.sim.time);
    if force.abs() > 1e-5 && n > 0 {
        let anchor = egui::pos2(
            rest_first_left + disp_px[0] - 10.0,
            center_y - mass_h * 0.5 - 8.0,
        );
        let len = (force.abs() / system.drive.amplitude.abs().max(1e-6) * 38.0) as f32;
        let dir = force.signum() as f32;
        let start = if dir >= 0.0 {
            anchor - Vec2::new(len + 18.0, 0.0)
        } else {
            anchor + Vec2::new(18.0, 0.0)
        };
        let end = start + Vec2::new(len * dir, 0.0);
        draw_arrow(&painter, start, end, AMBER, 1.8);
        painter.text(
            egui::pos2((start.x + end.x) * 0.5, start.y - 8.0),
            Align2::CENTER_BOTTOM,
            format!("F = {} N", fmt_num(force)),
            FontId::new(8.6, egui::FontFamily::Monospace),
            AMBER,
        );
    }

    // Telemetría.
    telemetry(
        &painter,
        inner,
        &[
            (
                "SALIDA",
                format!(
                    "x{} = {} m",
                    subscript(system.output_index + 1),
                    fmt_num(system.output())
                ),
                CYAN,
            ),
            (
                "VELOCIDAD",
                format!("v = {} m/s", fmt_num(system.aux())),
                ACCENT,
            ),
            (
                "ACOPLAMIENTO",
                format!("k = {} N/m", fmt_num(system.springs[0])),
                VIOLET,
            ),
        ],
    );
}

fn draw_spring(painter: &egui::Painter, from: Pos2, to: Pos2, center_y: f32, k: f64, wall: bool) {
    let length = (to.x - from.x).abs().max(8.0);
    let start = if to.x >= from.x {
        from + Vec2::new(if wall { 3.0 } else { 2.0 }, 0.0)
    } else {
        from - Vec2::new(2.0, 0.0)
    };
    let end = if to.x >= from.x {
        to - Vec2::new(2.0, 0.0)
    } else {
        to + Vec2::new(2.0, 0.0)
    };
    let dir = (end.x - start.x).signum();
    let coils = ((length / 17.0).clamp(4.0, 9.0)) as usize;
    let coil_w = length / coils as f32;
    let amp = 8.0;
    let mut pts = vec![egui::pos2(start.x, center_y)];
    for c in 0..coils {
        let base = start.x + dir * coil_w * c as f32;
        pts.push(egui::pos2(base + dir * coil_w * 0.25, center_y - amp));
        pts.push(egui::pos2(base + dir * coil_w * 0.75, center_y + amp));
    }
    pts.push(egui::pos2(end.x, center_y));
    painter.add(Shape::line(
        pts,
        Stroke::new(1.35_f32, TEXT_SOFT.gamma_multiply(0.9)),
    ));
    painter.text(
        egui::pos2((from.x + to.x) * 0.5, center_y - amp - 5.0),
        Align2::CENTER_BOTTOM,
        format!("k = {}", fmt_num(k)),
        FontId::new(7.6, egui::FontFamily::Monospace),
        FAINT,
    );
}

fn draw_damper(painter: &egui::Painter, from: Pos2, to: Pos2, c: f64) {
    let length = (to.x - from.x).abs();
    if length < 16.0 {
        return;
    }
    let dir = (to.x - from.x).signum();
    let center = egui::pos2((from.x + to.x) * 0.5, from.y);
    painter.line_segment(
        [from, egui::pos2(center.x - dir * 16.0, from.y)],
        Stroke::new(1.3_f32, MUTED),
    );
    painter.line_segment(
        [egui::pos2(center.x + dir * 16.0, from.y), to],
        Stroke::new(1.3_f32, MUTED),
    );
    painter.rect_stroke(
        Rect::from_center_size(center, Vec2::new(32.0, 14.0)),
        CornerRadius::same(3),
        Stroke::new(1.2_f32, VIOLET.gamma_multiply(0.7)),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [
            egui::pos2(center.x - dir * 5.0, from.y - 10.0),
            egui::pos2(center.x - dir * 5.0, from.y + 10.0),
        ],
        Stroke::new(1.8_f32, VIOLET),
    );
    painter.text(
        egui::pos2((from.x + to.x) * 0.5, from.y + 11.0),
        Align2::CENTER_TOP,
        format!("c = {}", fmt_num(c)),
        FontId::new(7.4, egui::FontFamily::Monospace),
        FAINT,
    );
}

// ---------------------------------------------------------------------------
// Motor DC
// ---------------------------------------------------------------------------

pub fn draw_motor(ui: &mut Ui, rect: Rect, system: &MotorSystem, analysis: &Analysis) {
    let painter = ui.painter_at(rect);
    canvas_background(&painter, rect);
    let inner = rect.shrink(18.0);
    title_chip(
        &painter,
        inner.min,
        "MOTOR DC · ARMADURA + INERCIA",
        ACCENT,
        ACCENT_DEEP,
    );
    title_chip(
        &painter,
        inner.min + Vec2::new(244.0, 0.0),
        &format!("ORDEN {}", analysis.order()),
        VIOLET,
        VIOLET_DEEP,
    );

    let cy = inner.top() + inner.height() * 0.50;
    let motor_center = egui::pos2(inner.left() + inner.width() * 0.38, cy);
    let stator_r = (inner.height() * 0.27).clamp(52.0, 86.0);
    let source_x = inner.left() + 28.0;
    let source_y = cy;
    let loaded = system.load.is_some();

    // Fuente.
    painter.rect_filled(
        Rect::from_center_size(egui::pos2(source_x, source_y), Vec2::new(44.0, 58.0)),
        CornerRadius::same(5),
        CARD,
    );
    painter.rect_stroke(
        Rect::from_center_size(egui::pos2(source_x, source_y), Vec2::new(44.0, 58.0)),
        CornerRadius::same(5),
        Stroke::new(1.3_f32, AMBER),
        egui::StrokeKind::Inside,
    );
    waveform_points(
        egui::pos2(source_x, source_y - 2.0),
        32.0,
        11.0,
        system.drive.waveform,
        system.sim.time,
        system.drive.frequency,
        AMBER,
        &painter,
    );
    painter.text(
        egui::pos2(source_x, source_y + 34.0),
        Align2::CENTER_TOP,
        format!("v_a = {} V", fmt_num(system.drive.value(system.sim.time))),
        FontId::new(8.5, egui::FontFamily::Monospace),
        AMBER,
    );
    painter.text(
        egui::pos2(source_x - 17.0, source_y - 18.0),
        Align2::RIGHT_CENTER,
        "+",
        FontId::new(10.0, egui::FontFamily::Monospace),
        MUTED,
    );
    painter.text(
        egui::pos2(source_x - 17.0, source_y + 18.0),
        Align2::RIGHT_CENTER,
        "−",
        FontId::new(10.0, egui::FontFamily::Monospace),
        MUTED,
    );

    // Cableado superior e inferior.
    let wire_y_top = cy - stator_r * 0.7;
    let wire_y_bottom = cy + stator_r * 0.7;
    let motor_left = motor_center.x - stator_r;
    wire(
        &painter,
        egui::pos2(source_x + 22.0, source_y - 18.0),
        egui::pos2(source_x + 22.0, wire_y_top),
        BORDER_STRONG,
    );
    wire(
        &painter,
        egui::pos2(source_x + 22.0, wire_y_top),
        egui::pos2(motor_left + 6.0, wire_y_top),
        AMBER.gamma_multiply(0.65),
    );
    wire(
        &painter,
        egui::pos2(source_x + 22.0, source_y + 18.0),
        egui::pos2(source_x + 22.0, wire_y_bottom),
        BORDER_STRONG,
    );
    wire(
        &painter,
        egui::pos2(source_x + 22.0, wire_y_bottom),
        egui::pos2(motor_left + 6.0, wire_y_bottom),
        CYAN.gamma_multiply(0.55),
    );
    draw_electrons(
        &painter,
        motor_left + 6.0,
        source_x + 22.0,
        wire_y_top,
        system.current(),
        system.sim.time,
        3,
        AMBER,
    );

    // Estator.
    let current_intensity = (system.current().abs()
        / (system.drive.amplitude.abs() / system.r.max(0.1) + 1e-9))
        .clamp(0.0, 1.0) as f32;
    glow(
        &painter,
        motor_center,
        stator_r * 1.25,
        AMBER,
        current_intensity * 0.18,
    );
    painter.circle_filled(motor_center, stator_r + 14.0, Color32::from_rgb(17, 27, 35));
    painter.circle_stroke(
        motor_center,
        stator_r + 14.0,
        Stroke::new(1.4_f32, BORDER_STRONG),
    );
    painter.circle_filled(motor_center, stator_r, Color32::from_rgb(23, 35, 44));
    painter.circle_stroke(
        motor_center,
        stator_r,
        Stroke::new(1.2_f32, TEXT_SOFT.gamma_multiply(0.55)),
    );

    // Bobinas del estator.
    for side in [-1.0_f32, 1.0] {
        let center = motor_center + Vec2::new(side * stator_r * 0.72, 0.0);
        let color = if side < 0.0 { AMBER } else { CYAN };
        for k in 0..4 {
            let off = (k as f32 - 1.5) * 9.0;
            painter.circle_stroke(
                egui::pos2(center.x, center.y + off),
                8.0,
                Stroke::new(
                    1.5_f32,
                    color.gamma_multiply(0.45 + 0.5 * current_intensity),
                ),
            );
        }
        painter.text(
            egui::pos2(center.x, center.y - stator_r * 0.52),
            Align2::CENTER_CENTER,
            if side < 0.0 { "N" } else { "S" },
            FontId::new(9.0, semi_font()),
            color.gamma_multiply(0.7),
        );
    }
    // Líneas de campo.
    for k in 0..5 {
        let y = motor_center.y - stator_r * 0.48 + k as f32 * stator_r * 0.24;
        painter.line_segment(
            [
                egui::pos2(motor_center.x - stator_r * 0.47, y),
                egui::pos2(motor_center.x + stator_r * 0.47, y),
            ],
            Stroke::new(
                0.7_f32,
                CYAN.gamma_multiply(0.08 + 0.12 * current_intensity),
            ),
        );
    }

    // Rotor.
    let angle = system.theta_motor() as f32;
    let rotor_r = stator_r * 0.58;
    painter.circle_filled(motor_center, rotor_r, Color32::from_rgb(14, 21, 28));
    painter.circle_stroke(
        motor_center,
        rotor_r,
        Stroke::new(1.2_f32, ACCENT.gamma_multiply(0.35)),
    );
    let dir = Vec2::new(angle.cos(), angle.sin());
    let perp = Vec2::new(-dir.y, dir.x);
    painter.line_segment(
        [
            motor_center + dir * rotor_r * 0.72,
            motor_center - dir * rotor_r * 0.72,
        ],
        Stroke::new(8.0_f32, Color32::from_rgb(32, 47, 58)),
    );
    painter.line_segment(
        [
            motor_center + dir * rotor_r * 0.7,
            motor_center - dir * rotor_r * 0.7,
        ],
        Stroke::new(3.0_f32, ACCENT.gamma_multiply(0.75)),
    );
    painter.circle_filled(motor_center, 8.0, Color32::from_rgb(39, 56, 66));
    painter.circle_stroke(motor_center, 10.0, Stroke::new(1.0_f32, TEXT_SOFT));
    // Escobillas.
    for side in [-1.0_f32, 1.0] {
        painter.line_segment(
            [
                motor_center + Vec2::new(side * rotor_r * 0.45, -rotor_r * 0.86),
                motor_center + Vec2::new(side * rotor_r * 0.45, -rotor_r * 0.55),
            ],
            Stroke::new(2.2_f32, MUTED),
        );
    }
    painter.text(
        motor_center + perp * rotor_r * 0.9 + Vec2::new(0.0, 8.0),
        Align2::CENTER_CENTER,
        "ROTOR",
        FontId::new(7.6, semi_font()),
        ACCENT.gamma_multiply(0.75),
    );

    // Eje y volante.
    let shaft_end_x = if loaded {
        motor_center.x + stator_r + inner.width() * 0.23
    } else {
        motor_center.x + stator_r + inner.width() * 0.17
    };
    painter.line_segment(
        [
            egui::pos2(motor_center.x + rotor_r * 0.4, cy),
            egui::pos2(shaft_end_x, cy),
        ],
        Stroke::new(6.0_f32, Color32::from_rgb(34, 49, 60)),
    );
    painter.line_segment(
        [
            egui::pos2(motor_center.x + rotor_r * 0.4, cy),
            egui::pos2(shaft_end_x, cy),
        ],
        Stroke::new(2.0_f32, TEXT_SOFT.gamma_multiply(0.55)),
    );
    if loaded {
        let fly_center = egui::pos2(motor_center.x + stator_r + inner.width() * 0.27, cy);
        let fly_r = (stator_r * 0.72).clamp(32.0, 54.0);
        // Acoplamiento flexible.
        let c0 = egui::pos2(motor_center.x + stator_r + 10.0, cy);
        let c1 = egui::pos2(fly_center.x - fly_r - 8.0, cy);
        let coils = 7;
        let mut pts = Vec::new();
        for k in 0..=coils * 2 {
            let f = k as f32 / (coils * 2) as f32;
            let y = cy + if k % 2 == 0 { -7.0 } else { 7.0 };
            pts.push(egui::pos2(c0.x + (c1.x - c0.x) * f, y));
        }
        painter.add(Shape::line(pts, Stroke::new(1.3_f32, VIOLET)));
        painter.text(
            egui::pos2((c0.x + c1.x) * 0.5, cy + 15.0),
            Align2::CENTER_TOP,
            "eje flexible",
            FontId::new(7.4, egui::FontFamily::Monospace),
            VIOLET,
        );

        // Volante.
        glow(&painter, fly_center, fly_r * 1.1, VIOLET, 0.1);
        painter.circle_filled(fly_center, fly_r + 8.0, Color32::from_rgb(17, 27, 35));
        painter.circle_stroke(fly_center, fly_r + 8.0, Stroke::new(1.2_f32, BORDER_STRONG));
        painter.circle_filled(fly_center, fly_r, Color32::from_rgb(24, 37, 47));
        painter.circle_stroke(
            fly_center,
            fly_r,
            Stroke::new(1.5_f32, VIOLET.gamma_multiply(0.65)),
        );
        let fa = system.theta_load() as f32;
        for k in 0..6 {
            let a = fa + k as f32 * std::f32::consts::PI / 3.0;
            let d = Vec2::new(a.cos(), a.sin());
            painter.line_segment(
                [
                    fly_center + d * (fly_r * 0.18),
                    fly_center + d * (fly_r * 0.82),
                ],
                Stroke::new(1.5_f32, VIOLET.gamma_multiply(0.45)),
            );
        }
        painter.circle_filled(fly_center, 5.0, VIOLET);
        painter.text(
            egui::pos2(fly_center.x, fly_center.y + fly_r + 23.0),
            Align2::CENTER_TOP,
            format!("ω_c = {} rad/s", fmt_num(system.load_speed())),
            FontId::new(8.3, egui::FontFamily::Monospace),
            VIOLET,
        );
    } else {
        // Tapa del eje.
        painter.circle_filled(egui::pos2(shaft_end_x, cy), 7.0, CARD_STRONG);
        painter.circle_stroke(
            egui::pos2(shaft_end_x, cy),
            7.0,
            Stroke::new(1.0_f32, BORDER_STRONG),
        );
        painter.text(
            egui::pos2(shaft_end_x, cy + 16.0),
            Align2::CENTER_TOP,
            "sin carga",
            FontId::new(7.8, egui::FontFamily::Monospace),
            FAINT,
        );
    }

    // Flecha de par.
    let torque = system.current() * system.kt;
    let torque_len = (torque.abs() * 2.4).clamp(0.0, 38.0) as f32 * torque.signum() as f32;
    if torque.abs() > 1e-4 {
        let r = rotor_r * 0.72;
        let a = angle + std::f32::consts::PI * 0.55;
        let p0 = motor_center + Vec2::new(a.cos(), a.sin()) * r;
        let tangent = Vec2::new(-a.sin(), a.cos());
        draw_arrow(&painter, p0, p0 + tangent * torque_len, ACCENT, 1.5);
    }

    // Medidor de velocidad.
    let gauge_center = egui::pos2(inner.right() - 62.0, inner.bottom() - 62.0);
    let gauge_r = 37.0;
    let rpm = system.rpm().abs();
    let max_rpm = 1800.0;
    let frac = (rpm / max_rpm).clamp(0.0, 1.0) as f32;
    for k in 0..=20 {
        let f = k as f32 / 20.0;
        let a = std::f32::consts::PI + f * std::f32::consts::PI;
        let p0 = gauge_center + Vec2::new(a.cos(), a.sin()) * (gauge_r - 7.0);
        let p1 = gauge_center + Vec2::new(a.cos(), a.sin()) * gauge_r;
        let color = if f < 0.66 {
            ACCENT_DARK
        } else if f < 0.86 {
            AMBER
        } else {
            CORAL
        };
        painter.line_segment([p0, p1], Stroke::new(2.0_f32, color.gamma_multiply(0.7)));
    }
    let ang = std::f32::consts::PI + frac * std::f32::consts::PI;
    painter.line_segment(
        [
            gauge_center,
            gauge_center + Vec2::new(ang.cos(), ang.sin()) * (gauge_r - 4.0),
        ],
        Stroke::new(2.0_f32, TEXT),
    );
    painter.text(
        gauge_center + Vec2::new(0.0, 15.0),
        Align2::CENTER_CENTER,
        format!("{:.0}", rpm),
        FontId::new(12.0, semi_font()),
        ACCENT,
    );
    painter.text(
        gauge_center + Vec2::new(0.0, 27.0),
        Align2::CENTER_CENTER,
        "rpm",
        FontId::new(7.8, egui::FontFamily::Monospace),
        MUTED,
    );

    // Telemetría.
    let mut items = vec![
        (
            "VELOCIDAD",
            format!("ω = {} rad/s", fmt_num(system.speed())),
            ACCENT,
        ),
        (
            "CORRIENTE",
            format!("i_a = {} A", fmt_num(system.current())),
            CYAN,
        ),
        ("PAR", format!("τ = {} N·m", fmt_num(torque)), AMBER),
    ];
    if loaded {
        items.push((
            "EJE",
            format!("θ = {} rad", fmt_num(system.theta_motor())),
            VIOLET,
        ));
    }
    telemetry(&painter, inner, &items);
}

// ---------------------------------------------------------------------------
// Sistemas de fluidos: neumático e hidráulico
// ---------------------------------------------------------------------------

pub fn draw_fluid(ui: &mut Ui, rect: Rect, system: &FluidSystem, analysis: &Analysis) {
    let painter = ui.painter_at(rect);
    canvas_background(&painter, rect);
    let inner = rect.shrink(18.0);
    let m = system.stages.len();
    let pneumatic = system.kind == FluidKind::Pneumatic;
    let color = if pneumatic { VIOLET } else { CORAL };
    let flow_color = if pneumatic { CYAN } else { AMBER };
    let chip_title = if pneumatic {
        "SISTEMA NEUMÁTICO · R–L–C FLUIDO"
    } else {
        "SISTEMA HIDRÁULICO · R–L–C FLUIDO"
    };
    title_chip(
        &painter,
        inner.min,
        chip_title,
        color,
        color.gamma_multiply(0.10),
    );
    title_chip(
        &painter,
        inner.min + Vec2::new(292.0, 0.0),
        &format!("ORDEN {}", analysis.order()),
        VIOLET,
        VIOLET_DEEP,
    );

    let top_y = inner.top() + inner.height() * 0.36;
    let ground_y = inner.bottom() - 34.0;
    let left = inner.left() + 26.0;
    let source_x = left + 30.0;
    let bus_left = left - 4.0;
    let bus_right = inner.right() - 8.0;

    // Retorno / referencia.
    wire(
        &painter,
        egui::pos2(bus_left, ground_y),
        egui::pos2(bus_right, ground_y),
        BORDER_STRONG,
    );
    let mut gx = bus_left + 20.0;
    while gx < bus_right {
        painter.line_segment(
            [
                egui::pos2(gx, ground_y),
                egui::pos2(gx + 6.0, ground_y + 7.0),
            ],
            Stroke::new(1.0_f32, BORDER_STRONG),
        );
        gx += 13.0;
    }

    // Fuente de presión.
    let source_center = egui::pos2(source_x, (top_y + ground_y) * 0.5);
    wire(
        &painter,
        egui::pos2(source_x, top_y),
        egui::pos2(source_x, source_center.y - 28.0),
        BORDER_STRONG,
    );
    wire(
        &painter,
        egui::pos2(source_x, source_center.y + 28.0),
        egui::pos2(source_x, ground_y),
        BORDER_STRONG,
    );
    let p_now = system.drive.value(system.sim.time);
    let source_intensity =
        (p_now.abs() / system.drive.amplitude.abs().max(1e-6)).clamp(0.0, 1.0) as f32;
    glow(
        &painter,
        source_center,
        34.0,
        if p_now >= 0.0 { color } else { CORAL },
        source_intensity * 0.45,
    );
    painter.circle_filled(source_center, 26.0, CARD);
    painter.circle_stroke(source_center, 26.0, Stroke::new(1.8_f32, flow_color));
    waveform_points(
        source_center,
        34.0,
        11.0,
        system.drive.waveform,
        system.sim.time,
        system.drive.frequency,
        flow_color,
        &painter,
    );
    painter.text(
        source_center + Vec2::new(0.0, 33.0),
        Align2::CENTER_TOP,
        format!("p_s = {} bar", fmt_num(p_now)),
        FontId::new(9.0, egui::FontFamily::Monospace),
        flow_color,
    );
    painter.text(
        egui::pos2(source_x - 17.0, source_center.y - 26.0),
        Align2::RIGHT_CENTER,
        if pneumatic { "AIRE" } else { "ACEITE" },
        FontId::new(7.6, semi_font()),
        color.gamma_multiply(0.8),
    );

    // Tobera-aleta: se intercala entre la fuente y la primera etapa.
    let nozzle_present = system.nozzle.is_some();
    let start_x = source_x + if nozzle_present { 92.0 } else { 50.0 };
    if let Some(nozzle) = &system.nozzle {
        let nx = source_x + 46.0;
        wire(
            &painter,
            egui::pos2(source_x, top_y),
            egui::pos2(nx - 17.0, top_y),
            BORDER_STRONG,
        );
        let p_n = system.nozzle_pressure().unwrap_or(0.0);
        let frac = (p_n / system.drive.amplitude.abs().max(1e-6)).clamp(0.0, 1.2) as f32;
        draw_nozzle_flapper_symbol(&painter, egui::pos2(nx, top_y), frac, color, flow_color);
        wire(
            &painter,
            egui::pos2(nx + 17.0, top_y),
            egui::pos2(start_x, top_y),
            BORDER_STRONG,
        );
        painter.text(
            egui::pos2(nx, top_y - 15.0),
            Align2::CENTER_BOTTOM,
            "TOBERA–ALETA",
            FontId::new(7.8, semi_font()),
            color,
        );
        painter.text(
            egui::pos2(nx, top_y - 6.0),
            Align2::CENTER_BOTTOM,
            format!(
                "p_n = {} bar · R_n {}",
                fmt_num(p_n),
                fmt_num(nozzle.r_nozzle_display())
            ),
            FontId::new(7.2, egui::FontFamily::Monospace),
            flow_color,
        );
    } else {
        wire(
            &painter,
            egui::pos2(source_x, top_y),
            egui::pos2(start_x, top_y),
            BORDER_STRONG,
        );
    }

    // Reparto horizontal de etapas.
    let usable = bus_right - start_x - 8.0;
    let unit = usable / (m as f32 + 1.0);
    let mut prev_node = start_x;
    let pressures = system.node_pressures();
    let flows = system.stage_flows();
    let t = system.sim.time;

    for k in 0..m {
        let x_start = start_x + unit * k as f32;
        let x_end = x_start + unit;
        let r_left = x_start + unit * 0.08;
        let r_right = x_start + unit * 0.30;
        let l_left = x_start + unit * 0.36;
        let l_right = x_start + unit * 0.62;
        let c_x = x_start + unit * 0.84;

        wire(
            &painter,
            egui::pos2(prev_node, top_y),
            egui::pos2(r_left, top_y),
            BORDER_STRONG,
        );
        draw_fluid_resistor(
            &painter,
            egui::pos2(r_left, top_y),
            egui::pos2(r_right, top_y),
            color,
        );
        wire(
            &painter,
            egui::pos2(r_right, top_y),
            egui::pos2(l_left, top_y),
            BORDER_STRONG,
        );
        draw_fluid_inertance(
            &painter,
            egui::pos2(l_left, top_y),
            egui::pos2(l_right, top_y),
            flow_color,
        );
        wire(
            &painter,
            egui::pos2(l_right, top_y),
            egui::pos2(c_x, top_y),
            BORDER_STRONG,
        );
        wire(
            &painter,
            egui::pos2(c_x, top_y),
            egui::pos2(x_end, top_y),
            BORDER_STRONG,
        );
        node(&painter, egui::pos2(c_x, top_y), MUTED);

        let p = pressures.get(k).copied().unwrap_or(0.0);
        let fill = (p / system.drive.amplitude.abs().max(1e-6)).clamp(0.0, 1.15) as f32;
        draw_fluid_accumulator(
            &painter,
            egui::pos2(c_x, (top_y + ground_y) * 0.5 + 10.0),
            system.stages[k].c_display(),
            fill,
            color,
            pneumatic,
            t,
            k,
        );
        wire(
            &painter,
            egui::pos2(c_x, top_y),
            egui::pos2(c_x, (top_y + ground_y) * 0.5 - 27.0),
            BORDER_STRONG,
        );
        wire(
            &painter,
            egui::pos2(c_x, (top_y + ground_y) * 0.5 + 47.0),
            egui::pos2(c_x, ground_y),
            BORDER_STRONG,
        );

        painter.text(
            egui::pos2((r_left + r_right) * 0.5, top_y - 22.0),
            Align2::CENTER_BOTTOM,
            format!("R{}", sub(k + 1)),
            FontId::new(9.2, semi_font()),
            TEXT,
        );
        painter.text(
            egui::pos2((r_left + r_right) * 0.5, top_y - 11.0),
            Align2::CENTER_BOTTOM,
            format!("{} bar·s/L", system.fmt_r(k)),
            FontId::new(7.6, egui::FontFamily::Monospace),
            MUTED,
        );
        painter.text(
            egui::pos2((l_left + l_right) * 0.5, top_y - 40.0),
            Align2::CENTER_BOTTOM,
            format!("L{}", sub(k + 1)),
            FontId::new(9.2, semi_font()),
            TEXT,
        );
        painter.text(
            egui::pos2((l_left + l_right) * 0.5, top_y - 29.0),
            Align2::CENTER_BOTTOM,
            format!("{} bar·s²/L", system.fmt_l(k)),
            FontId::new(7.6, egui::FontFamily::Monospace),
            MUTED,
        );
        painter.text(
            egui::pos2(c_x + 23.0, (top_y + ground_y) * 0.5 + 4.0),
            Align2::LEFT_CENTER,
            format!("C{}", sub(k + 1)),
            FontId::new(9.2, semi_font()),
            TEXT,
        );
        painter.text(
            egui::pos2(c_x + 23.0, (top_y + ground_y) * 0.5 + 17.0),
            Align2::LEFT_CENTER,
            format!("{} L/bar", system.fmt_c(k)),
            FontId::new(8.0, egui::FontFamily::Monospace),
            MUTED,
        );
        painter.text(
            egui::pos2(c_x + 23.0, (top_y + ground_y) * 0.5 + 30.0),
            Align2::LEFT_CENTER,
            format!("{} bar", fmt_num(p)),
            FontId::new(8.4, egui::FontFamily::Monospace),
            color,
        );

        let q = flows.get(k).copied().unwrap_or(0.0);
        draw_electrons(&painter, l_left, c_x, top_y, q / 60_000.0, t, k, flow_color);

        painter.text(
            egui::pos2(x_start + unit * 0.5, inner.bottom() - 12.0),
            Align2::CENTER_BOTTOM,
            format!("ETAPA {}", k + 1),
            FontId::new(8.2, semi_font()),
            FAINT,
        );
        prev_node = x_end;
    }

    // Carga/fuga opcional.
    if system.load_enabled {
        let x = start_x + unit * (m as f32 - 0.16);
        let load_y = (top_y + ground_y) * 0.55;
        wire(
            &painter,
            egui::pos2(x, top_y),
            egui::pos2(x, load_y - 18.0),
            BORDER_STRONG,
        );
        wire(
            &painter,
            egui::pos2(x, load_y + 18.0),
            egui::pos2(x, ground_y),
            BORDER_STRONG,
        );
        painter.rect_stroke(
            Rect::from_center_size(egui::pos2(x, load_y), Vec2::new(12.0, 34.0)),
            CornerRadius::same(2),
            Stroke::new(1.4_f32, AMBER),
            egui::StrokeKind::Inside,
        );
        painter.text(
            egui::pos2(x + 10.0, load_y),
            Align2::LEFT_CENTER,
            format!("R_L {} bar·s/L", fmt_num(system.r_load * 1.0e-8)),
            FontId::new(8.2, egui::FontFamily::Monospace),
            AMBER,
        );
    }

    // Fuelle de salida: acordeón cuya altura sigue el desplazamiento.
    if let Some(bellows) = &system.bellows {
        let bx = inner.right() - 66.0;
        let by = inner.bottom() - 146.0;
        let x_b = system.bellows_displacement_mm().unwrap_or(0.0);
        draw_bellows_symbol(&painter, egui::pos2(bx, by), x_b, color, flow_color);
        painter.text(
            egui::pos2(bx - 17.0, by - 5.0),
            Align2::RIGHT_CENTER,
            "FUELLE",
            FontId::new(8.0, semi_font()),
            color,
        );
        painter.text(
            egui::pos2(bx - 17.0, by + 7.0),
            Align2::RIGHT_CENTER,
            format!("x_b = {} mm", fmt_num(x_b)),
            FontId::new(7.6, egui::FontFamily::Monospace),
            flow_color,
        );
        painter.text(
            egui::pos2(bx - 17.0, by + 18.0),
            Align2::RIGHT_CENTER,
            format!("A_b = {} cm²", fmt_num(bellows.area * 1.0e4)),
            FontId::new(7.2, egui::FontFamily::Monospace),
            MUTED,
        );
    }

    // Medidor de presión de salida.
    let gauge_center = egui::pos2(inner.right() - 66.0, inner.bottom() - 74.0);
    let gauge_r = 40.0;
    let p_out = system.output();
    let frac = (p_out / system.drive.amplitude.abs().max(1e-6)).clamp(0.0, 1.2) as f32;
    for k in 0..=24 {
        let f = k as f32 / 24.0;
        let a = std::f32::consts::PI + f * std::f32::consts::PI;
        let p0 = gauge_center + Vec2::new(a.cos(), a.sin()) * (gauge_r - 7.0);
        let p1 = gauge_center + Vec2::new(a.cos(), a.sin()) * gauge_r;
        let tick_color = if f < 0.66 {
            color.gamma_multiply(0.65)
        } else if f < 0.9 {
            AMBER
        } else {
            CORAL
        };
        painter.line_segment([p0, p1], Stroke::new(1.8_f32, tick_color));
    }
    let ang = std::f32::consts::PI + frac.min(1.0) * std::f32::consts::PI;
    painter.line_segment(
        [
            gauge_center,
            gauge_center + Vec2::new(ang.cos(), ang.sin()) * (gauge_r - 5.0),
        ],
        Stroke::new(2.2_f32, TEXT),
    );
    painter.circle_filled(gauge_center, 4.0, color);
    painter.text(
        gauge_center + Vec2::new(0.0, 16.0),
        Align2::CENTER_CENTER,
        format!("{} bar", fmt_num(p_out)),
        FontId::new(11.0, semi_font()),
        color,
    );
    painter.text(
        gauge_center + Vec2::new(0.0, 29.0),
        Align2::CENTER_CENTER,
        "p_c salida",
        FontId::new(7.8, egui::FontFamily::Monospace),
        MUTED,
    );

    // Telemetría.
    telemetry(
        &painter,
        inner,
        &[
            ("SALIDA", format!("p_c = {} bar", fmt_num(p_out)), color),
            (
                "CAUDAL",
                format!("q = {} L/min", fmt_num(system.flow())),
                flow_color,
            ),
        ],
    );
    painter.text(
        egui::pos2(inner.left() + 4.0, inner.top() + 24.0),
        Align2::LEFT_TOP,
        format!(
            "ζ = {:.2} · ωₙ = {:.1} rad/s · fₙ = {:.1} Hz",
            system.damping_ratio(),
            system.natural_frequency(),
            system.natural_frequency() / (2.0 * PI)
        ),
        FontId::new(8.2, egui::FontFamily::Monospace),
        MUTED,
    );
}

fn draw_nozzle_flapper_symbol(
    painter: &egui::Painter,
    center: Pos2,
    pressure_frac: f32,
    color: Color32,
    flow_color: Color32,
) {
    let x = center.x;
    let y = center.y;
    // Restrictor fijo de alimentación.
    painter.line_segment(
        [egui::pos2(x - 14.0, y - 5.0), egui::pos2(x - 14.0, y + 5.0)],
        Stroke::new(1.3_f32, MUTED),
    );
    painter.line_segment(
        [egui::pos2(x - 9.0, y - 5.0), egui::pos2(x - 9.0, y + 5.0)],
        Stroke::new(1.3_f32, MUTED),
    );
    // Cámara intermedia.
    painter.circle_filled(center, 5.5, CARD);
    painter.circle_stroke(center, 5.5, Stroke::new(1.4_f32, color));
    // Tobera: boquilla que descarga contra la aleta.
    painter.line_segment(
        [egui::pos2(x - 3.0, y - 4.0), egui::pos2(x, y - 9.0)],
        Stroke::new(1.2_f32, flow_color),
    );
    painter.line_segment(
        [egui::pos2(x + 3.0, y - 4.0), egui::pos2(x, y - 9.0)],
        Stroke::new(1.2_f32, flow_color),
    );
    // La separación disminuye cuando sube la presión de la cámara.
    let gap = 3.5 + (1.0 - pressure_frac.clamp(0.0, 1.0)) * 5.0;
    painter.line_segment(
        [
            egui::pos2(x - 8.0, y - 9.0 - gap),
            egui::pos2(x + 9.0, y - 6.0 - gap),
        ],
        Stroke::new(1.8_f32, AMBER),
    );
    // Pivote de la aleta.
    painter.circle_filled(egui::pos2(x + 10.0, y - 5.0 - gap), 1.5, AMBER);
}

fn draw_bellows_symbol(
    painter: &egui::Painter,
    center: Pos2,
    displacement_mm: f64,
    color: Color32,
    flow_color: Color32,
) {
    let extension = (displacement_mm * 1.4).clamp(-5.0, 9.0) as f32;
    let top = center.y - 13.0;
    let bottom = center.y + 13.0 + extension;
    let x = center.x;
    let folds = 4;
    painter.line_segment(
        [egui::pos2(x, top - 7.0), egui::pos2(x, top)],
        Stroke::new(1.3_f32, BORDER_STRONG),
    );
    for i in 0..=folds {
        let f = i as f32 / folds as f32;
        let y = top + (bottom - top) * f;
        let half = if i % 2 == 0 { 9.0 } else { 5.5 };
        painter.line_segment(
            [egui::pos2(x - half, y), egui::pos2(x + half, y)],
            Stroke::new(1.5_f32, color),
        );
        if i < folds {
            let next_y = top + (bottom - top) * (i + 1) as f32 / folds as f32;
            let next_half = if (i + 1) % 2 == 0 { 9.0 } else { 5.5 };
            painter.line_segment(
                [egui::pos2(x + half, y), egui::pos2(x + next_half, next_y)],
                Stroke::new(1.0_f32, color.gamma_multiply(0.6)),
            );
            painter.line_segment(
                [egui::pos2(x - half, y), egui::pos2(x - next_half, next_y)],
                Stroke::new(1.0_f32, color.gamma_multiply(0.6)),
            );
        }
    }
    painter.line_segment(
        [egui::pos2(x, bottom), egui::pos2(x, bottom + 5.0)],
        Stroke::new(1.3_f32, BORDER_STRONG),
    );
    // Flecha de desplazamiento.
    let arrow_x = x + 15.0;
    painter.line_segment(
        [
            egui::pos2(arrow_x, center.y - 4.0),
            egui::pos2(arrow_x, center.y + 4.0 + extension * 0.4),
        ],
        Stroke::new(1.2_f32, flow_color),
    );
    let tip = egui::pos2(arrow_x, center.y + 4.0 + extension * 0.4);
    painter.line_segment(
        [tip, tip + Vec2::new(-3.0, -3.0)],
        Stroke::new(1.2_f32, flow_color),
    );
    painter.line_segment(
        [tip, tip + Vec2::new(3.0, -3.0)],
        Stroke::new(1.2_f32, flow_color),
    );
}

fn draw_fluid_resistor(painter: &egui::Painter, from: Pos2, to: Pos2, color: Color32) {
    let width = (to.x - from.x).abs().max(10.0);
    let left = from.x.min(to.x);
    let mut pts = vec![egui::pos2(left, from.y)];
    for k in 0..6 {
        let x = left + width * (k as f32 + 0.5) / 6.0;
        let y = from.y + if k % 2 == 0 { -7.0 } else { 7.0 };
        pts.push(egui::pos2(x, y));
    }
    pts.push(egui::pos2(left + width, from.y));
    painter.add(Shape::line(
        pts,
        Stroke::new(1.6_f32, color.gamma_multiply(0.9)),
    ));
}

fn draw_fluid_inertance(painter: &egui::Painter, from: Pos2, to: Pos2, color: Color32) {
    let length = (to.x - from.x).abs().max(10.0);
    let left = from.x.min(to.x);
    let coils = 4;
    let cw = length / coils as f32;
    let mut pts = Vec::new();
    for c in 0..coils {
        let cx = left + cw * (c as f32 + 0.5);
        for s in 0..=8 {
            let th = std::f32::consts::PI * s as f32 / 8.0;
            pts.push(egui::pos2(
                cx - cw * 0.5 * th.cos(),
                from.y - cw * 0.5 * th.sin(),
            ));
        }
    }
    painter.add(Shape::line(
        pts,
        Stroke::new(1.5_f32, color.gamma_multiply(0.9)),
    ));
}

#[allow(clippy::too_many_arguments)]
fn draw_fluid_accumulator(
    painter: &egui::Painter,
    center: Pos2,
    capacitance: f64,
    fill: f32,
    color: Color32,
    pneumatic: bool,
    t: f64,
    seed: usize,
) {
    let w = 30.0;
    let h = 46.0;
    let rect = Rect::from_center_size(center, Vec2::new(w, h));
    painter.rect_filled(rect, CornerRadius::same(5), Color32::from_rgb(12, 20, 27));
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.3_f32, color.gamma_multiply(0.65)),
        egui::StrokeKind::Inside,
    );
    let level = (fill.clamp(0.0, 1.0) * (h - 6.0)).max(1.0);
    let liquid = Rect::from_min_max(
        egui::pos2(rect.left() + 3.0, rect.bottom() - 3.0 - level),
        egui::pos2(rect.right() - 3.0, rect.bottom() - 3.0),
    );
    painter.rect_filled(
        liquid,
        CornerRadius::same(3),
        color.gamma_multiply(if pneumatic { 0.25 } else { 0.45 }),
    );
    if pneumatic {
        // Burbujas de aire.
        for k in 0..3 {
            let phase = (t * 0.7 + k as f64 * 0.31 + seed as f64 * 0.17).fract() as f32;
            let bx = rect.left() + 7.0 + (k as f32 * 7.0) % (w - 12.0);
            let by = liquid.bottom() - phase * liquid.height().max(1.0);
            painter.circle_filled(egui::pos2(bx, by), 1.4, color.gamma_multiply(0.65));
        }
    } else {
        painter.line_segment(
            [
                egui::pos2(liquid.left(), liquid.top()),
                egui::pos2(liquid.right(), liquid.top()),
            ],
            Stroke::new(1.0_f32, color.gamma_multiply(0.9)),
        );
    }
    painter.text(
        egui::pos2(center.x, rect.top() - 3.0),
        Align2::CENTER_BOTTOM,
        if pneumatic { "AIRE" } else { "ACEITE" },
        FontId::new(7.0, semi_font()),
        color.gamma_multiply(0.8),
    );
    painter.text(
        egui::pos2(center.x, rect.bottom() + 4.0),
        Align2::CENTER_TOP,
        format!("{} L/bar", fmt_num(capacitance)),
        FontId::new(7.0, egui::FontFamily::Monospace),
        FAINT,
    );
}

fn subscript(n: usize) -> &'static str {
    match n {
        1 => "₁",
        2 => "₂",
        3 => "₃",
        4 => "₄",
        5 => "₅",
        _ => "",
    }
}

// ---------------------------------------------------------------------------
// Leyenda
// ---------------------------------------------------------------------------

pub fn draw_drive_legend(painter: &egui::Painter, rect: Rect, drive: &Drive) {
    let y = rect.center().y;
    let color = AMBER;
    painter.circle_filled(egui::pos2(rect.left() + 4.0, y), 3.0, color);
    painter.text(
        egui::pos2(rect.left() + 12.0, y),
        Align2::LEFT_CENTER,
        format!(
            "{} · {} {}",
            drive.waveform.label(),
            fmt_num(drive.amplitude),
            "V"
        ),
        FontId::new(8.7, egui::FontFamily::Monospace),
        MUTED,
    );
}

/// Dibuja el péndulo simple (pivote + varilla + lenteja) o el carro–péndulo
/// invertido (raíles + carro + varilla + lenteja), según el modo del sistema.
pub fn draw_pendulum(ui: &mut Ui, rect: Rect, system: &PendulumSystem) {
    canvas_background(ui.painter(), rect);
    let inner = rect.shrink(14.0);
    let cx = inner.center().x;
    let theta = system.angle() as f32;
    let rod = (inner.height() * 0.34).clamp(40.0, 160.0);

    match system.mode {
        PendulumMode::Simple => {
            let pivot = egui::pos2(cx, inner.top() + 18.0);
            ground_symbol(ui.painter(), pivot, GREEN);
            let bob = egui::pos2(pivot.x + rod * theta.sin(), pivot.y + rod * theta.cos());
            wire(ui.painter(), pivot, bob, GREEN);
            ui.painter()
                .circle_filled(bob, 11.0, GREEN.gamma_multiply(0.25));
            ui.painter()
                .circle_stroke(bob, 11.0, Stroke::new(2.0_f32, GREEN));
        }
        PendulumMode::Inverted => {
            // Raíles en la base.
            let rail_y = inner.bottom() - 22.0;
            let rails = egui::pos2(inner.left() + 6.0, rail_y);
            ui.painter().line_segment(
                [rails, egui::pos2(inner.right() - 6.0, rail_y)],
                Stroke::new(2.0_f32, BORDER_STRONG),
            );
            // Carro (posición x mapeada al lienzo, recortada).
            let span = inner.width() * 0.6;
            let px = (system.cart_position() / 3.0).clamp(-1.0, 1.0) as f32;
            let cart_center = egui::pos2(cx + px * span * 0.5, rail_y - 14.0);
            let cart = Rect::from_center_size(cart_center, Vec2::new(52.0, 26.0));
            ui.painter()
                .rect_filled(cart, CornerRadius::same(5), GREEN.gamma_multiply(0.22));
            ui.painter().rect_stroke(
                cart,
                CornerRadius::same(5),
                Stroke::new(1.6_f32, GREEN),
                egui::StrokeKind::Inside,
            );
            for i in 0..2 {
                let wx = cart.min.x + 8.0 + i as f32 * 36.0;
                ui.painter()
                    .circle_filled(egui::pos2(wx, rail_y - 3.0), 4.0, BORDER_STRONG);
            }
            // Varilla + lenteja desde la parte superior del carro.
            let pivot = egui::pos2(cart_center.x, cart.top());
            let bob = egui::pos2(pivot.x + rod * theta.sin(), pivot.y - rod * theta.cos());
            wire(ui.painter(), pivot, bob, AMBER);
            ui.painter()
                .circle_filled(bob, 8.0, AMBER.gamma_multiply(0.25));
            ui.painter()
                .circle_stroke(bob, 8.0, Stroke::new(1.8_f32, AMBER));
        }
    }

    let items: Vec<(&str, String, Color32)> = match system.mode {
        PendulumMode::Simple => vec![
            ("θ", format!("{:.3} rad", theta), GREEN),
            ("ω", format!("{:.2} rad/s", system.omega()), AMBER),
            ("θ Taylor", format!("{:.3} rad", system.aux()), CYAN),
        ],
        PendulumMode::Inverted => vec![
            ("θ", format!("{:.3} rad", theta), GREEN),
            ("x carro", format!("{:.2} m", system.cart_position()), AMBER),
            ("θ Taylor", format!("{:.3} rad", system.aux()), CYAN),
        ],
    };
    telemetry(ui.painter(), inner, &items);
}
