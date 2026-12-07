//! Tema visual oscuro, tipografía y componentes de interfaz compartidos.

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::{
    self, Button, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Margin, Response, RichText, Shadow, Stroke, StrokeKind, TextStyle, Ui, Vec2,
};

use crate::i18n::t;

// Paleta --------------------------------------------------------------------
pub const BG: Color32 = Color32::from_rgb(8, 12, 17);
pub const BG_DEEP: Color32 = Color32::from_rgb(6, 9, 13);
pub const PANEL: Color32 = Color32::from_rgb(11, 17, 23);
pub const PANEL_ALT: Color32 = Color32::from_rgb(14, 21, 28);
pub const CARD: Color32 = Color32::from_rgb(15, 23, 31);
pub const CARD_ALT: Color32 = Color32::from_rgb(19, 29, 38);
pub const CARD_STRONG: Color32 = Color32::from_rgb(23, 35, 45);
pub const BORDER: Color32 = Color32::from_rgb(29, 43, 54);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(43, 61, 74);
pub const TEXT: Color32 = Color32::from_rgb(229, 239, 243);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(190, 205, 212);
pub const MUTED: Color32 = Color32::from_rgb(128, 148, 160);
pub const FAINT: Color32 = Color32::from_rgb(75, 94, 106);
pub const ACCENT: Color32 = Color32::from_rgb(77, 225, 191);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(39, 156, 136);
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(14, 43, 41);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(21, 56, 53);
pub const CYAN: Color32 = Color32::from_rgb(89, 190, 255);
pub const CYAN_DEEP: Color32 = Color32::from_rgb(17, 42, 59);
pub const AMBER: Color32 = Color32::from_rgb(255, 183, 92);
pub const AMBER_DEEP: Color32 = Color32::from_rgb(58, 42, 20);
pub const CORAL: Color32 = Color32::from_rgb(255, 111, 112);
pub const CORAL_DEEP: Color32 = Color32::from_rgb(59, 25, 29);
pub const VIOLET: Color32 = Color32::from_rgb(184, 146, 255);
pub const VIOLET_DEEP: Color32 = Color32::from_rgb(42, 29, 59);
pub const GREEN: Color32 = Color32::from_rgb(115, 224, 139);
pub const GRID: Color32 = Color32::from_rgb(23, 35, 45);
pub const GRID_STRONG: Color32 = Color32::from_rgb(34, 50, 62);

pub fn semibold_family() -> FontFamily {
    FontFamily::Name("SysD SemiBold".into())
}

pub fn semi(size: f32) -> FontId {
    FontId::new(size, semibold_family())
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "sysd_inter".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "sysd_inter_semibold".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-SemiBold.ttf"
        ))),
    );
    fonts.font_data.insert(
        "sysd_mono".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/JetBrainsMono-Regular.ttf"
        ))),
    );
    // Cobertura CJK para la interfaz en japonés (M PLUS 1p, licencia OFL).
    fonts.font_data.insert(
        "sysd_cjk".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/MPLUS1p-Regular.ttf"
        ))),
    );
    // Fallbacks adicionales para chino simplificado y coreano (Noto Sans, OFL).
    // Subconjuntos generados con pyftsubset para no inflar el binario.
    fonts.font_data.insert(
        "sysd_cjk_sc".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/NotoSansSC-Regular.otf"
        ))),
    );
    fonts.font_data.insert(
        "sysd_cjk_kr".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/NotoSansKR-Regular.otf"
        ))),
    );
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        family.insert(0, "sysd_inter".to_owned());
        family.push("sysd_cjk".to_owned());
        family.push("sysd_cjk_sc".to_owned());
        family.push("sysd_cjk_kr".to_owned());
    }
    if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
        family.insert(0, "sysd_mono".to_owned());
        family.push("sysd_cjk".to_owned());
        family.push("sysd_cjk_sc".to_owned());
        family.push("sysd_cjk_kr".to_owned());
    }
    fonts.families.insert(
        semibold_family(),
        vec![
            "sysd_inter_semibold".to_owned(),
            "sysd_inter".to_owned(),
            "sysd_cjk".to_owned(),
            "sysd_cjk_sc".to_owned(),
            "sysd_cjk_kr".to_owned(),
        ],
    );
    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.text_styles = BTreeMap::from([
        (TextStyle::Heading, semi(21.0)),
        (TextStyle::Body, FontId::new(13.2, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(12.4, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(10.7, FontFamily::Proportional),
        ),
        (TextStyle::Monospace, mono(11.5)),
        (
            TextStyle::Name("Section".into()),
            FontId::new(9.3, semibold_family()),
        ),
        (
            TextStyle::Name("CardTitle".into()),
            FontId::new(14.0, semibold_family()),
        ),
        (
            TextStyle::Name("Tiny".into()),
            FontId::new(9.7, FontFamily::Proportional),
        ),
    ]);

    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BG;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = BG_DEEP;
    visuals.faint_bg_color = CARD_ALT;
    visuals.code_bg_color = CARD_ALT;
    visuals.text_edit_bg_color = Some(BG_DEEP);
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = AMBER;
    visuals.error_fg_color = CORAL;
    visuals.selection.bg_fill = ACCENT_DEEP;
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_STRONG);
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.menu_corner_radius = CornerRadius::same(10);
    visuals.window_shadow = Shadow {
        offset: [0, 8],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(90),
    };
    visuals.popup_shadow = visuals.window_shadow;
    visuals.button_frame = true;
    visuals.striped = false;
    visuals.slider_trailing_fill = true;
    visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);

    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.weak_bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_SOFT);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(9);

    visuals.widgets.inactive.bg_fill = CARD_ALT;
    visuals.widgets.inactive.weak_bg_fill = CARD_ALT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_SOFT);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = CARD_STRONG;
    visuals.widgets.hovered.weak_bg_fill = CARD_STRONG;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_DARK);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = ACCENT_DEEP;
    visuals.widgets.active.weak_bg_fill = ACCENT_DEEP;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.widgets.open.bg_fill = CARD_STRONG;
    visuals.widgets.open.weak_bg_fill = CARD_STRONG;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, BORDER_STRONG);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.open.corner_radius = CornerRadius::same(8);

    // Slider: riel oscuro, relleno y tirador menta.
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, MUTED);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(9.0, 7.0);
    style.spacing.button_padding = egui::vec2(11.0, 5.0);
    style.spacing.slider_width = 148.0;
    style.spacing.interact_size = egui::vec2(38.0, 24.0);
    style.animation_time = 0.14;
    ctx.set_style(style);
}

// Contenedores ---------------------------------------------------------------

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .corner_radius(14)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(Margin::same(14))
        .shadow(Shadow {
            offset: [0, 3],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(40),
        })
}

pub fn inner_card_frame() -> Frame {
    Frame::new()
        .fill(CARD_ALT)
        .corner_radius(10)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(Margin::same(10))
}

pub fn paint_card(painter: &egui::Painter, rect: egui::Rect, fill: Color32, stroke: Color32) {
    painter.rect_filled(rect, CornerRadius::same(14), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );
    // Reflejo superior muy tenue.
    let y = rect.top() + 1.0;
    painter.line_segment(
        [
            egui::pos2(rect.left() + 18.0, y),
            egui::pos2(rect.right() - 18.0, y),
        ],
        Stroke::new(1.0_f32, Color32::from_white_alpha(7)),
    );
}

pub fn paint_inner(
    painter: &egui::Painter,
    rect: egui::Rect,
    fill: Color32,
    stroke: Color32,
    radius: u8,
) {
    painter.rect_filled(rect, CornerRadius::same(radius), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );
}

// Tipografía y etiquetas -----------------------------------------------------

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(t(text).to_uppercase())
            .font(semi(9.2))
            .color(MUTED)
            .extra_letter_spacing(0.8),
    );
}

pub fn card_title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(t(text)).font(semi(13.8)).color(TEXT));
}

pub fn muted(ui: &mut Ui, text: impl Into<String>) {
    let text = text.into();
    ui.label(RichText::new(t(&text)).size(11.0).color(MUTED));
}

pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), semi(9.6), fg);
    let pad = Vec2::new(8.0, 3.0);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, egui::Sense::hover());
    ui.painter().rect(
        rect,
        CornerRadius::same(20),
        bg,
        Stroke::new(1.0_f32, fg.gamma_multiply(0.35)),
        egui::StrokeKind::Inside,
    );
    ui.painter().galley(rect.min + pad, galley, fg);
    response
}

pub fn dot_label(ui: &mut Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.0, color);
        ui.label(RichText::new(text).font(semi(10.0)).color(color));
    });
}

// Botones --------------------------------------------------------------------

pub fn accent_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).font(semi(12.0)).color(BG_DEEP))
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(8)
            .min_size(egui::vec2(0.0, 30.0)),
    )
}

pub fn amber_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).font(semi(12.0)).color(BG_DEEP))
            .fill(AMBER)
            .stroke(Stroke::NONE)
            .corner_radius(8)
            .min_size(egui::vec2(0.0, 30.0)),
    )
}

pub fn ghost_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).size(11.5).color(TEXT_SOFT))
            .fill(CARD_ALT)
            .stroke(Stroke::new(1.0_f32, BORDER_STRONG))
            .corner_radius(8)
            .min_size(egui::vec2(0.0, 28.0)),
    )
}

pub fn tiny_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).size(10.5).color(MUTED))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(egui::vec2(22.0, 22.0)),
    )
}

// Logo ----------------------------------------------------------------------

pub fn draw_logo(painter: &egui::Painter, rect: egui::Rect) {
    let radius = CornerRadius::same(10);
    painter.rect_filled(rect, radius, Color32::from_rgb(14, 28, 30));
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, ACCENT_DARK.gamma_multiply(0.7)),
        StrokeKind::Inside,
    );
    // Onda de respuesta.
    let mut pts = Vec::new();
    let n = 28;
    for i in 0..=n {
        let f = i as f32 / n as f32;
        let x = rect.left() + rect.width() * (0.18 + 0.64 * f);
        let phase = f * std::f32::consts::TAU * 1.1;
        let env = (-2.6 * f).exp();
        let y = rect.center().y + phase.sin() * rect.height() * 0.21 * env;
        pts.push(egui::pos2(x, y));
    }
    painter.add(egui::Shape::line(pts, Stroke::new(1.7_f32, ACCENT)));
    // Nodo y pulso ámbar.
    painter.circle_filled(
        egui::pos2(rect.left() + rect.width() * 0.76, rect.center().y - 1.0),
        2.4,
        ACCENT,
    );
    painter.circle_filled(
        egui::pos2(rect.left() + rect.width() * 0.24, rect.center().y + 3.0),
        1.6,
        AMBER,
    );
}

// Slider personalizado -------------------------------------------------------

pub fn param_slider(
    ui: &mut Ui,
    label: &str,
    symbol: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    unit: &str,
    logarithmic: bool,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(RichText::new(t(label)).size(11.0).color(TEXT_SOFT));
        if !symbol.is_empty() {
            ui.label(RichText::new(symbol).font(mono(10.0)).color(MUTED));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{} {}", crate::math::fmt_num(*value), unit))
                    .font(mono(10.2))
                    .color(ACCENT),
            );
        });
    });
    let slider = egui::Slider::new(value, range)
        .show_value(false)
        .logarithmic(logarithmic)
        .trailing_fill(true);
    ui.add_sized(egui::vec2(ui.available_width(), 16.0), slider)
        .changed()
}

pub fn small_separator(ui: &mut Ui) {
    ui.add_space(2.0);
    let rect = ui.available_rect_before_wrap();
    let y = rect.top();
    ui.painter().line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        Stroke::new(1.0_f32, BORDER),
    );
    ui.add_space(7.0);
}
