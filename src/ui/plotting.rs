//! Gráficas vectoriales dibujadas directamente con el painter de egui.
//! Sin dependencias de plotting: control total del estilo y del coste por frame.
//!
//! ===========================================================================
//! NOTAS DE ESTUDIO
//! ---------------------------------------------------------------------------
//! Este archivo dibuja gráficas "a mano" con el painter de egui. No hay
//! librería de plotting: todo es pintar líneas, textos y círculos en píxeles.
//! La receta es SIEMPRE la misma:
//!   1. Tomo los datos en coordenadas "del mundo" (segundos, rad/s, dB...).
//!   2. Calculo un rectángulo donde dibujar (`plot`) dentro del widget.
//!   3. Mapeo cada dato a un píxel con una regla de tres (map_x / map_y).
//!   4. Pinto ejes, rejilla, etiquetas y la curva sobre ese rectángulo.
//!
//! Si entiendes map_x y map_y, entiendes el 80 % del archivo.
//! ===========================================================================

// eframe es el framework que arranca la app; egui es la UI de "modo inmediato":
// no hay un árbol de widgets que persista, en cada frame se redibuja todo.
// Por eso este archivo son funciones que reciben un `Ui` y pintan sobre él.
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, RichText, Sense, Shape,
    Stroke, Ui, Vec2,
};

use crate::analysis::{fmt_complex, Analysis, BodePoint};
use crate::math::{fmt_num, nice_ticks, Complex};
use crate::systems::{Lab, Trace};
use crate::theme::*;

// Paleta local de las gráficas. Color32::from_rgb usa 0-255 por canal.
const PLOT_BG: Color32 = Color32::from_rgb(7, 11, 15); // fondo del área de dibujo
const AXIS: Color32 = Color32::from_rgb(58, 77, 88); // ejes (más visibles)
const AXIS_SOFT: Color32 = Color32::from_rgb(31, 45, 55); // borde del marco

/// Formatea una frecuencia "redonda" (1, 10, 0.1, 0.01...).
/// Si w >= 1 se muestra sin decimales. Si es menor que 1, log10 nos dice
/// cuántos ceros hay tras la coma y pedimos justo esos decimales:
/// 0.1 -> "0.1", 0.01 -> "0.01".
fn format_decade(w: f64) -> String {
    if w >= 1.0 {
        format!("{w:.0}")
    } else {
        let digits = (-w.log10()).round().max(0.0) as usize;
        format!("{w:.digits$}")
    }
}

/// Convierte una x del "mundo real" (segundos, rad/s...) a un píxel dentro
/// del rectángulo `r`. Es una regla de tres:
///   fraccion = (x - x0) / (x1 - x0)  ->  0 en el borde izquierdo, 1 en el derecho
/// y después se multiplica por el ancho del rectángulo.
/// Si x1 == x0 (rango degenerado) dibujamos en el centro para no dividir por 0.
fn map_x(x: f64, x0: f64, x1: f64, r: Rect) -> f32 {
    if (x1 - x0).abs() < 1e-15 {
        r.center().x
    } else {
        r.left() + ((x - x0) / (x1 - x0)) as f32 * r.width()
    }
}

/// Igual que map_x pero para la y. OJO: en pantalla la y crece HACIA ABAJO,
/// así que se invierte: partimos de r.bottom() y restamos. Por eso un valor
/// grande de y (p. ej. 10) termina dibujado más arriba.
fn map_y(y: f64, y0: f64, y1: f64, r: Rect) -> f32 {
    if (y1 - y0).abs() < 1e-15 {
        r.center().y
    } else {
        r.bottom() - ((y - y0) / (y1 - y0)) as f32 * r.height()
    }
}

/// Fondo del área de dibujo: rectángulo redondeado oscuro con borde sutil.
/// `CornerRadius::same(7)` = radio 7 en las cuatro esquinas.
/// `StrokeKind::Inside` dibuja el borde por dentro para no cambiar el tamaño.
fn plot_bg(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, CornerRadius::same(7), PLOT_BG);
    painter.rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(1.0_f32, AXIS_SOFT),
        egui::StrokeKind::Inside,
    );
}

/// Dibuja una polilínea discontinua.
/// Truco: recorremos los segmentos acumulando longitud. Mientras `drawing`
/// sea true pintamos tramos de `dash`; al agotarse, cambiamos a un hueco de
/// `gap`. El estado continúa entre segmentos, así el patrón no se reinicia
/// en cada vértice y la línea se ve uniforme.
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

/// Estilo del monitor temporal: qué señales se muestran, cuántos segundos de
/// ventana, la ganancia de continua de la entrada y si pintamos la entrada.
pub struct ScopeStyle {
    pub lab: Lab,
    pub window: f64,
    pub dc_gain: f64,
    pub show_input: bool,
    /// Si es `Some(t)`, la ventana se centra en `t` (revisión del historial).
    pub center: Option<f64>,
}

/// Dibuja el "osciloscopio": la salida del sistema frente al tiempo.
/// Pasos: elegir la ventana temporal, autoscalar la y con las señales
/// visibles, añadir margen, pintar rejilla/etiquetas y por último las curvas.
/// Si `show_input` está activo, la entrada se pinta discontinua.
pub fn draw_scope(ui: &mut Ui, rect: Rect, trace: &Trace, style: &ScopeStyle, response: &Response) {
    let painter = ui.painter_at(rect);
    plot_bg(&painter, rect);
    // Rectángulo útil: dejamos sitio a la izquierda para las etiquetas de la y
    // y abajo para las del tiempo.
    let plot = Rect::from_min_max(
        rect.min + Vec2::new(49.0, 14.0),
        rect.max - Vec2::new(14.0, 29.0),
    );
    if plot.width() < 20.0 || plot.height() < 20.0 {
        return;
    }

    // Ventana visible: los últimos `window` segundos de la traza o, en modo
    // revisión, una ventana centrada en el instante elegido.
    let t_end = trace.t.last().copied().unwrap_or(0.0);
    let t_start = trace.t.first().copied().unwrap_or(t_end);
    let mut x0 = (t_end - style.window).max(0.0);
    let mut x1 = x0 + style.window.max(0.1);
    if let Some(center) = style.center {
        let half = style.window.max(0.1) * 0.5;
        x0 = center - half;
        x1 = center + half;
    } else {
        // Si la traza empieza más tarde que la ventana (por ejemplo, una
        // réplica creada a mitad de simulación), desplaza el eje para mostrar
        // los datos.
        if t_start > x0 + style.window * 0.35 {
            x0 = (t_start - style.window * 0.04).max(0.0);
            x1 = x0 + style.window.max(0.1);
        }
    }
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
    // Margen del 10 % arriba y abajo para que la curva no toque el borde.
    let mut y0 = y_min - span * 0.10;
    let mut y1 = y_max + span * 0.10;
    if y0.signum() != y1.signum() {
        // Si el rango cruza el cero lo hacemos simétrico: el 0 queda centrado.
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

    // Marca del "presente" cuando se revisa el historial: el instante elegido
    // queda exactamente en el centro de la gráfica.
    if let Some(center) = style.center {
        let x = map_x(center, x0, x1, plot);
        if x >= plot.left() - 1.0 && x <= plot.right() + 1.0 {
            painter.rect_filled(
                Rect::from_min_max(plot.min, egui::pos2(x, plot.bottom())),
                CornerRadius::ZERO,
                Color32::from_white_alpha(4),
            );
            painter.line_segment(
                [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
                Stroke::new(1.2_f32, AMBER.gamma_multiply(0.8)),
            );
            painter.text(
                egui::pos2(x, plot.top() + 3.0),
                Align2::CENTER_TOP,
                format!("AHORA · {center:.2} s"),
                FontId::new(8.6, egui::FontFamily::Monospace),
                AMBER,
            );
        }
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
        // Dos pasadas: una línea gruesa semitransparente (halo) y otra fina
        // encima (núcleo). Es un truco barato para simular "brillo".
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

/// Etiqueta compacta para los ejes del osciloscopio grande: 3–4 cifras
/// significativas en lugar de las cinco de `fmt_num`, que saturan las gráficas
/// cuando el rango es pequeño (0.40000 → 0.400).
fn compact_tick(v: f64) -> String {
    if v.abs() < 1e-12 {
        return "0".to_string();
    }
    let a = v.abs();
    let decimals = if a >= 100.0 {
        0
    } else if a >= 10.0 {
        1
    } else if a >= 1.0 {
        2
    } else if a >= 0.1 {
        3
    } else {
        4
    };
    let mut text = format!("{v:.decimals$}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    text
}

/// Estilo de un osciloscopio grande: señales visibles, escala temporal y
/// etiquetas. La referencia y la salida comparten el eje izquierdo; el esfuerzo
/// de control usa un eje derecho independiente para no aplastar las curvas.
pub struct LargeScopeStyle<'a> {
    pub lab: Lab,
    pub window: f64,
    /// Instante final común para alinear los dos osciloscopios.
    pub time_end: f64,
    /// Si es `Some(t)`, la ventana se centra en `t` (revisión del historial).
    pub center: Option<f64>,
    /// Ganancia DC que traduce una excitación de lazo abierto a unidades de
    /// salida. En lazo cerrado la referencia ya viene en esas unidades.
    pub dc_gain: f64,
    pub show_reference: bool,
    pub show_output: bool,
    pub show_effort: bool,
    pub reference_name: &'a str,
}

/// Osciloscopio grande con dos ejes. Se usa en la vista global
/// **Osciloscopio y control** para comparar el lazo abierto y el lazo de
/// control sin reducir las gráficas al tamaño del monitor del laboratorio.
pub fn draw_large_scope(
    ui: &mut Ui,
    rect: Rect,
    trace: &Trace,
    style: &LargeScopeStyle<'_>,
    response: &Response,
) {
    let painter = ui.painter_at(rect);
    plot_bg(&painter, rect);
    let right_margin = if style.show_effort { 54.0 } else { 14.0 };
    let plot = Rect::from_min_max(
        rect.min + Vec2::new(58.0, 18.0),
        rect.max - Vec2::new(right_margin, 30.0),
    );
    if plot.width() < 30.0 || plot.height() < 30.0 {
        return;
    }

    let t_end = style.time_end;
    let (x0, x1) = if let Some(center) = style.center {
        let half = style.window.max(0.1) * 0.5;
        (center - half, center + half)
    } else {
        let x0 = (t_end - style.window).max(0.0);
        (x0, x0 + style.window.max(0.1))
    };

    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    let mut has_data = false;
    let mut effort_min = f64::INFINITY;
    let mut effort_max = f64::NEG_INFINITY;
    let mut has_effort = false;
    for i in 0..trace.len() {
        let t = trace.t[i];
        if t < x0 - 1e-9 || t > x1 + 1e-9 {
            continue;
        }
        if style.show_output && trace.output[i].is_finite() {
            y_min = y_min.min(trace.output[i]);
            y_max = y_max.max(trace.output[i]);
            has_data = true;
        }
        if style.show_reference {
            let reference = trace.input[i] * style.dc_gain;
            if reference.is_finite() {
                y_min = y_min.min(reference);
                y_max = y_max.max(reference);
                has_data = true;
            }
        }
        if style.show_effort && trace.effort[i].is_finite() {
            effort_min = effort_min.min(trace.effort[i]);
            effort_max = effort_max.max(trace.effort[i]);
            has_effort = true;
        }
    }
    if !has_data {
        y_min = -1.0;
        y_max = 1.0;
    }
    let magnitude = y_min.abs().max(y_max.abs()).max(0.02);
    let min_span = magnitude * 0.08;
    if y_max - y_min < min_span {
        let center = 0.5 * (y_max + y_min);
        y_min = center - 0.5 * min_span;
        y_max = center + 0.5 * min_span;
    }
    let span = (y_max - y_min).max(1e-12);
    let mut y0 = y_min - span * 0.10;
    let mut y1 = y_max + span * 0.10;
    if y0.signum() != y1.signum() {
        let m = y0.abs().max(y1.abs());
        y0 = -m;
        y1 = m;
    }

    if !has_effort {
        effort_min = -1.0;
        effort_max = 1.0;
    }
    let effort_magnitude = effort_min.abs().max(effort_max.abs()).max(0.02);
    let effort_span = (effort_max - effort_min).max(effort_magnitude * 0.08);
    let effort_center = 0.5 * (effort_max + effort_min);
    let mut e0 = effort_center - effort_span * 0.6;
    let mut e1 = effort_center + effort_span * 0.6;
    if e0.signum() != e1.signum() {
        let m = e0.abs().max(e1.abs());
        e0 = -m;
        e1 = m;
    }

    // Rejilla horizontal del eje principal.
    for tick in nice_ticks(y0, y1, 5) {
        if tick < y0 || tick > y1 {
            continue;
        }
        let y = map_y(tick, y0, y1, plot);
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            Stroke::new(1.0_f32, if tick.abs() < 1e-10 { AXIS } else { GRID }),
        );
        painter.text(
            egui::pos2(plot.left() - 7.0, y),
            Align2::RIGHT_CENTER,
            compact_tick(tick),
            FontId::new(9.2, egui::FontFamily::Monospace),
            MUTED,
        );
    }
    // Rejilla del esfuerzo de control y etiquetas del eje derecho.
    if style.show_effort {
        for tick in nice_ticks(e0, e1, 4) {
            if tick < e0 || tick > e1 {
                continue;
            }
            let y = map_y(tick, e0, e1, plot);
            painter.text(
                egui::pos2(plot.right() + 7.0, y),
                Align2::LEFT_CENTER,
                compact_tick(tick),
                FontId::new(8.8, egui::FontFamily::Monospace),
                CORAL.gamma_multiply(0.85),
            );
        }
    }
    // Rejilla temporal.
    for k in 0..=4 {
        let f = k as f64 / 4.0;
        let t = x0 + (x1 - x0) * f;
        let x = map_x(t, x0, x1, plot);
        painter.line_segment(
            [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, GRID),
        );
        painter.text(
            egui::pos2(x, plot.bottom() + 6.0),
            if k == 0 {
                Align2::LEFT_TOP
            } else if k == 4 {
                Align2::RIGHT_TOP
            } else {
                Align2::CENTER_TOP
            },
            format!("{t:.2}s"),
            FontId::new(9.0, egui::FontFamily::Monospace),
            MUTED,
        );
    }

    // Marca del instante revisado, siempre en el centro geométrico del scope.
    if let Some(center) = style.center {
        let x = map_x(center, x0, x1, plot);
        if x >= plot.left() - 1.0 && x <= plot.right() + 1.0 {
            painter.rect_filled(
                Rect::from_min_max(plot.min, egui::pos2(x, plot.bottom())),
                CornerRadius::ZERO,
                Color32::from_white_alpha(4),
            );
            painter.line_segment(
                [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
                Stroke::new(1.3_f32, AMBER.gamma_multiply(0.8)),
            );
            painter.text(
                egui::pos2(x, plot.top() + 3.0),
                Align2::CENTER_TOP,
                format!("AHORA · {center:.2} s"),
                FontId::new(9.0, egui::FontFamily::Monospace),
                AMBER,
            );
        }
    }

    let mut out_pts = Vec::new();
    let mut ref_pts = Vec::new();
    let mut effort_pts = Vec::new();
    for i in 0..trace.len() {
        let t = trace.t[i];
        if t < x0 - 1e-9 || t > x1 + 1e-9 {
            continue;
        }
        let x = map_x(t, x0, x1, plot);
        if style.show_output {
            out_pts.push(egui::pos2(x, map_y(trace.output[i], y0, y1, plot)));
        }
        if style.show_reference {
            ref_pts.push(egui::pos2(
                x,
                map_y(trace.input[i] * style.dc_gain, y0, y1, plot),
            ));
        }
        if style.show_effort {
            effort_pts.push(egui::pos2(x, map_y(trace.effort[i], e0, e1, plot)));
        }
    }
    if ref_pts.len() > 1 {
        dashed_line(
            &painter,
            &ref_pts,
            Stroke::new(1.25_f32, AMBER.gamma_multiply(0.85)),
        );
    }
    if effort_pts.len() > 1 {
        painter.add(Shape::line(
            effort_pts.clone(),
            Stroke::new(3.8_f32, CORAL.gamma_multiply(0.09)),
        ));
        painter.add(Shape::line(effort_pts, Stroke::new(1.25_f32, CORAL)));
    }
    if out_pts.len() > 1 {
        painter.add(Shape::line(
            out_pts.clone(),
            Stroke::new(5.0_f32, ACCENT.gamma_multiply(0.09)),
        ));
        painter.add(Shape::line(out_pts.clone(), Stroke::new(1.9_f32, ACCENT)));
        if let Some(last) = out_pts.last() {
            painter.circle_filled(*last, 4.6, ACCENT.gamma_multiply(0.18));
            painter.circle_filled(*last, 2.4, ACCENT);
        }
    }

    // Etiquetas de los ejes y leyenda.
    painter.text(
        egui::pos2(plot.left(), plot.top() - 10.0),
        Align2::LEFT_BOTTOM,
        format!("{} [{}]", style.lab.output_name(), style.lab.output_unit()),
        FontId::new(9.2, egui::FontFamily::Monospace),
        ACCENT.gamma_multiply(0.9),
    );
    if style.show_reference {
        painter.text(
            egui::pos2(plot.left() + 118.0, plot.top() - 10.0),
            Align2::LEFT_BOTTOM,
            style.reference_name,
            FontId::new(9.2, egui::FontFamily::Monospace),
            AMBER,
        );
    }
    if style.show_effort {
        painter.text(
            egui::pos2(plot.right() + 7.0, plot.top() - 10.0),
            Align2::LEFT_BOTTOM,
            format!("u [{}]", style.lab.input_unit()),
            FontId::new(8.9, egui::FontFamily::Monospace),
            CORAL,
        );
    }

    // Cursor de inspección con lectura de las tres señales.
    if let Some(pos) = response.hover_pos() {
        if plot.contains(pos) {
            let frac = ((pos.x - plot.left()) / plot.width()).clamp(0.0, 1.0) as f64;
            let t_cursor = x0 + frac * (x1 - x0);
            if let Some(idx) = nearest_index(&trace.t, t_cursor) {
                let x = map_x(trace.t[idx], x0, x1, plot);
                painter.line_segment(
                    [egui::pos2(x, plot.top()), egui::pos2(x, plot.bottom())],
                    Stroke::new(1.0_f32, TEXT_SOFT.gamma_multiply(0.4)),
                );
                if style.show_output {
                    let y = map_y(trace.output[idx], y0, y1, plot);
                    painter.circle_stroke(egui::pos2(x, y), 4.2, Stroke::new(1.1_f32, ACCENT));
                }
                if style.show_reference {
                    let y = map_y(trace.input[idx] * style.dc_gain, y0, y1, plot);
                    painter.circle_stroke(egui::pos2(x, y), 4.2, Stroke::new(1.1_f32, AMBER));
                }
                if style.show_effort {
                    let y = map_y(trace.effort[idx], e0, e1, plot);
                    painter.circle_stroke(egui::pos2(x, y), 4.2, Stroke::new(1.1_f32, CORAL));
                }

                let lines = [
                    (format!("t = {:.3} s", trace.t[idx]), TEXT_SOFT),
                    (
                        format!(
                            "{} = {:.4} {}",
                            style.lab.output_name(),
                            trace.output[idx],
                            style.lab.output_unit()
                        ),
                        ACCENT,
                    ),
                    (
                        format!(
                            "{} = {:.4} {}",
                            style.reference_name,
                            trace.input[idx] * style.dc_gain,
                            style.lab.output_unit()
                        ),
                        AMBER,
                    ),
                    (
                        format!("u = {:.4} {}", trace.effort[idx], style.lab.input_unit()),
                        CORAL,
                    ),
                ];
                let galleys: Vec<_> = lines
                    .iter()
                    .filter(|(_, color)| *color != AMBER || style.show_reference)
                    .filter(|(_, color)| *color != CORAL || style.show_effort)
                    .map(|(text, color)| {
                        (
                            painter.layout_no_wrap(
                                text.clone(),
                                FontId::new(9.0, egui::FontFamily::Monospace),
                                *color,
                            ),
                            *color,
                        )
                    })
                    .collect();
                let width = galleys
                    .iter()
                    .map(|(g, _)| g.size().x)
                    .fold(0.0_f32, f32::max);
                let height = 4.0 + galleys.len() as f32 * 13.5;
                let bg = Rect::from_min_size(
                    egui::pos2(
                        (plot.right() - width - 18.0).max(plot.left() + 5.0),
                        plot.top() + 5.0,
                    ),
                    Vec2::new(width + 12.0, height + 5.0),
                );
                painter.rect_filled(bg, CornerRadius::same(5), Color32::from_black_alpha(195));
                painter.rect_stroke(
                    bg,
                    CornerRadius::same(5),
                    Stroke::new(1.0_f32, AXIS_SOFT),
                    egui::StrokeKind::Inside,
                );
                let mut y = bg.top() + 4.0;
                for (galley, color) in galleys {
                    painter.galley(egui::pos2(bg.left() + 6.0, y), galley, color);
                    y += 13.5;
                }
            }
        }
    }
}

/// Busca el índice del tiempo más cercano a `t`.
/// `times` está ordenado, así que usamos búsqueda binaria:
/// - Ok(i): encontramos exactamente t.
/// - Err(i): t iría insertado en la posición i; comparamos el vecino
///   izquierdo (i-1) con el derecho (i) y nos quedamos con el más próximo.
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

/// Retrato de fase: x = variable auxiliar, y = salida.
/// Solo usamos los últimos 600 puntos para no dibujar toda la historia.
/// Como x e y pueden tener escalas muy distintas, tomamos el mismo semiancho
/// `half` para ambos ejes (la gráfica queda cuadrada) centrado en los datos.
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
        // Como mucho ~260 tramos: si hay más puntos nos saltamos algunos.
        // La transparencia crece con el índice: lo viejo se ve tenue y lo
        // reciente brillante.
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
}

// ---------------------------------------------------------------------------
// Bode
// ---------------------------------------------------------------------------

/// Bode = dos gráficas: magnitud (dB) arriba y fase (grados) abajo.
/// Las frecuencias van en escala logarítmica (cada década ocupa lo mismo),
/// por eso el eje x se mapea con ln(w) y no con w directamente.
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

/// Qué panel estamos pintando: así la misma función sirve para las dos.
#[derive(Clone, Copy)]
enum BodePanel {
    Magnitude,
    Phase,
}

/// Pinta un panel del Bode. La x siempre es la frecuencia en escala
/// logarítmica; la y cambia según el panel (dB o grados).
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
            // Redondeamos a múltiplos de 45° y limitamos a ±720° para que el
            // eje no se vuelva infinito cuando la fase pega saltos.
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

    // Mapeo logarítmico: la distancia entre 1 y 10 debe medir lo mismo que
    // entre 10 y 100. Con ln(w/lo)/ln(hi/lo) cada década ocupa igual.
    let x_of = |w: f64| -> f32 {
        let f = (w.max(lo) / lo).ln() / (hi / lo).ln();
        plot.left() + f as f32 * plot.width()
    };
    let y_of = |v: f64| map_y(v, y_min, y_max, plot);

    // Décadas.
    // Décadas: rejilla en cada potencia de 10 dentro del rango.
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

/// Índice del punto de Bode más cercano en frecuencia a `omega`.
/// Comparamos en escala logarítmica (ln) porque el eje x es logarítmico.
/// Es una búsqueda lineal; con pocos puntos va sobrada, aunque como `bode`
/// está ordenado por omega se podría usar búsqueda binaria.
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

/// Mapa de polos (×) y ceros (○) en el plano complejo.
/// - Continuo: x = parte real σ, y = parte imaginaria jω. Los polos a la
///   derecha del eje imaginario son inestables.
/// - Discreto: se dibuja el círculo unitario |z| = 1; dentro es estable.
///
/// Ajustamos el rango al módulo máximo de las raíces para que todas quepan.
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
    // `bound` = semiventana necesaria para que quepan todas las raíces, con
    // un 18 % de margen. El clamp evita rangos absurdos (0 o infinito).
    for z in roots.iter().chain(zeros.iter()) {
        bound = bound.max(z.re.abs() * 1.18).max(z.im.abs() * 1.18);
    }
    bound = bound.clamp(0.5, 1e6);
    // Ajuste por aspecto: si el rectángulo es ancho estiramos la x para que
    // un círculo (p. ej. |z| = 1) se vea círculo y no elipse.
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

/// Respuesta al escalón: la salida cuando la entrada pasa de 0 a 1.
/// Lo útil de la gráfica es ver el valor final (dc_gain, línea discontinua),
/// el sobrepaso y cuánto tarda en establecerse.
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

/// Pinta una matriz como rejilla con corchetes dibujados a mano.
/// Reservamos exactamente el rectángulo necesario (allocate_exact_size) y
/// escribimos cada valor con painter.text en su celda.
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

/// Lista numerada de raíces (polos o ceros), como mucho 10 para no llenar la UI.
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
