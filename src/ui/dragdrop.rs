//! Componentes arrastrables del panel izquierdo al lienzo central.

use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Id, Layout, Margin, RichText, Sense, Stroke,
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
    HydraulicStage,
}

impl DraggedComponent {
    pub fn for_lab(lab: Lab) -> Self {
        match lab {
            Lab::Rlc => Self::RlcStage,
            Lab::Mas => Self::MasMass,
            Lab::Motor => Self::MotorFlywheel,
            Lab::Pneumatic => Self::PneumaticStage,
            Lab::Hydraulic => Self::HydraulicStage,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::RlcStage => "Célula L–C",
            Self::MasMass => "Masa acoplada",
            Self::MotorFlywheel => "Volante flexible",
            Self::PneumaticStage => "Etapa neumática",
            Self::HydraulicStage => "Etapa hidráulica",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::RlcStage => "Añade 2 estados al circuito",
            Self::MasMass => "Añade 2 estados mecánicos",
            Self::MotorFlywheel => "Añade 3 estados torsionales",
            Self::PneumaticStage => "Añade 2 estados de aire",
            Self::HydraulicStage => "Añade 2 estados de aceite",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::RlcStage => "L–C",
            Self::MasMass => "m",
            Self::MotorFlywheel => "◉",
            Self::PneumaticStage => "≋",
            Self::HydraulicStage => "◒",
        }
    }
}

/// Tarjeta arrastrable que representa el componente propio del laboratorio.
pub fn component_palette(ui: &mut Ui, lab: Lab, count: usize, max: usize) {
    let component = DraggedComponent::for_lab(lab);
    let color = lab_color(lab);
    let can_add = count < max;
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
                        RichText::new(if can_add {
                            "ARRASTRA AL LIENZO"
                        } else {
                            "LÍMITE ALCANZADO"
                        })
                        .font(semi(8.2))
                        .color(if can_add { color } else { FAINT }),
                    );
                });
            });
            ui.add_space(4.0);
            if can_add {
                ui.dnd_drag_source(
                    Id::new(("drag-component", lab.short())),
                    component,
                    |ui| {
                        Frame::new()
                            .fill(CARD_ALT)
                            .corner_radius(9)
                            .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.35)))
                            .inner_margin(Margin::same(9))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (icon_rect, _) = ui.allocate_exact_size(
                                        Vec2::splat(34.0),
                                        Sense::hover(),
                                    );
                                    ui.painter().rect_filled(
                                        icon_rect,
                                        CornerRadius::same(8),
                                        color.gamma_multiply(0.10),
                                    );
                                    ui.painter().rect_stroke(
                                        icon_rect,
                                        CornerRadius::same(8),
                                        Stroke::new(
                                            1.0_f32,
                                            color.gamma_multiply(0.35),
                                        ),
                                        StrokeKind::Inside,
                                    );
                                    ui.painter().text(
                                        icon_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        component.symbol(),
                                        FontId::new(12.0, semibold_family()),
                                        color,
                                    );
                                    ui.add_space(2.0);
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        ui.label(
                                            RichText::new(component.label())
                                                .font(semi(10.6))
                                                .color(TEXT),
                                        );
                                        ui.label(
                                            RichText::new(component.detail())
                                                .size(8.9)
                                                .color(FAINT),
                                        );
                                    });
                                    ui.with_layout(
                                        Layout::right_to_left(Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new("⋮⋮")
                                                    .font(mono(12.0))
                                                    .color(color.gamma_multiply(0.7)),
                                            );
                                        },
                                    );
                                });
                            });
                    },
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new(
                        "Arrastra la tarjeta hasta la vista física. También puedes usar los botones de estructura.",
                    )
                    .size(8.6)
                    .color(FAINT),
                );
            } else {
                Frame::new()
                    .fill(CARD_ALT)
                    .corner_radius(9)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(Margin::same(9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(format!(
                                "{} · el modelo ya tiene el máximo de {} componentes",
                                component.label(),
                                max
                            ))
                            .size(9.2)
                            .color(MUTED),
                        );
                    });
            }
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

// Reexport local para no repetir la ruta larga en el módulo.
use eframe::egui::FontId;
