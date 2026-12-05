//! Gráficas vectoriales dibujadas directamente con el painter de egui.
//! Sin dependencias de plotting: control total del estilo y del coste por frame.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, RichText, Sense, Shape,
    Stroke, Ui, Vec2,
};

use crate::analysis::{fmt_complex, Analysis, BodePoint};
use crate::math::{fmt_num, nice_ticks, Complex};
use crate::systems::{Lab, Trace};
use crate::theme::*;

const PLOT_BG: Color32 = Color32::from_rgb(7, 11, 15);
const AXIS: Color32 = Color32::from_rgb(58, 77, 88);
const AXIS_SOFT: Color32 = Color32::from_rgb(31, 45, 55);

fn format_decade(w: f64) -> String {
    if w >= 1.0 {
        format!("{w:.0}")
    } else {
        let digits = (-w.log10()).round().max(0.0) as usize;
        format!("{w:.digits$}")
    }
}

fn map_x(x: f64, x0: f64, x1: f64, r: Rect) -> f32 {
    if (x1 - x0).abs() < 1e-15 {
        r.center().x
    } else {
        r.left() + ((x - x0) / (x1 - x0)) as f32 * r.width()
    }
}

fn map_y(y: f64, y0: f64, y1: f64, r: Rect) -> f32 {
    if (y1 - y0).abs() < 1e-15 {
        r.center().y
    } else {
        r.bottom() - ((y - y0) / (y1 - y0)) as f32 * r.height()
    }
}

fn plot_bg(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, CornerRadius::same(7), PLOT_BG);
    painter.rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(1.0_f32, AXIS_SOFT),
        egui::StrokeKind::Inside,
    );
}

fn dashed_line(painter: &egui::Painter, points: &[Pos2], stroke: Stroke) {
    if points.len() < 2 {
        return;
    }
    let dash = 5.0_f32;
    let gap = 4.0_f32;
    let mut drawing = true;
    let mut remaining = dash;
    for pair in points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let seg = (b - a).length();
        if seg < 1e-6 {
            continue;
        }
        let dir = (b - a) / seg;
        let mut t = 0.0_f32;
        while t < seg {
            let step = remaining.min(seg - t);
            if drawing {
                painter.line_segment([a + dir * t, a + dir * (t + step)], stroke);
            }
            t += step;
            remaining -= step;
            if remaining <= 1e-6 {
                drawing = !drawing;
                remaining = if drawing { dash } else { gap };
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Monitor temporal
// ---------------------------------------------------------------------------

pub struct ScopeStyle {
    pub lab: Lab,
    pub window: f64,
    pub dc_gain: f64,
    pub show_input: bool,
}

pub fn draw_scope(ui: &mut Ui, rect: Rect, trace: &Trace, style: &ScopeStyle, response: &Response) {
    let painter = ui.painter_at(rect);
    plot_bg(&painter, rect);
    let plot = Rect::from_min_max(
        rect.min + Vec2::new(49.0, 14.0),
        rect.max - Vec2::new(14.0, 29.0),
    );
    if plot.width() < 20.0 || plot.height() < 20.0 {
        return;
    }

    let t_end = trace.t.last().copied().unwrap_or(0.0);
    let x0 = (t_end - style.window).max(0.0);
    let x1 = (x0 + style.window).max(style.window * 0.5);
    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    let mut has_data = false;
    for i in 0..trace.len() {
        let t = trace.t[i];
        if t < x0 - 1e-9 {
            continue;
        }
        let y = trace.output[i];
        let u = trace.input[i] * style.dc_gain;
        if y.is_finite() {
            y_min = y_min.min(y);
            y_max = y_max.max(y);
            has_data = true;
        }
        if style.show_input && u.is_finite() {
            y_min = y_min.min(u);
            y_max = y_max.max(u);
            has_data = true;
        }
    }
    if !has_data {
        y_min = -1.0;
        y_max = 1.0;
    }
    // Una señal estabilizada conserva un rizo numérico minúsculo. Si se
    // autoescala a ese rizo, todas las etiquetas redondean al mismo valor y la
    // gráfica deja de ser legible. Se impone un intervalo mínimo relativo al
    // nivel de la señal.
    let magnitude = y_min.abs().max(y_max.abs()).max(0.02);
    let min_span = magnitude * 0.08;
    if y_max - y_min < min_span {
        let center = 0.5 * (y_max + y_min);
        y_min = center - 0.5 * min_span;
        y_max = center + 0.5 * min_span;
    }
    let span = y_max - y_min;
    let mut y0 = y_min - span * 0.10;
    let mut y1 = y_max + span * 0.10;
    if y0.signum() != y1.signum() {
        let m = y0.abs().max(y1.abs());
        y0 = -m;
        y1 = m;
    }

    // Rejilla y etiquetas.
    for tick in nice_ticks(y0, y1, 5) {
        if tick < y0 || tick > y1 {
            continue;
        }
        let y = map_y(tick, y0, y1, plot);
        let strong = tick.abs() < 1e-10;
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            Stroke::new(1.0_f32, if strong { AXIS } else { GRID }),
        );
        painter.text(
            egui::pos2(plot.left() - 7.0, y),
            Align2::RIGHT_CENTER,
            fmt_num(tick),
            FontId::new(9.0, egui::FontFamily::Monospace),
            MUTED,
        );
    }
    // Tiempo.
    for k in 0..=4 {
        let f = k as f64 / 4.0;
        let t = x0 + (x1 - x0) * f;
        let x = map_x(t, x0, x1, plot);
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, GRID),
        );
        painter.text(
            egui::pos2(x, plot.bottom() + 5.0),
            Align2::CENTER_TOP,
            format!("{t:.2}s"),
            FontId::new(9.0, egui::FontFamily::Monospace),
            MUTED,
        );
    }

    let mut out_pts = Vec::new();
    let mut in_pts = Vec::new();
    for i in 0..trace.len() {
        let t = trace.t[i];
        if t < x0 - 1e-9 {
            continue;
        }
        out_pts.push(egui::pos2(
            map_x(t, x0, x1, plot),
            map_y(trace.output[i], y0, y1, plot),
        ));
        if style.show_input {
            in_pts.push(egui::pos2(
                map_x(t, x0, x1, plot),
                map_y(trace.input[i] * style.dc_gain, y0, y1, plot),
            ));
        }
    }
    if style.show_input && in_pts.len() > 1 {
        dashed_line(
            &painter,
            &in_pts,
            Stroke::new(1.15_f32, AMBER.gamma_multiply(0.78)),
        );
    }
    if out_pts.len() > 1 {
        painter.add(Shape::line(
            out_pts.clone(),
            Stroke::new(4.5_f32, ACCENT.gamma_multiply(0.09)),
        ));
        painter.add(Shape::line(out_pts.clone(), Stroke::new(1.75_f32, ACCENT)));
        if let Some(last) = out_pts.last() {
            painter.circle_filled(*last, 4.0, ACCENT.gamma_multiply(0.18));
            painter.circle_filled(*last, 2.1, ACCENT);
        }
    }

    // Etiquetas de unidad.
    painter.text(
        egui::pos2(plot.left(), plot.top() - 11.0),
        Align2::LEFT_BOTTOM,
        format!("{} [{}]", style.lab.output_name(), style.lab.output_unit()),
        FontId::new(9.2, egui::FontFamily::Monospace),
        MUTED,
    );
    painter.text(
        egui::pos2(plot.right(), plot.top() - 11.0),
        Align2::RIGHT_BOTTOM,
        "t",
        FontId::new(9.2, egui::FontFamily::Monospace),
        MUTED,
    );

    // Cursor de inspección.
    if let Some(pos) = response.hover_pos() {
        if plot.contains(pos) {
            let frac = ((pos.x - plot.left()) / plot.width()).clamp(0.0, 1.0) as f64;
            let t_cursor = x0 + frac * (x1 - x0);
            if let Some(idx) = nearest_index(&trace.t, t_cursor) {
                let x = map_x(trace.t[idx], x0, x1, plot);
                painter.line_segment(
                    [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
                    Stroke::new(1.0_f32, TEXT_SOFT.gamma_multiply(0.45)),
                );
                let y = map_y(trace.output[idx], y0, y1, plot);
                painter.circle_stroke(egui::pos2(x, y), 4.0, Stroke::new(1.0_f32, ACCENT));
                let text = format!(
                    "t {:>6.2}s   {} {:.4} {}",
                    trace.t[idx],
                    style.lab.output_name(),
                    trace.output[idx],
                    style.lab.output_unit()
                );
                let galley = painter.layout_no_wrap(
                    text,
                    FontId::new(9.2, egui::FontFamily::Monospace),
                    TEXT,
                );
                let bg = Rect::from_min_size(
                    egui::pos2(
                        (plot.right() - galley.size().x - 18.0).max(plot.left() + 5.0),
                        plot.top() + 5.0,
                    ),
                    galley.size() + Vec2::new(10.0, 5.0),
                );
                painter.rect_filled(bg, CornerRadius::same(4), Color32::from_black_alpha(180));
                painter.galley(bg.min + Vec2::new(5.0, 3.0), galley, TEXT);
            }
        }
    }
}

fn nearest_index(times: &[f64], t: f64) -> Option<usize> {
    if times.is_empty() {
        return None;
    }
    match times.binary_search_by(|v| v.partial_cmp(&t).unwrap_or(std::cmp::Ordering::Equal)) {
        Ok(i) => Some(i),
        Err(i) => {
            if i == 0 {
                Some(0)
            } else if i >= times.len() {
                Some(times.len() - 1)
            } else if (times[i] - t).abs() < (t - times[i - 1]).abs() {
                Some(i)
            } else {
                Some(i - 1)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Retrato de fase
// ---------------------------------------------------------------------------

pub fn draw_phase_portrait(ui: &mut Ui, rect: Rect, trace: &Trace, lab: Lab) {
    let painter = ui.painter_at(rect);
    plot_bg(&painter, rect);
    let plot = rect.shrink2(Vec2::new(28.0, 16.0));
    if plot.width() < 15.0 || plot.height() < 15.0 {
        return;
    }
    let n = trace.len();
    let start = n.saturating_sub(600);
    let mut x_min = f64::INFINITY;
    let mut x_max = f64::NEG_INFINITY;
    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for i in start..n {
        x_min = x_min.min(trace.aux[i]);
        x_max = x_max.max(trace.aux[i]);
        y_min = y_min.min(trace.output[i]);
        y_max = y_max.max(trace.output[i]);
    }
    if !x_min.is_finite() {
        x_min = -1.0;
        x_max = 1.0;
        y_min = -1.0;
        y_max = 1.0;
    }
    let cx = (x_min + x_max) * 0.5;
    let cy = (y_min + y_max) * 0.5;
    let half = ((x_max - x_min).max(y_max - y_min) * 0.58).max(1e-6);
    let x0 = cx - half;
    let x1 = cx + half;
    let y0 = cy - half;
    let y1 = cy + half;

    // Ejes en cero si están dentro del rango.
    if x0 <= 0.0 && x1 >= 0.0 {
        let x = map_x(0.0, x0, x1, plot);
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, AXIS),
        );
    }
    if y0 <= 0.0 && y1 >= 0.0 {
        let y = map_y(0.0, y0, y1, plot);
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            Stroke::new(1.0_f32, AXIS),
        );
    }
    for k in 1..4 {
        let f = k as f32 / 4.0;
        let x = plot.left() + f * plot.width();
        let y = plot.top() + f * plot.height();
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, GRID),
        );
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            Stroke::new(1.0_f32, GRID),
        );
    }

    let mut points = Vec::new();
    for i in start..n {
        points.push(egui::pos2(
            map_x(trace.aux[i], x0, x1, plot),
            map_y(trace.output[i], y0, y1, plot),
        ));
    }
    let m = points.len();
    if m > 2 {
        let skip = (m / 260).max(1);
        for i in (1..m).step_by(skip) {
            let alpha = (i as f32 / m as f32).powf(1.8);
            let color = Color32::from_rgba_unmultiplied(
                ACCENT.r(),
                ACCENT.g(),
                ACCENT.b(),
                (20.0 + 180.0 * alpha) as u8,
            );
            painter.line_segment([points[i - 1], points[i]], Stroke::new(1.2_f32, color));
        }
        if let Some(last) = points.last() {
            painter.circle_filled(*last, 5.0, ACCENT.gamma_multiply(0.2));
            painter.circle_filled(*last, 2.2, ACCENT);
        }
    }

    painter.text(
        egui::pos2(rect.left() + 7.0, rect.top() + 5.0),
        Align2::LEFT_TOP,
        format!("{} vs {}", lab.aux_name(), lab.output_name()),
        FontId::new(8.8, egui::FontFamily::Monospace),
        MUTED,
    );
    painter.text(
        egui::pos2(plot.right(), plot.bottom() + 3.0),
        Align2::RIGHT_TOP,
        lab.aux_name(),
        FontId::new(8.6, egui::FontFamily::Monospace),
        FAINT,
    );
    painter.text(
        egui::pos2(plot.left() - 3.0, plot.top()),
        Align2::RIGHT_TOP,
        lab.output_name(),
        FontId::new(8.6, egui::FontFamily::Monospace),
        FAINT,
    );
}

// ---------------------------------------------------------------------------
// Bode
// ---------------------------------------------------------------------------

pub fn draw_bode(ui: &mut Ui, rect: Rect, bode: &[BodePoint]) {
    if bode.is_empty() {
        return;
    }
    let gap = 22.0;
    let h = ((rect.height() - gap) * 0.5).max(85.0);
    let mag_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), h));
    let phase_rect = Rect::from_min_size(
        egui::pos2(rect.left(), rect.top() + h + gap),
        Vec2::new(rect.width(), h),
    );
    let mag_resp = ui.interact(mag_rect, ui.id().with("bode-mag"), Sense::hover());
    draw_bode_panel(ui, mag_rect, bode, BodePanel::Magnitude, &mag_resp);
    let phase_resp = ui.interact(phase_rect, ui.id().with("bode-phase"), Sense::hover());
    draw_bode_panel(ui, phase_rect, bode, BodePanel::Phase, &phase_resp);
}

#[derive(Clone, Copy)]
enum BodePanel {
    Magnitude,
    Phase,
}

fn draw_bode_panel(
    ui: &mut Ui,
    rect: Rect,
    bode: &[BodePoint],
    panel: BodePanel,
    response: &Response,
) {
    let painter = ui.painter_at(rect);
    plot_bg(&painter, rect);
    let plot = Rect::from_min_max(
        rect.min + Vec2::new(52.0, 13.0),
        rect.max - Vec2::new(13.0, 24.0),
    );
    if plot.width() < 20.0 || plot.height() < 20.0 {
        return;
    }
    let lo = bode.first().map(|p| p.omega).unwrap_or(0.1);
    let hi = bode.last().map(|p| p.omega).unwrap_or(100.0);
    let (mut y_min, mut y_max) = match panel {
        BodePanel::Magnitude => {
            let mut lo = f64::INFINITY;
            let mut hi = f64::NEG_INFINITY;
            for p in bode {
                if p.mag_db.is_finite() {
                    lo = lo.min(p.mag_db);
                    hi = hi.max(p.mag_db);
                }
            }
            (lo - 8.0, hi + 8.0)
        }
        BodePanel::Phase => {
            let mut lo = f64::INFINITY;
            let mut hi = f64::NEG_INFINITY;
            for p in bode {
                lo = lo.min(p.phase_deg);
                hi = hi.max(p.phase_deg);
            }
            let mut lo = ((lo / 45.0).floor() * 45.0).max(-720.0);
            let mut hi = ((hi / 45.0).ceil() * 45.0).min(720.0);
            if (hi - lo).abs() < 45.0 {
                lo -= 45.0;
                hi += 45.0;
            }
            (lo, hi)
        }
    };
    if !y_min.is_finite() || !y_max.is_finite() || (y_max - y_min).abs() < 1e-9 {
        y_min = -40.0;
        y_max = 40.0;
    }
    if y_min > y_max {
        std::mem::swap(&mut y_min, &mut y_max);
    }

    let x_of = |w: f64| -> f32 {
        let f = (w.max(lo) / lo).ln() / (hi / lo).ln();
        plot.left() + f as f32 * plot.width()
    };
    let y_of = |v: f64| map_y(v, y_min, y_max, plot);

    // Décadas.
    let d0 = lo.log10().floor() as i32;
    let d1 = hi.log10().ceil() as i32;
    for decade in d0..=d1 {
        let w = 10.0_f64.powi(decade);
        if w < lo || w > hi {
            continue;
        }
        let x = x_of(w);
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, GRID),
        );
        painter.text(
            egui::pos2(x, plot.bottom() + 4.0),
            Align2::CENTER_TOP,
            format_decade(w),
            FontId::new(8.6, egui::FontFamily::Monospace),
            MUTED,
        );
    }
    for tick in nice_ticks(y_min, y_max, 4) {
        if tick < y_min || tick > y_max {
            continue;
        }
        let y = y_of(tick);
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            Stroke::new(
                1.0_f32,
                if tick.abs() < 1e-9 && matches!(panel, BodePanel::Magnitude) {
                    AXIS
                } else {
                    GRID
                },
            ),
        );
        painter.text(
            egui::pos2(plot.left() - 6.0, y),
            Align2::RIGHT_CENTER,
            format!("{tick:.0}"),
            FontId::new(8.6, egui::FontFamily::Monospace),
            MUTED,
        );
    }

    let points: Vec<Pos2> = bode
        .iter()
        .map(|p| {
            let v = match panel {
                BodePanel::Magnitude => p.mag_db,
                BodePanel::Phase => p.phase_deg,
            };
            egui::pos2(x_of(p.omega), y_of(v))
        })
        .collect();
    let color = match panel {
        BodePanel::Magnitude => ACCENT,
        BodePanel::Phase => CYAN,
    };
    if points.len() > 1 {
        painter.add(Shape::line(
            points.clone(),
            Stroke::new(4.0_f32, color.gamma_multiply(0.09)),
        ));
        painter.add(Shape::line(points, Stroke::new(1.5_f32, color)));
    }

    let title = match panel {
        BodePanel::Magnitude => "|H(jω)|  [dB]",
        BodePanel::Phase => "∠H(jω)  [°]",
    };
    painter.text(
        egui::pos2(plot.left(), plot.top() - 11.0),
        Align2::LEFT_BOTTOM,
        title,
        FontId::new(9.0, egui::FontFamily::Monospace),
        MUTED,
    );

    if let Some(pos) = response.hover_pos() {
        if plot.contains(pos) {
            let frac = ((pos.x - plot.left()) / plot.width()).clamp(0.0, 1.0) as f64;
            let omega = lo * (hi / lo).powf(frac);
            let idx = nearest_omega(bode, omega);
            if let Some(idx) = idx {
                let p = &bode[idx];
                let x = x_of(p.omega);
                painter.line_segment(
                    [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
                    Stroke::new(1.0_f32, TEXT_SOFT.gamma_multiply(0.35)),
                );
                let v = match panel {
                    BodePanel::Magnitude => p.mag_db,
                    BodePanel::Phase => p.phase_deg,
                };
                let y = y_of(v);
                painter.circle_filled(egui::pos2(x, y), 3.0, color);
                let text = format!(
                    "ω {:>8.3} rad/s   {} {:.2} {}",
                    p.omega,
                    if matches!(panel, BodePanel::Magnitude) {
                        "|H|"
                    } else {
                        "∠"
                    },
                    v,
                    if matches!(panel, BodePanel::Magnitude) {
                        "dB"
                    } else {
                        "°"
                    }
                );
                let galley = painter.layout_no_wrap(
                    text,
                    FontId::new(8.7, egui::FontFamily::Monospace),
                    TEXT,
                );
                let bg = Rect::from_min_size(
                    egui::pos2(
                        (plot.right() - galley.size().x - 12.0).max(plot.left() + 4.0),
                        plot.top() + 4.0,
                    ),
                    galley.size() + Vec2::new(8.0, 4.0),
                );
                painter.rect_filled(bg, CornerRadius::same(4), Color32::from_black_alpha(185));
                painter.galley(bg.min + Vec2::new(4.0, 2.0), galley, TEXT);
            }
        }
    }
}

fn nearest_omega(bode: &[BodePoint], omega: f64) -> Option<usize> {
    if bode.is_empty() {
        return None;
    }
    let mut best = 0;
    let mut best_d = f64::INFINITY;
    for (i, p) in bode.iter().enumerate() {
        let d = (p.omega.ln() - omega.ln()).abs();
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    Some(best)
}

// ---------------------------------------------------------------------------
// Polos y ceros
// ---------------------------------------------------------------------------

pub fn draw_pole_zero(
    ui: &mut Ui,
    rect: Rect,
    analysis: &Analysis,
    discrete: bool,
    show_zeros: bool,
) {
    let painter = ui.painter_at(rect);
    plot_bg(&painter, rect);
    let plot = rect.shrink2(Vec2::new(26.0, 16.0));
    if plot.width() < 20.0 || plot.height() < 20.0 {
        return;
    }
    let roots: Vec<Complex> = if discrete {
        analysis.discrete.poles.clone()
    } else {
        analysis.poles.clone()
    };
    let zeros: Vec<Complex> = if discrete {
        analysis.discrete.zeros.clone()
    } else {
        analysis.zeros.clone()
    };
    let mut bound: f64 = if discrete { 1.35 } else { 1.0 };
    for z in roots.iter().chain(zeros.iter()) {
        bound = bound.max(z.re.abs() * 1.18).max(z.im.abs() * 1.18);
    }
    bound = bound.clamp(0.5, 1e6);
    let aspect = (plot.width() / plot.height().max(1.0)) as f64;
    let x_half = if aspect >= 1.0 { bound * aspect } else { bound };
    let y_half = if aspect >= 1.0 {
        bound
    } else {
        bound / aspect.max(0.2)
    };
    let x0 = -x_half;
    let x1 = x_half;
    let y0 = -y_half;
    let y1 = y_half;

    let x_of = |x: f64| map_x(x, x0, x1, plot);
    let y_of = |y: f64| map_y(y, y0, y1, plot);

    if discrete {
        // Región inestable fuera del círculo unitario.
        painter.rect_filled(
            plot,
            CornerRadius::same(0),
            Color32::from_rgba_unmultiplied(255, 111, 112, 11),
        );
        let center = egui::pos2(x_of(0.0), y_of(0.0));
        let radius = (x_of(1.0) - x_of(0.0))
            .abs()
            .min((y_of(0.0) - y_of(1.0)).abs());
        painter.circle_filled(
            center,
            radius,
            Color32::from_rgba_unmultiplied(77, 225, 191, 10),
        );
        painter.circle_stroke(
            center,
            radius,
            Stroke::new(1.2_f32, ACCENT_DARK.gamma_multiply(0.8)),
        );
        painter.text(
            egui::pos2(center.x + radius * 0.71, center.y - radius * 0.71),
            Align2::LEFT_BOTTOM,
            "|z|=1",
            FontId::new(8.6, egui::FontFamily::Monospace),
            ACCENT_DARK,
        );
    } else {
        painter.rect_filled(
            Rect::from_min_max(plot.min, egui::pos2(x_of(0.0), plot.bottom())),
            CornerRadius::same(0),
            Color32::from_rgba_unmultiplied(255, 111, 112, 10),
        );
        painter.text(
            egui::pos2(x_of(0.0) + 6.0, plot.top() + 4.0),
            Align2::LEFT_TOP,
            "inestable",
            FontId::new(8.2, egui::FontFamily::Monospace),
            CORAL.gamma_multiply(0.7),
        );
    }

    // Ejes.
    if x0 <= 0.0 && x1 >= 0.0 {
        let x = x_of(0.0);
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, AXIS),
        );
    }
    if y0 <= 0.0 && y1 >= 0.0 {
        let y = y_of(0.0);
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            Stroke::new(1.0_f32, AXIS),
        );
    }
    for tick in nice_ticks(x0, x1, 5) {
        if tick <= x0 || tick >= x1 || tick.abs() < 1e-9 {
            continue;
        }
        let x = x_of(tick);
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, GRID),
        );
    }
    for tick in nice_ticks(y0, y1, 5) {
        if tick <= y0 || tick >= y1 || tick.abs() < 1e-9 {
            continue;
        }
        let y = y_of(tick);
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            Stroke::new(1.0_f32, GRID),
        );
    }

    // Zeros.
    if show_zeros {
        for z in &zeros {
            let p = egui::pos2(x_of(z.re), y_of(z.im));
            if plot.expand(8.0).contains(p) {
                painter.circle_stroke(p, 4.6, Stroke::new(1.4_f32, CYAN));
            }
        }
    }
    // Polos.
    for p in &roots {
        let pos = egui::pos2(x_of(p.re), y_of(p.im));
        if !plot.expand(8.0).contains(pos) {
            continue;
        }
        let color = if discrete {
            if p.abs() < 1.0 {
                VIOLET
            } else {
                CORAL
            }
        } else if p.re < 0.0 {
            VIOLET
        } else if p.re > 1e-9 {
            CORAL
        } else {
            AMBER
        };
        let r = 4.2;
        painter.line_segment(
            [pos + Vec2::new(-r, -r), pos + Vec2::new(r, r)],
            Stroke::new(1.7_f32, color),
        );
        painter.line_segment(
            [pos + Vec2::new(-r, r), pos + Vec2::new(r, -r)],
            Stroke::new(1.7_f32, color),
        );
    }

    painter.text(
        egui::pos2(plot.left(), plot.bottom() + 5.0),
        Align2::LEFT_TOP,
        if discrete { "Re(z)" } else { "σ  [rad/s]" },
        FontId::new(8.6, egui::FontFamily::Monospace),
        MUTED,
    );
    painter.text(
        egui::pos2(plot.left() - 4.0, plot.top()),
        Align2::RIGHT_TOP,
        if discrete { "Im(z)" } else { "jω" },
        FontId::new(8.6, egui::FontFamily::Monospace),
        MUTED,
    );
}

// ---------------------------------------------------------------------------
// Respuesta al escalón
// ---------------------------------------------------------------------------

pub fn draw_step_response(ui: &mut Ui, rect: Rect, analysis: &Analysis) {
    let painter = ui.painter_at(rect);
    plot_bg(&painter, rect);
    let plot = Rect::from_min_max(
        rect.min + Vec2::new(47.0, 14.0),
        rect.max - Vec2::new(13.0, 27.0),
    );
    if plot.width() < 20.0 || plot.height() < 20.0 || analysis.step.is_empty() {
        return;
    }
    let x1 = analysis.step_horizon.max(0.1);
    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for &(_, y) in &analysis.step {
        if y.is_finite() {
            y_min = y_min.min(y);
            y_max = y_max.max(y);
        }
    }
    if !y_min.is_finite() {
        y_min = 0.0;
        y_max = 1.0;
    }
    let span = (y_max - y_min).max(1e-9);
    let mut y0 = y_min - span * 0.12;
    let mut y1 = y_max + span * 0.12;
    if y0.signum() != y1.signum() {
        let m = y0.abs().max(y1.abs());
        y0 = -m;
        y1 = m;
    }
    for tick in nice_ticks(y0, y1, 4) {
        if tick < y0 || tick > y1 {
            continue;
        }
        let y = map_y(tick, y0, y1, plot);
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            Stroke::new(1.0_f32, if tick.abs() < 1e-9 { AXIS } else { GRID }),
        );
        painter.text(
            egui::pos2(plot.left() - 6.0, y),
            Align2::RIGHT_CENTER,
            fmt_num(tick),
            FontId::new(8.8, egui::FontFamily::Monospace),
            MUTED,
        );
    }
    for k in 0..=3 {
        let f = k as f64 / 3.0;
        let t = x1 * f;
        let x = map_x(t, 0.0, x1, plot);
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, GRID),
        );
        painter.text(
            egui::pos2(x, plot.bottom() + 5.0),
            Align2::CENTER_TOP,
            format!("{t:.2}s"),
            FontId::new(8.8, egui::FontFamily::Monospace),
            MUTED,
        );
    }
    // Valor final.
    if let Some(final_value) = analysis.metrics.dc_gain {
        if final_value.is_finite() {
            let y = map_y(final_value, y0, y1, plot);
            if plot.expand(2.0).contains(egui::pos2(plot.left(), y)) {
                dashed_line(
                    &painter,
                    &[egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
                    Stroke::new(1.0_f32, AMBER.gamma_multiply(0.45)),
                );
            }
        }
    }
    let pts: Vec<Pos2> = analysis
        .step
        .iter()
        .map(|&(t, y)| egui::pos2(map_x(t, 0.0, x1, plot), map_y(y, y0, y1, plot)))
        .collect();
    if pts.len() > 1 {
        painter.add(Shape::line(
            pts.clone(),
            Stroke::new(4.0_f32, CYAN.gamma_multiply(0.08)),
        ));
        painter.add(Shape::line(pts, Stroke::new(1.5_f32, CYAN)));
    }
    painter.text(
        egui::pos2(plot.left(), plot.top() - 11.0),
        Align2::LEFT_BOTTOM,
        "respuesta al escalón unitario",
        FontId::new(8.9, egui::FontFamily::Monospace),
        MUTED,
    );
    painter.text(
        egui::pos2(plot.right(), plot.bottom() + 5.0),
        Align2::RIGHT_TOP,
        "t",
        FontId::new(8.9, egui::FontFamily::Monospace),
        MUTED,
    );
}

// ---------------------------------------------------------------------------
// Matrices
// ---------------------------------------------------------------------------

pub fn matrix_ui(
    ui: &mut Ui,
    title: &str,
    rows: usize,
    cols: usize,
    data: &[f64],
    accent: Color32,
) {
    ui.label(RichText::new(title).font(semi(10.4)).color(MUTED));
    let cell_w = if cols > 6 { 45.0 } else { 55.0 };
    let cell_h = 19.0;
    let width = cols as f32 * cell_w + 24.0;
    let height = rows as f32 * cell_h + 10.0;
    egui::ScrollArea::horizontal()
        .id_salt(format!("matrix-{title}"))
        .show(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(6), BG_DEEP);
            let start = rect.min + Vec2::new(12.0, 5.0);
            // Corchetes.
            let top = rect.top() + 4.0;
            let bottom = rect.bottom() - 4.0;
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 3.0, top),
                    egui::pos2(rect.left() + 3.0, bottom),
                ],
                Stroke::new(1.2_f32, BORDER_STRONG),
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 3.0, top),
                    egui::pos2(rect.left() + 9.0, top),
                ],
                Stroke::new(1.2_f32, BORDER_STRONG),
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 3.0, bottom),
                    egui::pos2(rect.left() + 9.0, bottom),
                ],
                Stroke::new(1.2_f32, BORDER_STRONG),
            );
            let right = rect.right() - 3.0;
            painter.line_segment(
                [egui::pos2(right, top), egui::pos2(right, bottom)],
                Stroke::new(1.2_f32, BORDER_STRONG),
            );
            painter.line_segment(
                [egui::pos2(right - 6.0, top), egui::pos2(right, top)],
                Stroke::new(1.2_f32, BORDER_STRONG),
            );
            painter.line_segment(
                [egui::pos2(right - 6.0, bottom), egui::pos2(right, bottom)],
                Stroke::new(1.2_f32, BORDER_STRONG),
            );
            for r in 0..rows {
                for c in 0..cols {
                    let v = data.get(r * cols + c).copied().unwrap_or(0.0);
                    let color = if v.abs() < 1e-12 { FAINT } else { accent };
                    painter.text(
                        start + Vec2::new(c as f32 * cell_w, r as f32 * cell_h + 5.0),
                        Align2::LEFT_CENTER,
                        fmt_num(v),
                        FontId::new(8.9, egui::FontFamily::Monospace),
                        color,
                    );
                }
            }
        });
}

pub fn root_list_ui(ui: &mut Ui, roots: &[Complex], color: Color32, title: &str) {
    ui.label(RichText::new(title).font(semi(10.2)).color(MUTED));
    if roots.is_empty() {
        ui.label(RichText::new("—").font(mono(10.0)).color(FAINT));
        return;
    }
    for (i, z) in roots.iter().take(10).enumerate() {
        ui.label(
            RichText::new(format!("{:>2}.  {}", i + 1, fmt_complex(*z)))
                .font(mono(9.9))
                .color(color),
        );
    }
}
