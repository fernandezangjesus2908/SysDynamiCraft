//! Componentes arrastrables del panel izquierdo al lienzo central.

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Id, Layout, Margin, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use crate::systems::Lab;
use crate::theme::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraggedComponent {
    RlcStage,
    MasMass,
    MotorFlywheel,
    PneumaticStage,
    PneumaticNozzleFlapper,
    PneumaticBellows,
    HydraulicStage,
}

impl DraggedComponent {
    /// Componente principal de un laboratorio (el que se repite).
    pub fn for_lab(lab: Lab) -> Self {
        match lab {
            Lab::Rlc => Self::RlcStage,
            Lab::Mas => Self::MasMass,
            Lab::Motor => Self::MotorFlywheel,
            Lab::Pneumatic => Self::PneumaticStage,
            Lab::Hydraulic => Self::HydraulicStage,
            // El péndulo no tiene componentes arrastrables; este brazo es
            // inalcanzable en la práctica (component_palette no se llama para él).
            Lab::Pendulum => Self::RlcStage,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::RlcStage => "Célula L–C",
            Self::MasMass => "Masa acoplada",
            Self::MotorFlywheel => "Volante flexible",
            Self::PneumaticStage => "Etapa neumática",
            Self::PneumaticNozzleFlapper => "Tobera–aleta",
            Self::PneumaticBellows => "Fuelle",
            Self::HydraulicStage => "Etapa hidráulica",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::RlcStage => "Añade 2 estados al circuito",
            Self::MasMass => "Añade 2 estados mecánicos",
            Self::MotorFlywheel => "Añade 3 estados torsionales",
            Self::PneumaticStage => "Añade 2 estados de aire",
            Self::PneumaticNozzleFlapper => "Añade 1 estado de presión",
            Self::PneumaticBellows => "Añade 2 estados mecánicos",
            Self::HydraulicStage => "Añade 2 estados de aceite",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::RlcStage => "L–C",
            Self::MasMass => "m",
            Self::MotorFlywheel => "◉",
            Self::PneumaticStage => "≋",
            Self::PneumaticNozzleFlapper => "◁",
            Self::PneumaticBellows => "⌁",
            Self::HydraulicStage => "◒",
        }
    }
}

/// Tarjeta arrastrable que representa el componente propio del laboratorio.
pub fn component_palette(ui: &mut Ui, lab: Lab, count: usize, max: usize) {
    let component = DraggedComponent::for_lab(lab);
    palette(ui, lab, &[(component, count < max)]);
}

/// Paleta neumática: etapa R–L–C, tobera–aleta y fuelle.
pub fn pneumatic_palette(ui: &mut Ui, stages: usize, has_nozzle: bool, has_bellows: bool) {
    palette(
        ui,
        Lab::Pneumatic,
        &[
            (DraggedComponent::PneumaticStage, stages < 4),
            (DraggedComponent::PneumaticNozzleFlapper, !has_nozzle),
            (DraggedComponent::PneumaticBellows, !has_bellows),
        ],
    );
}

fn palette(ui: &mut Ui, lab: Lab, entries: &[(DraggedComponent, bool)]) {
    let color = lab_color(lab);
    let any_enabled = entries.iter().any(|(_, enabled)| *enabled);
    Frame::new()
        .fill(CARD)
        .corner_radius(12)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(Margin::same(11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                section_label(ui, "Componentes");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(if any_enabled {
                            "ARRASTRA AL LIENZO"
                        } else {
                            "CONJUNTO COMPLETO"
                        })
                        .font(semi(8.2))
                        .color(if any_enabled { color } else { FAINT }),
                    );
                });
            });
            ui.add_space(4.0);
            for (component, enabled) in entries {
                drag_card(ui, *component, color, *enabled);
                ui.add_space(4.0);
            }
            ui.label(
                RichText::new(if any_enabled {
                    "Arrastra una tarjeta hasta la vista física. También puedes usar los botones de estructura."
                } else {
                    "No quedan componentes disponibles en este laboratorio."
                })
                .size(8.6)
                .color(FAINT),
            );
        });
}

fn drag_card(ui: &mut Ui, component: DraggedComponent, color: Color32, enabled: bool) {
    if enabled {
        ui.dnd_drag_source(
            Id::new(("drag-component", component.label())),
            component,
            |ui| card_body(ui, component, color, true),
        );
    } else {
        card_body(ui, component, color, false);
    }
}

fn card_body(ui: &mut Ui, component: DraggedComponent, color: Color32, enabled: bool) {
    let accent = if enabled { color } else { FAINT };
    let fill = if enabled { CARD_ALT } else { CARD };
    Frame::new()
        .fill(fill)
        .corner_radius(9)
        .stroke(Stroke::new(
            1.0_f32,
            if enabled {
                color.gamma_multiply(0.35)
            } else {
                BORDER
            },
        ))
        .inner_margin(Margin::same(9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                ui.painter().rect_filled(
                    icon_rect,
                    CornerRadius::same(8),
                    accent.gamma_multiply(0.10),
                );
                ui.painter().rect_stroke(
                    icon_rect,
                    CornerRadius::same(8),
                    Stroke::new(1.0_f32, accent.gamma_multiply(0.35)),
                    StrokeKind::Inside,
                );
                ui.painter().text(
                    icon_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    component.symbol(),
                    FontId::new(12.0, semibold_family()),
                    accent,
                );
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new(component.label())
                            .font(semi(10.6))
                            .color(if enabled { TEXT } else { MUTED }),
                    );
                    ui.label(
                        RichText::new(if enabled {
                            component.detail()
                        } else {
                            "Ya instalado · sin acciones"
                        })
                        .size(8.9)
                        .color(FAINT),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(if enabled { "⋮⋮" } else { "✓" })
                            .font(mono(12.0))
                            .color(accent.gamma_multiply(0.7)),
                    );
                });
            });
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
