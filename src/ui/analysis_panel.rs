//! Panel derecho de análisis: modelo, Bode, polos, espacio de estados,
//! discretización Tustin y ensayo temporal.

use eframe::egui::{
    self, Align, Button, Color32, FontId, Frame, Layout, RichText, ScrollArea, Sense, Stroke,
    TextWrapMode, Ui, Vec2,
};

use crate::analysis::{fmt_complex, Analysis};
use crate::control::{ClosedLoopAnalysis, ControlConfig, ControlMode};
use crate::export::ExportKind;
use crate::math::{fmt_num, fmt_poly, superscript, Poly};
use crate::systems::{Lab, Trace};
use crate::theme::*;
use crate::ui::plotting;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisTab {
    Model,
    Bode,
    Poles,
    State,
    Discrete,
    Test,
    Control,
}

impl AnalysisTab {
    pub const ALL: [Self; 7] = [
        Self::Model,
        Self::Bode,
        Self::Poles,
        Self::State,
        Self::Discrete,
        Self::Test,
        Self::Control,
    ];

    fn label(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Model => "Modelo",
            Self::Bode => "Bode",
            Self::Poles => "Polos",
            Self::State => "Estado",
            Self::Discrete => "Discreto",
            Self::Test => "Ensayo",
            Self::Control => "Control",
        })
    }
}

#[derive(Clone, Debug)]
pub struct AnalysisView {
    pub tab: AnalysisTab,
    pub discrete_poles: bool,
    pub show_zeros: bool,
    pub ts: f64,
}

impl Default for AnalysisView {
    fn default() -> Self {
        Self {
            tab: AnalysisTab::Model,
            discrete_poles: false,
            show_zeros: true,
            ts: crate::systems::DEFAULT_TS,
        }
    }
}

pub fn draw_analysis_panel(
    ui: &mut Ui,
    lab: Lab,
    analysis: &Analysis,
    view: &mut AnalysisView,
    control: &ControlConfig,
    closed: Option<&ClosedLoopAnalysis>,
    trace: &Trace,
) -> Option<ExportKind> {
    let shown = if view.tab == AnalysisTab::Control {
        closed.map(|c| &c.analysis).unwrap_or(analysis)
    } else {
        analysis
    };
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(crate::i18n::t("Análisis dinámico"))
                .font(semi(15.0))
                .color(TEXT),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (label, color) = if shown.metrics.stable {
                ("● ESTABLE", GREEN)
            } else if shown.metrics.marginal {
                ("● MARGINAL", AMBER)
            } else {
                ("● INESTABLE", CORAL)
            };
            badge(ui, crate::i18n::t(label), color, color.gamma_multiply(0.08));
        });
    });
    ui.horizontal(|ui| {
        badge(ui, &format!("ORDEN {}", shown.order()), VIOLET, VIOLET_DEEP);
        badge(ui, &format!("{} ESTADOS", shown.order()), CYAN, CYAN_DEEP);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{:.0} µs", shown.compute_us))
                    .font(FontId::new(8.6, egui::FontFamily::Monospace))
                    .color(FAINT),
            );
        });
    });
    ui.add_space(2.0);
    draw_tabs(ui, view);
    ui.add_space(5.0);
    let mut action = None;
    ScrollArea::vertical()
        .id_salt("analysis-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            match view.tab {
                AnalysisTab::Model => tab_model(ui, lab, analysis),
                AnalysisTab::Bode => tab_bode(ui, analysis),
                AnalysisTab::Poles => tab_poles(ui, analysis, view),
                AnalysisTab::State => tab_state(ui, analysis),
                AnalysisTab::Discrete => tab_discrete(ui, analysis, view),
                AnalysisTab::Test => tab_test(ui, analysis),
                AnalysisTab::Control => tab_control(
                    ui,
                    lab,
                    analysis,
                    control,
                    closed,
                    trace,
                    view.show_zeros,
                    &mut action,
                ),
            }
            ui.add_space(10.0);
        });
    action
}

fn draw_tabs(ui: &mut Ui, view: &mut AnalysisView) {
    let cols = 4;
    // El ancho debe descontar el espaciado real de egui; usar un valor fijo
    // menor hacía que cada fila pidiera más ancho que el panel y este creciera
    // unos píxeles por fotograma hasta aplastar el osciloscopio central.
    let spacing = ui.spacing().item_spacing.x;
    let width =
        ((ui.available_width() - (cols as f32 - 1.0) * spacing) / cols as f32 - 0.5).max(40.0);
    let rows = AnalysisTab::ALL.len().div_ceil(cols);
    for row in 0..rows {
        ui.horizontal(|ui| {
            for col in 0..cols {
                let index = row * cols + col;
                let Some(&tab) = AnalysisTab::ALL.get(index) else {
                    continue;
                };
                let active = view.tab == tab;
                let button =
                    Button::new(RichText::new(tab.label()).font(semi(9.6)).color(if active {
                        ACCENT
                    } else {
                        MUTED
                    }))
                    .fill(if active { ACCENT_DEEP } else { CARD_ALT })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if active { ACCENT_DARK } else { BORDER },
                    ))
                    .corner_radius(7)
                    .min_size(Vec2::new(width, 27.0));
                if ui.add(button).clicked() {
                    view.tab = tab;
                }
            }
        });
    }
}

fn card(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(CARD)
        .corner_radius(11)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::same(11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_label(ui, title);
            ui.add_space(3.0);
            body(ui);
        });
}

fn equation_box(ui: &mut Ui, text: &str, color: Color32) {
    Frame::new()
        .fill(BG_DEEP)
        .corner_radius(8)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ScrollArea::horizontal()
                .id_salt(("eq", text.len(), (color.r() as u32) << 8 | color.g() as u32))
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(text)
                                .font(FontId::new(10.3, egui::FontFamily::Monospace))
                                .color(color),
                        )
                        .wrap_mode(TextWrapMode::Extend),
                    );
                });
        });
}

fn tab_model(ui: &mut Ui, lab: Lab, analysis: &Analysis) {
    card(ui, "Función de transferencia continua", |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("H(s) = Y(s) / U(s)").size(10.0).color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} · {}", lab.output_name(), lab.input_name()))
                        .font(FontId::new(8.8, egui::FontFamily::Monospace))
                        .color(FAINT),
                );
            });
        });
        ui.add_space(3.0);
        let text = format!(
            "H(s) =  [ {} ]  /  [ {} ]",
            fmt_poly(&analysis.tf.num, "s"),
            fmt_poly(&analysis.tf.den, "s")
        );
        equation_box(ui, &text, ACCENT);
        if let Some(so) = analysis.canonical() {
            ui.add_space(5.0);
            let text2 = format!(
                "H(s) = {:.4} · ωₙ² / (s² + 2ζωₙ·s + ωₙ²)\n     con ζ = {:.4},  ωₙ = {:.4} rad/s",
                so.gain, so.zeta, so.wn
            );
            equation_box(ui, &text2, AMBER);
        }
    });

    ui.add_space(6.0);
    card(ui, "Ecuación diferencial", |ui| {
        equation_box(ui, &edo_string(analysis), CYAN);
        ui.label(
            RichText::new("Convención: y(t) es la salida y u(t) la excitación.")
                .size(9.1)
                .color(FAINT),
        );
    });

    ui.add_space(6.0);
    card(ui, "Retrato del modelo", |ui| {
        ui.horizontal_wrapped(|ui| {
            info_chip(ui, "Orden", &format!("{}", analysis.order()), VIOLET);
            info_chip(
                ui,
                "Ganancia DC",
                &analysis
                    .metrics
                    .dc_gain
                    .map(fmt_num)
                    .unwrap_or_else(|| "—".to_string()),
                ACCENT,
            );
            info_chip(ui, "Polos", &format!("{}", analysis.poles.len()), CORAL);
            info_chip(ui, "Ceros", &format!("{}", analysis.zeros.len()), CYAN);
            if let Some(zeta) = analysis.metrics.damping {
                info_chip(ui, "ζ dominante", &format!("{zeta:.3}"), AMBER);
            }
            if let Some(wn) = analysis.metrics.natural_freq {
                info_chip(ui, "ωₙ", &format!("{wn:.2}"), AMBER);
            }
        });
        ui.add_space(3.0);
        let names = match lab {
            Lab::Rlc => "v_C, i_L (tensiones de condensador y corrientes de bobina).",
            Lab::Mas => "xᵢ, vᵢ (posición y velocidad de cada masa).",
            Lab::Motor => "i_a, ω_m, θ_m, ω_c, θ_c (armadura, rotor y carga).",
            Lab::Pneumatic => "pᵢ, qᵢ (presiones nodales y caudales de aire).",
            Lab::Hydraulic => "pᵢ, qᵢ (presiones nodales y caudales de aceite).",
            Lab::Pendulum => "θ, ω (simple) o x, ẋ, θ, θ̇ (invertido).",
        };
        ui.label(RichText::new(names).size(9.2).color(MUTED));
    });

    ui.add_space(6.0);
    card(ui, "Respuesta rápida al escalón", |ui| {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 142.0), Sense::hover());
        plotting::draw_step_response(ui, rect, analysis);
        ui.horizontal_wrapped(|ui| {
            if let Some(os) = analysis.metrics.overshoot_pct {
                info_chip(ui, "Sobreimpulso", &format!("{os:.1}%"), CORAL);
            }
            if let Some(ts) = analysis.metrics.settling_time {
                info_chip(ui, "Asentamiento 2%", &format!("{ts:.2}s"), AMBER);
            }
            if let Some(bw) = analysis.metrics.bandwidth_hz {
                info_chip(ui, "Ancho de banda", &format!("{bw:.2}Hz"), CYAN);
            }
        });
    });
}

fn tab_bode(ui: &mut Ui, analysis: &Analysis) {
    card(ui, "Diagrama de Bode", |ui| {
        ui.label(
            RichText::new("Magnitud y fase de H(jω). Pasa el cursor para leer el punto exacto.")
                .size(9.3)
                .color(MUTED),
        );
        ui.add_space(2.0);
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 380.0), Sense::hover());
        plotting::draw_bode(ui, rect, &analysis.bode);
    });
    ui.add_space(6.0);
    card(ui, "Índices frecuenciales", |ui| {
        ui.horizontal_wrapped(|ui| {
            if let Some(dc) = analysis.metrics.dc_gain {
                info_chip(ui, "|H(0)|", &fmt_num(dc), ACCENT);
            }
            if let Some(bw) = analysis.metrics.bandwidth_hz {
                info_chip(ui, "−3 dB", &format!("{bw:.3} Hz"), CYAN);
            }
            if let Some(pm) = analysis.metrics.phase_margin_deg {
                info_chip(ui, "Margen fase", &format!("{pm:.1}°"), AMBER);
            }
            if let Some(gm) = analysis.metrics.gain_margin_db {
                info_chip(ui, "Margen ganancia", &format!("{gm:.1} dB"), VIOLET);
            }
        });
        ui.add_space(3.0);
        ui.label(
            RichText::new("Márgenes calculados sobre la planta con realimentación unitaria (referencia didáctica).")
                .size(9.0)
                .color(FAINT),
        );
    });
}

fn tab_poles(ui: &mut Ui, analysis: &Analysis, view: &mut AnalysisView) {
    card(ui, "Mapa de polos y ceros", |ui| {
        ui.horizontal(|ui| {
            let b_cont = Button::new(
                RichText::new("Continuo")
                    .size(9.8)
                    .color(if !view.discrete_poles { ACCENT } else { MUTED }),
            )
            .fill(if !view.discrete_poles {
                ACCENT_DEEP
            } else {
                CARD_ALT
            })
            .stroke(Stroke::new(
                1.0_f32,
                if !view.discrete_poles {
                    ACCENT_DARK
                } else {
                    BORDER
                },
            ))
            .corner_radius(6);
            let b_disc = Button::new(
                RichText::new("Discreto")
                    .size(9.8)
                    .color(if view.discrete_poles { ACCENT } else { MUTED }),
            )
            .fill(if view.discrete_poles {
                ACCENT_DEEP
            } else {
                CARD_ALT
            })
            .stroke(Stroke::new(
                1.0_f32,
                if view.discrete_poles {
                    ACCENT_DARK
                } else {
                    BORDER
                },
            ))
            .corner_radius(6);
            if ui.add(b_cont).clicked() {
                view.discrete_poles = false;
            }
            if ui.add(b_disc).clicked() {
                view.discrete_poles = true;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.checkbox(&mut view.show_zeros, "Ceros");
            });
        });
        ui.add_space(4.0);
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 282.0), Sense::hover());
        plotting::draw_pole_zero(ui, rect, analysis, view.discrete_poles, view.show_zeros);
        ui.horizontal_wrapped(|ui| {
            dot_label(ui, CORAL, "Polos inestables");
            dot_label(ui, VIOLET, "Polos estables");
            dot_label(ui, CYAN, "Ceros");
        });
    });
    ui.add_space(6.0);
    card(ui, "Ubicación de los polos", |ui| {
        if view.discrete_poles {
            let n = analysis
                .discrete
                .num_z
                .degree()
                .max(analysis.discrete.den_z.degree());
            let text = format!(
                "Plano z · Ts = {:.1} ms · {} polos\n{}",
                analysis.discrete.ts * 1000.0,
                analysis.discrete.poles.len(),
                analysis
                    .discrete
                    .poles
                    .iter()
                    .map(|z| fmt_complex(*z))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            equation_box(ui, &text, VIOLET);
            let stable = analysis.discrete.poles.iter().all(|z| z.abs() < 1.0);
            ui.label(
                RichText::new(if stable {
                    "Todos los polos dentro del círculo unitario · estable"
                } else {
                    "Hay polos fuera del círculo unitario · inestable"
                })
                .size(9.2)
                .color(if stable { GREEN } else { CORAL }),
            );
            let _ = n;
        } else {
            let text = format!(
                "Plano s · {} polos · {} ceros\n{}\n{}\n{}",
                analysis.poles.len(),
                analysis.zeros.len(),
                analysis
                    .poles
                    .iter()
                    .map(|p| fmt_complex(*p))
                    .collect::<Vec<_>>()
                    .join("\n"),
                if analysis.zeros.is_empty() {
                    "— sin ceros finitos —"
                } else {
                    "ceros:"
                },
                if analysis.zeros.is_empty() {
                    String::new()
                } else {
                    analysis
                        .zeros
                        .iter()
                        .map(|z| fmt_complex(*z))
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            );
            equation_box(ui, &text, VIOLET);
        }
    });
    ui.add_space(6.0);
    card(ui, "Interpretación", |ui| {
        if let Some(p) = analysis.metrics.dominant_pole {
            ui.label(
                RichText::new(format!(
                    "Polo dominante: {}  →  Re = {} rad/s, Im = {} rad/s",
                    fmt_complex(p),
                    fmt_num(p.re),
                    fmt_num(p.im)
                ))
                .font(FontId::new(9.7, egui::FontFamily::Monospace))
                .color(TEXT_SOFT),
            );
        }
        if let Some(zeta) = analysis.metrics.damping {
            ui.label(
                RichText::new(format!(
                    "ζ ≈ {:.3} · ωₙ ≈ {:.3} rad/s · tipo: {}",
                    zeta,
                    analysis.metrics.natural_freq.unwrap_or(0.0),
                    damping_label(zeta)
                ))
                .size(9.8)
                .color(AMBER),
            );
        }
        ui.label(
            RichText::new("Los polos del semiplano izquierdo garantizan estabilidad asintótica. Un par complejo conjugado produce oscilación.")
                .size(9.1)
                .color(FAINT),
        );
    });
}

fn tab_state(ui: &mut Ui, analysis: &Analysis) {
    card(ui, "Representación en espacio de estados", |ui| {
        ui.label(
            RichText::new("ẋ = A·x + B·u        y = C·x + D·u")
                .font(FontId::new(10.3, egui::FontFamily::Monospace))
                .color(ACCENT),
        );
        ui.add_space(3.0);
        let n = analysis.order();
        plotting::matrix_ui(ui, "A", n, n, &analysis.ss.a.data, ACCENT);
        ui.add_space(5.0);
        plotting::matrix_ui(ui, "B", n, 1, &analysis.ss.b, CYAN);
        ui.add_space(5.0);
        plotting::matrix_ui(ui, "C", 1, n, &analysis.ss.c, AMBER);
        ui.add_space(5.0);
        plotting::matrix_ui(ui, "D", 1, 1, &[analysis.ss.d], VIOLET);
    });
    let n = analysis.order();
    ui.add_space(6.0);
    card(ui, "Dimensiones y estabilidad", |ui| {
        ui.horizontal_wrapped(|ui| {
            info_chip(ui, "n", &format!("{n}"), ACCENT);
            info_chip(ui, "A", &format!("{n}×{n}"), ACCENT);
            info_chip(ui, "B", &format!("{n}×1"), CYAN);
            info_chip(ui, "C", &format!("1×{n}"), AMBER);
            info_chip(
                ui,
                "Autovalores",
                &format!("{}", analysis.poles.len()),
                VIOLET,
            );
        });
        ui.add_space(3.0);
        let trace = analysis.ss.a.trace();
        let det = analysis.tf.den.c.first().copied().unwrap_or(0.0);
        ui.label(
            RichText::new(format!(
                "traza(A) = {}   ·   det(A) = {}",
                fmt_num(trace),
                fmt_num(det)
            ))
            .font(FontId::new(9.8, egui::FontFamily::Monospace))
            .color(MUTED),
        );
        ui.label(
            RichText::new("El determinante de A coincide (salvo signo) con el término independiente del polinomio característico.")
                .size(9.0)
                .color(FAINT),
        );
    });
}

fn tab_discrete(ui: &mut Ui, analysis: &Analysis, view: &mut AnalysisView) {
    card(ui, "Discretización bilineal (Tustin)", |ui| {
        ui.label(
            RichText::new("s = (2/Ts) · (z − 1)/(z + 1)")
                .font(FontId::new(10.2, egui::FontFamily::Monospace))
                .color(CYAN),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Ts").size(10.5).color(TEXT_SOFT));
            ui.add(
                egui::Slider::new(&mut view.ts, 0.0005..=0.1)
                    .logarithmic(true)
                    .show_value(false)
                    .trailing_fill(true),
            );
            ui.label(
                RichText::new(format!("{:.2} ms", view.ts * 1000.0))
                    .font(FontId::new(9.8, egui::FontFamily::Monospace))
                    .color(ACCENT),
            );
        });
        ui.label(
            RichText::new("El análisis se recalcula automáticamente al mover Ts.")
                .size(8.9)
                .color(FAINT),
        );
    });

    ui.add_space(6.0);
    card(ui, "Función de transferencia discreta", |ui| {
        let text = format!(
            "H(z) = [ {} ] / [ {} ]",
            fmt_poly(&analysis.discrete.num_z, "z"),
            fmt_poly(&analysis.discrete.den_z, "z")
        );
        equation_box(ui, &text, ACCENT);
        let n = analysis
            .discrete
            .num_z
            .degree()
            .max(analysis.discrete.den_z.degree());
        let inv_text = format!(
            "H(z⁻¹) = [ {} ] / [ {} ]",
            fmt_poly_z_inv(&analysis.discrete.num_z, n),
            fmt_poly_z_inv(&analysis.discrete.den_z, n)
        );
        equation_box(ui, &inv_text, CYAN);
    });

    ui.add_space(6.0);
    card(ui, "Ecuación en diferencias", |ui| {
        equation_box(
            ui,
            &difference_equation(&analysis.discrete.num_z, &analysis.discrete.den_z),
            AMBER,
        );
        ui.label(
            RichText::new("Implementación directa II: y[k] se obtiene de u[k−j] e y[k−j].")
                .size(9.0)
                .color(FAINT),
        );
    });

    ui.add_space(6.0);
    card(ui, "Polos discretos", |ui| {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 220.0), Sense::hover());
        plotting::draw_pole_zero(ui, rect, analysis, true, view.show_zeros);
        let stable = analysis.discrete.poles.iter().all(|z| z.abs() < 1.0);
        ui.label(
            RichText::new(format!(
                "{} · {} polos · {} ceros",
                if stable {
                    "Estable en z"
                } else {
                    "Inestable en z"
                },
                analysis.discrete.poles.len(),
                analysis.discrete.zeros.len()
            ))
            .size(9.3)
            .color(if stable { GREEN } else { CORAL }),
        );
    });
}

fn tab_test(ui: &mut Ui, analysis: &Analysis) {
    card(ui, "Respuesta al escalón unitario", |ui| {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 230.0), Sense::hover());
        plotting::draw_step_response(ui, rect, analysis);
    });
    ui.add_space(6.0);
    card(ui, "Índices de desempeño", |ui| {
        let mut pairs: Vec<(&str, String, Color32)> = Vec::new();
        if let Some(v) = analysis.metrics.overshoot_pct {
            pairs.push(("Sobreimpulso", format!("{v:.2} %"), CORAL));
        }
        if let Some(v) = analysis.metrics.peak_time {
            pairs.push(("Tiempo de pico", format!("{v:.3} s"), AMBER));
        }
        if let Some(v) = analysis.metrics.rise_time {
            pairs.push(("Tiempo de subida", format!("{v:.3} s"), CYAN));
        }
        if let Some(v) = analysis.metrics.settling_time {
            pairs.push(("Asentamiento 2%", format!("{v:.3} s"), VIOLET));
        }
        if let Some(v) = analysis.metrics.steady_error {
            pairs.push(("Error de estado", format!("{v:.4}"), MUTED));
        }
        if let Some(v) = analysis.metrics.dc_gain {
            pairs.push(("Ganancia DC", fmt_num(v), ACCENT));
        }
        if let Some(v) = analysis.metrics.damping {
            pairs.push(("Amortiguación ζ", format!("{v:.3}"), AMBER));
        }
        if let Some(v) = analysis.metrics.natural_freq {
            pairs.push(("Frecuencia ωₙ", format!("{v:.3} rad/s"), AMBER));
        }
        if let Some(v) = analysis.metrics.bandwidth_hz {
            pairs.push(("Ancho de banda", format!("{v:.3} Hz"), CYAN));
        }
        if let Some(v) = analysis.metrics.phase_margin_deg {
            pairs.push(("Margen de fase", format!("{v:.1}°"), GREEN));
        }
        if let Some(v) = analysis.metrics.gain_margin_db {
            pairs.push(("Margen de ganancia", format!("{v:.1} dB"), VIOLET));
        }
        let tile_w = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 0.5).max(60.0);
        for pair in pairs.chunks(2) {
            ui.horizontal(|ui| {
                for (label, value, color) in pair {
                    metric_tile(ui, label, value, *color, tile_w);
                }
            });
            ui.add_space(3.0);
        }
    });
    ui.add_space(6.0);
    card(ui, "Diagnóstico", |ui| {
        let diag = if !analysis.metrics.stable {
            "El sistema no es asintóticamente estable: algún polo tiene parte real no negativa. La respuesta crecerá sin cota."
        } else if analysis.metrics.damping.map(|z| z < 0.2).unwrap_or(false) {
            "Sistema muy oscilatorio: baja amortiguación. Espera sobreimpulso alto y un asentamiento lento."
        } else if analysis.metrics.damping.map(|z| z > 1.2).unwrap_or(false) {
            "Sistema sobreamortiguado: respuesta lenta sin oscilación. Reduce el amortiguamiento para ganar velocidad."
        } else {
            "Régimen equilibrado. La respuesta presenta un compromiso razonable entre rapidez y sobreimpulso."
        };
        ui.label(RichText::new(diag).size(9.5).color(TEXT_SOFT));
        if let Some(zeta) = analysis.metrics.damping {
            ui.label(
                RichText::new(format!("Clasificación dominante: {}", damping_label(zeta)))
                    .size(9.3)
                    .color(AMBER),
            );
        }
    });
}

fn tab_control(
    ui: &mut Ui,
    lab: Lab,
    plant: &Analysis,
    control: &ControlConfig,
    closed: Option<&ClosedLoopAnalysis>,
    trace: &Trace,
    show_zeros: bool,
    action: &mut Option<ExportKind>,
) {
    if control.mode == ControlMode::Off {
        card(ui, "Lazo de control", |ui| {
            ui.label(
                RichText::new("El sistema está en lazo abierto.")
                    .size(11.0)
                    .color(TEXT_SOFT),
            );
            ui.label(
                RichText::new(
                    "Activa PID o adelanto/atraso en la sección Regulación del panel izquierdo. El lazo cerrado usa realimentación unitaria y referencia expresada en unidades de salida.",
                )
                .size(9.4)
                .color(MUTED),
            );
            ui.add_space(3.0);
            equation_box(
                ui,
                &format!(
                    "P(s) = [ {} ] / [ {} ]",
                    fmt_poly(&plant.tf.num, "s"),
                    fmt_poly(&plant.tf.den, "s")
                ),
                AMBER,
            );
            ui.label(
                RichText::new(format!(
                    "Planta: {} → {} · orden {}",
                    lab.input_name(),
                    lab.output_name(),
                    plant.order()
                ))
                .size(9.1)
                .color(FAINT),
            );
        });
    } else if let Some(closed) = closed {
        card(ui, "Controlador", |ui| {
            ui.horizontal(|ui| {
                badge(ui, control.mode.label(), ACCENT, ACCENT_DEEP);
                ui.label(
                    RichText::new(format!("T = {:.0} µs", 1.0e6 / 6000.0))
                        .font(FontId::new(8.6, egui::FontFamily::Monospace))
                        .color(FAINT),
                );
            });
            ui.add_space(3.0);
            equation_box(
                ui,
                &format!(
                    "C(s) = [ {} ] / [ {} ]",
                    fmt_poly(&closed.controller_tf.num, "s"),
                    fmt_poly(&closed.controller_tf.den, "s")
                ),
                ACCENT,
            );
            if control.mode == ControlMode::Pid {
                ui.label(
                    RichText::new(format!(
                        "PID con Kp = {}, Ki = {}, Kd = {} · filtro τ_d = {:.1} ms{}",
                        fmt_num(control.kp),
                        fmt_num(control.ki),
                        fmt_num(control.kd),
                        control.derivative_time_constant() * 1000.0,
                        if control.anti_windup {
                            " · anti-windup"
                        } else {
                            ""
                        }
                    ))
                    .size(9.0)
                    .color(MUTED),
                );
            } else {
                ui.label(
                    RichText::new(format!(
                        "{} · K = {}, z = {:.2} rad/s, p = {:.2} rad/s",
                        control.kind.label(),
                        fmt_num(control.comp_gain),
                        control.comp_zero,
                        control.comp_pole
                    ))
                    .size(9.0)
                    .color(MUTED),
                );
            }
            if control.saturation {
                ui.label(
                    RichText::new(format!(
                        "Saturación activa: u ∈ [{}, {}]",
                        fmt_num(control.u_min),
                        fmt_num(control.u_max)
                    ))
                    .size(9.0)
                    .color(AMBER),
                );
            }
        });

        ui.add_space(6.0);
        card(ui, "Lazo abierto y márgenes", |ui| {
            equation_box(
                ui,
                &format!(
                    "L(s) = C(s)·P(s) = [ {} ] / [ {} ]",
                    fmt_poly(&closed.loop_tf.num, "s"),
                    fmt_poly(&closed.loop_tf.den, "s")
                ),
                AMBER,
            );
            ui.add_space(4.0);
            let pairs = [
                (
                    "Margen de fase",
                    closed
                        .phase_margin_deg
                        .map(|v| format!("{v:.1}°"))
                        .unwrap_or_else(|| "—".to_string()),
                    GREEN,
                ),
                (
                    "Margen de ganancia",
                    closed
                        .gain_margin_db
                        .map(|v| format!("{v:.1} dB"))
                        .unwrap_or_else(|| "—".to_string()),
                    VIOLET,
                ),
            ];
            metric_grid(ui, &pairs);
            ui.add_space(3.0);
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 210.0), Sense::hover());
            plotting::draw_bode(ui, rect, &closed.loop_bode);
        });

        ui.add_space(6.0);
        card(ui, "Lazo cerrado", |ui| {
            let stable = closed.analysis.metrics.stable;
            ui.horizontal(|ui| {
                badge(
                    ui,
                    if stable {
                        "● ESTABLE"
                    } else {
                        "● INESTABLE"
                    },
                    if stable { GREEN } else { CORAL },
                    if stable {
                        GREEN.gamma_multiply(0.08)
                    } else {
                        CORAL.gamma_multiply(0.08)
                    },
                );
                ui.label(
                    RichText::new(format!("orden {}", closed.order()))
                        .font(FontId::new(8.8, egui::FontFamily::Monospace))
                        .color(FAINT),
                );
            });
            ui.add_space(3.0);
            equation_box(
                ui,
                &format!(
                    "T(s) = L/(1+L) = [ {} ] / [ {} ]",
                    fmt_poly(&closed.closed_tf.num, "s"),
                    fmt_poly(&closed.closed_tf.den, "s")
                ),
                CYAN,
            );
            ui.add_space(4.0);
            let m = &closed.analysis.metrics;
            let mut pairs: Vec<(&str, String, Color32)> = Vec::new();
            if let Some(v) = m.overshoot_pct {
                pairs.push(("Sobreimpulso", format!("{v:.2} %"), CORAL));
            }
            if let Some(v) = m.settling_time {
                pairs.push(("Asentamiento 2%", format!("{v:.3} s"), VIOLET));
            }
            if let Some(v) = m.steady_error {
                pairs.push(("Error de estado", format!("{v:.4}"), MUTED));
            }
            if let Some(v) = m.bandwidth_hz {
                pairs.push(("Ancho de banda", format!("{v:.3} Hz"), CYAN));
            }
            if let Some(v) = m.damping {
                pairs.push(("Amortiguación ζ", format!("{v:.3}"), AMBER));
            }
            if let Some(v) = m.natural_freq {
                pairs.push(("Frecuencia ωₙ", format!("{v:.3} rad/s"), AMBER));
            }
            metric_grid(ui, &pairs);
        });

        ui.add_space(6.0);
        card(ui, "Polos del lazo cerrado", |ui| {
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 200.0), Sense::hover());
            plotting::draw_pole_zero(ui, rect, &closed.analysis, false, show_zeros);
            let stable = closed.analysis.poles.iter().all(|p| p.re < -1e-8);
            ui.label(
                RichText::new(format!(
                    "{} · {} polos · {} ceros",
                    if stable {
                        "Estable en s"
                    } else {
                        "Inestable en s"
                    },
                    closed.analysis.poles.len(),
                    closed.analysis.zeros.len()
                ))
                .size(9.3)
                .color(if stable { GREEN } else { CORAL }),
            );
        });

        ui.add_space(6.0);
        card(ui, "Respuesta al escalón del lazo cerrado", |ui| {
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 185.0), Sense::hover());
            plotting::draw_step_response(ui, rect, &closed.analysis);
        });
    } else {
        card(ui, "Lazo de control", |ui| {
            ui.label(
                RichText::new(
                    "No se pudo construir la realización del lazo cerrado. Revisa que el controlador y la planta formen una fracción propia y estable.",
                )
                .size(9.6)
                .color(CORAL),
            );
        });
    }

    ui.add_space(6.0);
    card(ui, "Exportar comportamiento", |ui| {
        ui.label(
            RichText::new(format!("Traza actual: {} muestras a 240 Hz.", trace.len()))
                .size(9.4)
                .color(MUTED),
        );
        ui.add_space(3.0);
        let width = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 0.5).max(40.0);
        ui.horizontal(|ui| {
            let csv = Button::new(
                RichText::new("Exportar CSV")
                    .font(semi(10.0))
                    .color(BG_DEEP),
            )
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(7)
            .min_size(Vec2::new(width, 28.0));
            if ui.add_enabled(!trace.is_empty(), csv).clicked() {
                *action = Some(ExportKind::Csv);
            }
            let julia = Button::new(
                RichText::new("Exportar Julia")
                    .font(semi(10.0))
                    .color(TEXT_SOFT),
            )
            .fill(CARD_ALT)
            .stroke(Stroke::new(1.0_f32, BORDER_STRONG))
            .corner_radius(7)
            .min_size(Vec2::new(width, 28.0));
            if ui.add(julia).clicked() {
                *action = Some(ExportKind::Julia);
            }
        });
        ui.add_space(3.0);
        ui.label(
            RichText::new(
                "Al exportar se abre el diálogo «Guardar como» para elegir la carpeta y el nombre. En Android se guarda en la carpeta privada exports/ de la app. El script Julia reproduce la planta, la excitación y el controlador, y escribe su propia figura y CSV.",
            )
            .size(8.8)
            .color(FAINT),
        );
    });
}

fn metric_grid(ui: &mut Ui, pairs: &[(&str, String, Color32)]) {
    let tile_w = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 0.5).max(60.0);
    for pair in pairs.chunks(2) {
        ui.horizontal(|ui| {
            for (label, value, color) in pair {
                metric_tile(ui, label, value, *color, tile_w);
            }
        });
        ui.add_space(3.0);
    }
}

fn info_chip(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    Frame::new()
        .fill(CARD_ALT)
        .corner_radius(6)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::symmetric(7, 4))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(label.to_uppercase())
                        .font(semi(7.8))
                        .color(FAINT),
                );
                ui.label(
                    RichText::new(value)
                        .font(FontId::new(9.8, egui::FontFamily::Monospace))
                        .color(color),
                );
            });
        });
}

fn metric_tile(ui: &mut Ui, label: &str, value: &str, color: Color32, width: f32) {
    Frame::new()
        .fill(CARD_ALT)
        .corner_radius(8)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(width.max(80.0));
            ui.label(RichText::new(label).size(8.8).color(MUTED));
            ui.label(
                RichText::new(value)
                    .font(FontId::new(11.2, egui::FontFamily::Monospace))
                    .color(color),
            );
        });
}

// ---------------------------------------------------------------------------
// Formateo de ecuaciones
// ---------------------------------------------------------------------------

fn derivative(symbol: &str, order: usize) -> String {
    match order {
        0 => symbol.to_string(),
        1 => format!("{symbol}′"),
        2 => format!("{symbol}″"),
        n => format!("{symbol}⁽{}⁾", superscript(n)),
    }
}

fn edo_string(analysis: &Analysis) -> String {
    let den = &analysis.tf.den;
    let num = &analysis.tf.num;
    let mut lhs = String::new();
    for power in (0..=den.degree()).rev() {
        let coeff = den.c[power];
        if coeff.abs() < 1e-12 {
            continue;
        }
        lhs.push_str(&term(coeff, &derivative("y", power), lhs.is_empty()));
    }
    if lhs.is_empty() {
        lhs.push('0');
    }
    let mut rhs = String::new();
    for power in (0..=num.degree()).rev() {
        let coeff = num.c[power];
        if coeff.abs() < 1e-12 {
            continue;
        }
        rhs.push_str(&term(coeff, &derivative("u", power), rhs.is_empty()));
    }
    if rhs.is_empty() {
        rhs.push('0');
    }
    format!("{lhs} = {rhs}")
}

fn term(coeff: f64, symbol: &str, first: bool) -> String {
    let a = coeff.abs();
    let magnitude = if a < 1e-12 {
        "0".to_string()
    } else if (a - 1.0).abs() < 1e-9 && symbol != "y" && symbol != "u" {
        String::new()
    } else {
        fmt_num(a)
    };
    let body = if magnitude.is_empty() {
        symbol.to_string()
    } else {
        format!("{magnitude}·{symbol}")
    };
    if first {
        if coeff < 0.0 {
            format!("−{body}")
        } else {
            body
        }
    } else if coeff < 0.0 {
        format!(" − {body}")
    } else {
        format!(" + {body}")
    }
}

fn fmt_poly_z_inv(poly: &Poly, n: usize) -> String {
    let mut parts = Vec::new();
    for j in 0..=n {
        let coeff = poly
            .c
            .get(poly.degree().saturating_sub(j))
            .copied()
            .unwrap_or(0.0);
        // El índice correcto es el coeficiente de z^{n−j}; si el polinomio es
        // de grado menor, las potencias altas son cero.
        let coeff = if j <= n {
            let power = n.saturating_sub(j);
            poly.c.get(power).copied().unwrap_or(0.0)
        } else {
            coeff
        };
        if coeff.abs() < 1e-12 {
            continue;
        }
        let var = match j {
            0 => String::new(),
            1 => "z⁻¹".to_string(),
            _ => format!("z⁻{}", superscript(j)),
        };
        let mag = if (coeff.abs() - 1.0).abs() < 1e-9 && j > 0 {
            String::new()
        } else {
            fmt_num(coeff.abs())
        };
        let body = if var.is_empty() {
            mag
        } else if mag.is_empty() {
            var
        } else {
            format!("{mag}·{var}")
        };
        if parts.is_empty() {
            parts.push(if coeff < 0.0 {
                format!("−{body}")
            } else {
                body
            });
        } else if coeff < 0.0 {
            parts.push(format!(" − {body}"));
        } else {
            parts.push(format!(" + {body}"));
        }
    }
    if parts.is_empty() {
        "0".to_string()
    } else {
        parts.concat()
    }
}

fn difference_equation(num: &Poly, den: &Poly) -> String {
    let n = num.degree().max(den.degree());
    let a0 = den.c.get(n).copied().unwrap_or(1.0);
    let a0 = if a0.abs() < 1e-15 { 1.0 } else { a0 };
    let mut rhs_parts: Vec<String> = Vec::new();
    for j in 0..=n {
        let coeff = num.c.get(n.saturating_sub(j)).copied().unwrap_or(0.0) / a0;
        if coeff.abs() < 1e-12 {
            continue;
        }
        rhs_parts.push(signed_product(
            coeff,
            &if j == 0 {
                "u[k]".to_string()
            } else {
                format!("u[k−{j}]")
            },
            rhs_parts.is_empty(),
        ));
    }
    if rhs_parts.is_empty() {
        rhs_parts.push("0".to_string());
    }
    for j in 1..=n {
        let coeff = den.c.get(n.saturating_sub(j)).copied().unwrap_or(0.0) / a0;
        if coeff.abs() < 1e-12 {
            continue;
        }
        rhs_parts.push(signed_product(
            -coeff,
            &format!("y[k−{j}]"),
            rhs_parts.is_empty(),
        ));
    }
    format!("y[k] = {}", rhs_parts.concat())
}

fn signed_product(coeff: f64, symbol: &str, first: bool) -> String {
    let a = coeff.abs();
    let mag = if (a - 1.0).abs() < 1e-9 {
        String::new()
    } else {
        fmt_num(a)
    };
    let body = if mag.is_empty() {
        symbol.to_string()
    } else {
        format!("{mag}·{symbol}")
    };
    if first {
        if coeff < 0.0 {
            format!("−{body}")
        } else {
            body
        }
    } else if coeff < 0.0 {
        format!(" − {body}")
    } else {
        format!(" + {body}")
    }
}

fn damping_label(zeta: f64) -> &'static str {
    if zeta < 0.02 {
        "sin amortiguar"
    } else if zeta < 0.98 {
        "subamortiguado"
    } else if zeta < 1.02 {
        "crítico"
    } else {
        "sobreamortiguado"
    }
}
