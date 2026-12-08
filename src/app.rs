//! Ventana principal e integración de simulación, controles y análisis.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Button, Color32, CornerRadius, Frame, Id, Layout, Margin, Rect, RichText,
    Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};

use crate::analysis::Analysis;
use crate::control::{ClosedLoopAnalysis, ControlConfig, ControlMode};
use crate::export::{self, ExportKind};
use crate::i18n::{self, Lang};
use crate::systems::fluid::{FluidKind, FluidSystem};
use crate::systems::mas::MasSystem;
use crate::systems::motor::MotorSystem;
use crate::systems::pendulum::PendulumSystem;
use crate::systems::rlc::RlcSystem;
use crate::systems::sensors::SensorConfig;
use crate::systems::{Drive, Lab, Trace};
use crate::theme::*;
use crate::ui::analysis_panel::{draw_analysis_panel, AnalysisView};
use crate::ui::animation;
use crate::ui::block_diagram;
use crate::ui::controls::draw_controls;
use crate::ui::dragdrop::DraggedComponent;
use crate::ui::mini;
use crate::ui::plotting::{self, ScopeStyle};
use crate::ui::scope_screen::{self, ScopeSettings, ScopeWorkspace};

const SIM_HZ: f64 = 6000.0;
const SIM_STEP: f64 = 1.0 / SIM_HZ;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GlobalView {
    Systems,
    Scope,
    Diagram,
}

/// Paneles de la interfaz móvil. Cada uno ocupa toda la pantalla y se navega
/// con chips compactos, en lugar de las tres columnas del escritorio.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum MobilePane {
    #[default]
    Physics,
    ControlScope,
    Analysis,
    Diagram,
}

impl MobilePane {
    const ALL: [Self; 4] = [
        Self::Physics,
        Self::ControlScope,
        Self::Analysis,
        Self::Diagram,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Physics => "Física",
            Self::ControlScope => "Control y scope",
            Self::Analysis => "Análisis",
            Self::Diagram => "Bloques",
        }
    }
}

struct ControlCache {
    lab: Lab,
    key: u64,
    data: Option<ClosedLoopAnalysis>,
}

/// Réplica de la planta para el osciloscopio de lazo abierto. Se mantiene
/// sincronizada con la configuración activa, pero ejecuta su propio estado y
/// su propia traza con el controlador desconectado.
struct ScopeShadow {
    lab: Lab,
    key: u64,
    plant: ShadowPlant,
}

enum ShadowPlant {
    Rlc(RlcSystem),
    Mas(MasSystem),
    Motor(MotorSystem),
    Pneumatic(FluidSystem),
    Hydraulic(FluidSystem),
    Pendulum(PendulumSystem),
}

impl ShadowPlant {
    fn set_open_loop(&mut self) {
        match self {
            Self::Rlc(system) => system.sim.control.mode = ControlMode::Off,
            Self::Mas(system) => system.sim.control.mode = ControlMode::Off,
            Self::Motor(system) => system.sim.control.mode = ControlMode::Off,
            Self::Pneumatic(system) => system.sim.control.mode = ControlMode::Off,
            Self::Hydraulic(system) => system.sim.control.mode = ControlMode::Off,
            Self::Pendulum(system) => system.sim.control.mode = ControlMode::Off,
        }
    }

    fn reset(&mut self) {
        match self {
            Self::Rlc(system) => system.reset(),
            Self::Mas(system) => system.reset(),
            Self::Motor(system) => system.reset(),
            Self::Pneumatic(system) => system.reset(),
            Self::Hydraulic(system) => system.reset(),
            Self::Pendulum(system) => system.reset(),
        }
    }

    fn advance(&mut self, h: f64) {
        match self {
            Self::Rlc(system) => system.advance(h),
            Self::Mas(system) => system.advance(h),
            Self::Motor(system) => system.advance(h),
            Self::Pneumatic(system) => system.advance(h),
            Self::Hydraulic(system) => system.advance(h),
            Self::Pendulum(system) => system.advance(h),
        }
    }

    /// Coloca el reloj de la réplica en el mismo instante que la simulación
    /// activa. La traza se deja vacía para que solo contenga la respuesta en
    /// lazo abierto a partir de este momento.
    fn set_time(&mut self, time: f64) {
        match self {
            Self::Rlc(system) => system.sim.time = time,
            Self::Mas(system) => system.sim.time = time,
            Self::Motor(system) => system.sim.time = time,
            Self::Pneumatic(system) => system.sim.time = time,
            Self::Hydraulic(system) => system.sim.time = time,
            Self::Pendulum(system) => system.sim.time = time,
        }
    }

    fn trace(&self) -> &Trace {
        match self {
            Self::Rlc(system) => &system.sim.trace,
            Self::Mas(system) => &system.sim.trace,
            Self::Motor(system) => &system.sim.trace,
            Self::Pneumatic(system) => &system.sim.trace,
            Self::Hydraulic(system) => &system.sim.trace,
            Self::Pendulum(system) => &system.sim.trace,
        }
    }

    fn analysis(&self) -> &Analysis {
        match self {
            Self::Rlc(system) => &system.model.analysis,
            Self::Mas(system) => &system.model.analysis,
            Self::Motor(system) => &system.model.analysis,
            Self::Pneumatic(system) => &system.model.analysis,
            Self::Hydraulic(system) => &system.model.analysis,
            Self::Pendulum(system) => &system.model.analysis,
        }
    }
}

pub struct SysDynamicsApp {
    lab: Lab,
    rlc: RlcSystem,
    mas: MasSystem,
    motor: MotorSystem,
    pneumatic: FluidSystem,
    hydraulic: FluidSystem,
    pendulum: PendulumSystem,
    launcher: bool,
    playing: bool,
    speed: f64,
    time_window: f64,
    show_input: bool,
    analysis_view: AnalysisView,
    last_tick: Instant,
    accumulator: f64,
    fps: f32,
    last_order: usize,
    control_cache: Option<ControlCache>,
    toast: Option<(String, Instant)>,
    global_view: GlobalView,
    scope_settings: ScopeSettings,
    open_shadow: Option<ScopeShadow>,
    sensor: SensorConfig,
    lang: Lang,
    /// Instante seleccionado para revisar el historial con la simulación en
    /// pausa. `None` significa seguir la traza en vivo.
    history: Option<f64>,
    mobile_pane: MobilePane,
    /// Generación de entrada a la vista de diagramas. Cambia el identificador
    /// del área de scroll para que cada visita empiece arriba del todo.
    diagram_visit: u64,
}

impl SysDynamicsApp {
    pub fn new(cc: &eframe::CreationContext<'_>, lab: Option<Lab>) -> Self {
        install_fonts(&cc.egui_ctx);
        apply_style(&cc.egui_ctx);
        let rlc = RlcSystem::new();
        let mas = MasSystem::new();
        let motor = MotorSystem::new();
        let pneumatic = FluidSystem::new(FluidKind::Pneumatic);
        let hydraulic = FluidSystem::new(FluidKind::Hydraulic);
        let pendulum = PendulumSystem::new();
        let launcher = lab.is_none();
        let lab = lab.unwrap_or(Lab::Rlc);
        let order = match lab {
            Lab::Rlc => rlc.order(),
            Lab::Mas => mas.order(),
            Lab::Motor => motor.order(),
            Lab::Pneumatic => pneumatic.order(),
            Lab::Hydraulic => hydraulic.order(),
            Lab::Pendulum => pendulum.order(),
        };
        Self {
            lab,
            rlc,
            mas,
            motor,
            pneumatic,
            hydraulic,
            pendulum,
            launcher,
            playing: true,
            speed: 1.0,
            time_window: 8.0,
            show_input: true,
            analysis_view: AnalysisView::default(),
            last_tick: Instant::now(),
            accumulator: 0.0,
            fps: 60.0,
            last_order: order,
            control_cache: None,
            toast: None,
            global_view: GlobalView::Systems,
            scope_settings: ScopeSettings::default(),
            open_shadow: None,
            sensor: SensorConfig::default_for(lab),
            lang: Lang::default(),
            history: None,
            mobile_pane: MobilePane::default(),
            diagram_visit: 0,
        }
    }

    fn draw_launcher(&mut self, ctx: &egui::Context) {
        let mut chosen = None;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::same(26)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("launcher-scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let narrow = ui.available_width() < 700.0;
                            let (logo_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(if narrow { 42.0 } else { 58.0 }), Sense::hover());
                            draw_logo(ui.painter(), logo_rect);
                            ui.add_space(8.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(
                                    RichText::new("SysDynamiCraft")
                                        .font(semi(if narrow { 21.0 } else { 28.0 }))
                                        .color(TEXT),
                                );
                                ui.label(
                                    RichText::new(i18n::t(
                                        "LABORATORIO INTERACTIVO DE SISTEMAS DINÁMICOS",
                                    ))
                                    .font(semi(if narrow { 7.6 } else { 9.0 }))
                                    .color(MUTED)
                                    .extra_letter_spacing(1.4),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if !narrow {
                                    badge(
                                        ui,
                                        concat!("v", env!("CARGO_PKG_VERSION")),
                                        ACCENT,
                                        ACCENT_DEEP,
                                    );
                                    badge(ui, "RUST · EGUI", CYAN, CYAN_DEEP);
                                    badge(ui, i18n::t("5 LABORATORIOS"), VIOLET, VIOLET_DEEP);
                                }
                                let mut lang = self.lang;
                                egui::ComboBox::from_id_salt("launcher-language")
                                    .width(46.0)
                                    .selected_text(
                                        RichText::new(lang.code())
                                            .font(semi(9.0))
                                            .color(ACCENT),
                                    )
                                    .show_ui(ui, |ui| {
                                        for option in Lang::ALL {
                                            ui.selectable_value(
                                                &mut lang,
                                                option,
                                                option.name(),
                                            );
                                        }
                                    });
                                if lang != self.lang {
                                    self.lang = lang;
                                    i18n::set_lang(lang);
                                }
                            });
                        });
                        ui.add_space(18.0);
                        ui.label(
                            RichText::new(i18n::t("Elige el tipo de sistema"))
                                .font(semi(20.0))
                                .color(TEXT),
                        );
                        ui.label(
                            RichText::new(i18n::t(
                                "Cada laboratorio simula un modelo físico, calcula su función de transferencia y permite construir el sistema arrastrando componentes sobre el lienzo.",
                            ))
                            .size(11.2)
                            .color(MUTED),
                        );
                        ui.add_space(12.0);

                        let width = ui.available_width();
                        let columns = if width > 1050.0 {
                            3
                        } else if width >= 680.0 {
                            2
                        } else {
                            1
                        };
                        let card_w = ((width - (columns as f32 - 1.0) * 12.0)
                            / columns as f32)
                            .clamp(260.0, 470.0);
                        for row_start in (0..Lab::ALL.len()).step_by(columns) {
                            ui.horizontal(|ui| {
                                for &lab in Lab::ALL
                                    .iter()
                                    .skip(row_start)
                                    .take(columns)
                                {
                                    if launcher_card(ui, lab, card_w).clicked() {
                                        chosen = Some(lab);
                                    }
                                    ui.add_space(2.0);
                                }
                            });
                            ui.add_space(10.0);
                        }

                        ui.add_space(4.0);
                        Frame::new()
                            .fill(CARD)
                            .corner_radius(12)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .inner_margin(Margin::same(14))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(i18n::t("CÓMO EMPEZAR"))
                                            .font(semi(9.4))
                                            .color(ACCENT)
                                            .extra_letter_spacing(1.0),
                                    );
                                    ui.label(
                                        RichText::new(i18n::t(
                                            "1. Elige un sistema · 2. Arrastra un componente al lienzo · 3. Ajusta la excitación y los parámetros · 4. Revisa el análisis dinámico",
                                        ))
                                        .size(10.3)
                                        .color(TEXT_SOFT),
                                    );
                                });
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(i18n::t(
                                        "Atajos: 1–5 abren un laboratorio · H vuelve al inicio · Espacio pausa · R reinicia. También puedes abrir directamente con --lab rlc|mas|motor|neumatico|hidraulico.",
                                    ))
                                    .size(9.2)
                                    .color(FAINT),
                                );
                            });
                    });
            });

        if let Some(lab) = chosen {
            self.switch_lab(lab);
            return;
        }
        let picked = ctx.input(|i| {
            [
                (egui::Key::Num1, Lab::Rlc),
                (egui::Key::Num2, Lab::Mas),
                (egui::Key::Num3, Lab::Motor),
                (egui::Key::Num4, Lab::Pneumatic),
                (egui::Key::Num5, Lab::Hydraulic),
                (egui::Key::Num6, Lab::Pendulum),
            ]
            .iter()
            .find(|(key, _)| i.key_pressed(*key))
            .map(|(_, lab)| *lab)
        });
        if let Some(lab) = picked {
            self.switch_lab(lab);
        }
    }

    fn active_time(&self) -> f64 {
        match self.lab {
            Lab::Rlc => self.rlc.sim.time,
            Lab::Mas => self.mas.sim.time,
            Lab::Motor => self.motor.sim.time,
            Lab::Pneumatic => self.pneumatic.sim.time,
            Lab::Hydraulic => self.hydraulic.sim.time,
            Lab::Pendulum => self.pendulum.sim.time,
        }
    }

    fn active_order(&self) -> usize {
        match self.lab {
            Lab::Rlc => self.rlc.order(),
            Lab::Mas => self.mas.order(),
            Lab::Motor => self.motor.order(),
            Lab::Pneumatic => self.pneumatic.order(),
            Lab::Hydraulic => self.hydraulic.order(),
            Lab::Pendulum => self.pendulum.order(),
        }
    }

    fn active_analysis(&self) -> &Analysis {
        match self.lab {
            Lab::Rlc => &self.rlc.model.analysis,
            Lab::Mas => &self.mas.model.analysis,
            Lab::Motor => &self.motor.model.analysis,
            Lab::Pneumatic => &self.pneumatic.model.analysis,
            Lab::Hydraulic => &self.hydraulic.model.analysis,
            Lab::Pendulum => &self.pendulum.model.analysis,
        }
    }

    fn active_trace(&self) -> &Trace {
        match self.lab {
            Lab::Rlc => &self.rlc.sim.trace,
            Lab::Mas => &self.mas.sim.trace,
            Lab::Motor => &self.motor.sim.trace,
            Lab::Pneumatic => &self.pneumatic.sim.trace,
            Lab::Hydraulic => &self.hydraulic.sim.trace,
            Lab::Pendulum => &self.pendulum.sim.trace,
        }
    }

    fn active_control(&self) -> &ControlConfig {
        match self.lab {
            Lab::Rlc => &self.rlc.sim.control,
            Lab::Mas => &self.mas.sim.control,
            Lab::Motor => &self.motor.sim.control,
            Lab::Pneumatic => &self.pneumatic.sim.control,
            Lab::Hydraulic => &self.hydraulic.sim.control,
            Lab::Pendulum => &self.pendulum.sim.control,
        }
    }

    fn active_drive(&self) -> &Drive {
        match self.lab {
            Lab::Rlc => &self.rlc.drive,
            Lab::Mas => &self.mas.drive,
            Lab::Motor => &self.motor.drive,
            Lab::Pneumatic => &self.pneumatic.drive,
            Lab::Hydraulic => &self.hydraulic.drive,
            Lab::Pendulum => &self.pendulum.drive,
        }
    }

    fn active_model_key(&self, ts: f64) -> u64 {
        match self.lab {
            Lab::Rlc => self.rlc.model_key(ts),
            Lab::Mas => self.mas.model_key(ts),
            Lab::Motor => self.motor.model_key(ts),
            Lab::Pneumatic => self.pneumatic.model_key(ts),
            Lab::Hydraulic => self.hydraulic.model_key(ts),
            Lab::Pendulum => self.pendulum.model_key(ts),
        }
    }

    /// Crea o refresca la réplica de lazo abierto. La réplica clona la planta
    /// activa (incluida la excitación) y desconecta el controlador. Su reloj se
    /// alinea con la simulación principal para que ambos osciloscopios
    /// compartan la misma escala temporal.
    fn ensure_scope_shadow(&mut self) {
        let ts = self.analysis_view.ts;
        let key = self.active_model_key(ts);
        if self
            .open_shadow
            .as_ref()
            .is_some_and(|shadow| shadow.lab == self.lab && shadow.key == key)
        {
            return;
        }
        let plant = match self.lab {
            Lab::Rlc => ShadowPlant::Rlc(self.rlc.clone()),
            Lab::Mas => ShadowPlant::Mas(self.mas.clone()),
            Lab::Motor => ShadowPlant::Motor(self.motor.clone()),
            Lab::Pneumatic => ShadowPlant::Pneumatic(self.pneumatic.clone()),
            Lab::Hydraulic => ShadowPlant::Hydraulic(self.hydraulic.clone()),
            Lab::Pendulum => ShadowPlant::Pendulum(self.pendulum.clone()),
        };
        let time = self.active_time();
        let mut shadow = ScopeShadow {
            lab: self.lab,
            key,
            plant,
        };
        shadow.plant.set_open_loop();
        shadow.plant.reset();
        shadow.plant.set_time(time);
        self.open_shadow = Some(shadow);
    }

    fn switch_global_view(&mut self, view: GlobalView) {
        if self.global_view == view {
            return;
        }
        if view == GlobalView::Diagram {
            self.diagram_visit = self.diagram_visit.wrapping_add(1);
        }
        self.global_view = view;
        self.open_shadow = None;
        self.accumulator = 0.0;
        self.last_tick = Instant::now();
    }

    /// Atajo del osciloscopio: activa un PID razonable y reinicia la traza para
    /// que la comparación lazo abierto / lazo cerrado empiece limpia.
    fn enable_pid_control(&mut self) {
        match self.lab {
            Lab::Rlc => self.rlc.sim.control.mode = ControlMode::Pid,
            Lab::Mas => self.mas.sim.control.mode = ControlMode::Pid,
            Lab::Motor => self.motor.sim.control.mode = ControlMode::Pid,
            Lab::Pneumatic => self.pneumatic.sim.control.mode = ControlMode::Pid,
            Lab::Hydraulic => self.hydraulic.sim.control.mode = ControlMode::Pid,
            Lab::Pendulum => self.pendulum.sim.control.mode = ControlMode::Pid,
        }
        self.reset_active();
        self.toast = Some((
            "PID activado · lazo cerrado reiniciado".to_string(),
            Instant::now() + Duration::from_millis(2200),
        ));
    }

    /// Recalcula el lazo cerrado solo cuando cambia la planta, el controlador
    /// o el tiempo de muestreo. Evita construir Bode y escalón en cada frame.
    fn ensure_control_cache(&mut self) {
        let ts = self.analysis_view.ts;
        let (plant, control) = match self.lab {
            Lab::Rlc => (
                self.rlc.model.analysis.tf.clone(),
                self.rlc.sim.control.clone(),
            ),
            Lab::Mas => (
                self.mas.model.analysis.tf.clone(),
                self.mas.sim.control.clone(),
            ),
            Lab::Motor => (
                self.motor.model.analysis.tf.clone(),
                self.motor.sim.control.clone(),
            ),
            Lab::Pneumatic => (
                self.pneumatic.model.analysis.tf.clone(),
                self.pneumatic.sim.control.clone(),
            ),
            Lab::Hydraulic => (
                self.hydraulic.model.analysis.tf.clone(),
                self.hydraulic.sim.control.clone(),
            ),
            Lab::Pendulum => (
                self.pendulum.model.analysis.tf.clone(),
                self.pendulum.sim.control.clone(),
            ),
        };
        let key = control.key(&plant, ts);
        if self
            .control_cache
            .as_ref()
            .is_some_and(|cache| cache.lab == self.lab && cache.key == key)
        {
            return;
        }
        let data = if control.is_closed_loop() {
            ClosedLoopAnalysis::build(&plant, &control, ts)
        } else {
            None
        };
        self.control_cache = Some(ControlCache {
            lab: self.lab,
            key,
            data,
        });
    }

    fn perform_export(&mut self, kind: ExportKind) {
        let lab = self.lab;
        let result = {
            let trace = self.active_trace();
            let analysis = self.active_analysis();
            let control = self.active_control();
            let drive = self.active_drive();
            let closed = self.control_cache.as_ref().and_then(|c| c.data.as_ref());
            match kind {
                ExportKind::Csv => export::save_csv(lab, trace),
                ExportKind::Julia => {
                    export::save_julia(lab, analysis, control, drive, closed, trace)
                }
            }
        };
        self.toast = Some(match result {
            Ok(Some(file)) => (
                format!(
                    "{} · {} · {}",
                    kind.label(),
                    file.path.display(),
                    if file.rows > 0 {
                        format!("{} muestras", file.rows)
                    } else {
                        "sin traza".to_string()
                    }
                ),
                Instant::now() + Duration::from_millis(4200),
            ),
            Ok(None) => (
                "Exportación cancelada".to_string(),
                Instant::now() + Duration::from_millis(2200),
            ),
            Err(error) => (
                format!("No se pudo exportar: {error}"),
                Instant::now() + Duration::from_millis(4200),
            ),
        });
    }

    fn refresh_active(&mut self) {
        let ts = self.analysis_view.ts;
        match self.lab {
            Lab::Rlc => self.rlc.refresh(ts, false),
            Lab::Mas => self.mas.refresh(ts, false),
            Lab::Motor => self.motor.refresh(ts, false),
            Lab::Pneumatic => self.pneumatic.refresh(ts, false),
            Lab::Hydraulic => self.hydraulic.refresh(ts, false),
            Lab::Pendulum => self.pendulum.refresh(ts, false),
        }
    }

    fn reset_active(&mut self) {
        match self.lab {
            Lab::Rlc => self.rlc.reset(),
            Lab::Mas => self.mas.reset(),
            Lab::Motor => self.motor.reset(),
            Lab::Pneumatic => self.pneumatic.reset(),
            Lab::Hydraulic => self.hydraulic.reset(),
            Lab::Pendulum => self.pendulum.reset(),
        }
        self.open_shadow = None;
        self.accumulator = 0.0;
        self.history = None;
    }

    fn switch_lab(&mut self, lab: Lab) {
        let was_launcher = self.launcher;
        self.launcher = false;
        self.history = None;
        if was_launcher {
            self.playing = true;
            self.global_view = GlobalView::Systems;
            self.mobile_pane = MobilePane::Physics;
            self.last_tick = Instant::now();
            self.accumulator = 0.0;
        }
        if self.lab != lab {
            self.lab = lab;
            self.open_shadow = None;
            self.accumulator = 0.0;
            self.last_tick = Instant::now();
            self.toast = Some((
                format!("{} · modelo de orden {}", lab.title(), self.active_order()),
                Instant::now() + Duration::from_millis(1500),
            ));
        }
    }

    fn open_launcher(&mut self) {
        self.launcher = true;
        self.playing = false;
        self.history = None;
        self.accumulator = 0.0;
        self.last_tick = Instant::now();
    }

    /// Aplica un componente soltado sobre el lienzo del sistema activo.
    fn apply_drop(&mut self, component: DraggedComponent) {
        let (added, label) = match (self.lab, component) {
            (Lab::Rlc, DraggedComponent::RlcStage) => (self.rlc.add_stage(), "célula L–C"),
            (Lab::Mas, DraggedComponent::MasMass) => (self.mas.add_mass(), "masa acoplada"),
            (Lab::Motor, DraggedComponent::MotorFlywheel) => {
                (self.motor.attach_load(), "volante flexible")
            }
            (Lab::Pneumatic, DraggedComponent::PneumaticStage) => {
                (self.pneumatic.add_stage(), "etapa neumática")
            }
            (Lab::Pneumatic, DraggedComponent::PneumaticNozzleFlapper) => {
                (self.pneumatic.add_nozzle_flapper(), "tobera-aleta")
            }
            (Lab::Pneumatic, DraggedComponent::PneumaticBellows) => {
                (self.pneumatic.add_bellows(), "fuelle")
            }
            (Lab::Hydraulic, DraggedComponent::HydraulicStage) => {
                (self.hydraulic.add_stage(), "etapa hidráulica")
            }
            _ => {
                self.toast = Some((
                    "Ese componente pertenece a otro laboratorio".to_string(),
                    Instant::now() + Duration::from_millis(2200),
                ));
                return;
            }
        };
        if added {
            let order = self.active_order();
            self.last_order = order;
            self.toast = Some((
                format!("{label} añadida · nuevo orden {order}"),
                Instant::now() + Duration::from_millis(2200),
            ));
        } else {
            self.toast = Some((
                format!("No se puede añadir más: límite del modelo alcanzado ({label})"),
                Instant::now() + Duration::from_millis(2400),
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
                Lab::Pneumatic => self.pneumatic.advance(SIM_STEP),
                Lab::Hydraulic => self.hydraulic.advance(SIM_STEP),
                Lab::Pendulum => self.pendulum.advance(SIM_STEP),
            }
        }
        if self.global_view == GlobalView::Scope {
            if let Some(shadow) = self.open_shadow.as_mut() {
                for _ in 0..steps {
                    shadow.plant.advance(SIM_STEP);
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let (space, reset, home, one, two, three, four, five, six) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::R),
                i.key_pressed(egui::Key::H),
                i.key_pressed(egui::Key::Num1),
                i.key_pressed(egui::Key::Num2),
                i.key_pressed(egui::Key::Num3),
                i.key_pressed(egui::Key::Num4),
                i.key_pressed(egui::Key::Num5),
                i.key_pressed(egui::Key::Num6),
            )
        });
        if space {
            self.playing = !self.playing;
            if self.playing {
                self.history = None;
            }
            self.accumulator = 0.0;
        }
        if reset {
            self.reset_active();
        }
        if home {
            self.open_launcher();
            return;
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
        if four {
            self.switch_lab(Lab::Pneumatic);
        }
        if five {
            self.switch_lab(Lab::Hydraulic);
        }
        if six {
            self.switch_lab(Lab::Pendulum);
        }
    }

    fn draw_top(&mut self, ctx: &egui::Context) {
        let active_time = self.active_time();
        let order = self.active_order();
        let playing = self.playing;
        let mut speed = self.speed;
        let pulse = (ctx.input(|i| i.time) * 2.0).sin() as f32 * 0.5 + 0.5;
        let mut requested_view = None;
        let mut requested_lab = None;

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
                        ui.label(RichText::new("SysDynamiCraft").font(semi(16.5)).color(TEXT));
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
                    ui.painter()
                        .rect_filled(sep_rect, CornerRadius::ZERO, BORDER);
                    ui.add_space(4.0);

                    if home_button(ui).clicked() {
                        self.open_launcher();
                    }
                    ui.add_space(5.0);

                    for (view, label, color) in [
                        (GlobalView::Systems, "Sistemas dinámicos", ACCENT),
                        (GlobalView::Scope, "Osciloscopio y control", CYAN),
                        (GlobalView::Diagram, "Diagrama de bloques", VIOLET),
                    ] {
                        if global_tab(ui, label, self.global_view == view, color).clicked() {
                            requested_view = Some(view);
                        }
                        ui.add_space(2.0);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.menu_button(
                            RichText::new("Zoom").font(semi(9.0)).color(MUTED),
                            |ui| {
                                let mut zoom = ui.ctx().zoom_factor();
                                if ui
                                    .add(
                                        egui::Slider::new(&mut zoom, 0.75..=1.5)
                                            .text("Escala"),
                                    )
                                    .changed()
                                {
                                    ui.ctx().set_zoom_factor(zoom);
                                }
                                if ui.button("100 %").clicked() {
                                    ui.ctx().set_zoom_factor(1.0);
                                }
                                if ui.button("Ajustar a la ventana").clicked() {
                                    let s = ui.ctx().screen_rect().size();
                                    let factor = (s.x / 1280.0)
                                        .min(s.y / 700.0)
                                        .clamp(0.75, 1.5);
                                    ui.ctx().set_zoom_factor(factor);
                                }
                            },
                        );
                        ui.add_space(4.0);
                        ui.menu_button(
                            RichText::new("?").font(semi(10.5)).color(CYAN),
                            |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "SysDynamiCraft {}",
                                        env!("CARGO_PKG_VERSION")
                                    ))
                                    .font(semi(9.0))
                                    .color(TEXT),
                                );
                                ui.separator();
                                ui.hyperlink_to(
                                    "GitHub del proyecto",
                                    "https://github.com/fernandezangjesus2908/SysDynamiCraft",
                                );
                                ui.hyperlink_to(
                                    "Reportar un error",
                                    "https://github.com/fernandezangjesus2908/SysDynamiCraft/issues/new?labels=bug",
                                );
                                ui.hyperlink_to(
                                    "Sugerir una mejora",
                                    "https://github.com/fernandezangjesus2908/SysDynamiCraft/issues/new?labels=enhancement",
                                );
                                ui.hyperlink_to(
                                    "Ver issues abiertos",
                                    "https://github.com/fernandezangjesus2908/SysDynamiCraft/issues",
                                );
                            },
                        );
                        ui.add_space(6.0);
                        let mut lang = self.lang;
                        egui::ComboBox::from_id_salt("language")
                            .width(46.0)
                            .selected_text(RichText::new(lang.code()).font(semi(9.0)).color(ACCENT))
                            .show_ui(ui, |ui| {
                                for option in Lang::ALL {
                                    ui.selectable_value(&mut lang, option, option.name());
                                }
                            });
                        if lang != self.lang {
                            self.lang = lang;
                            i18n::set_lang(lang);
                        }
                        ui.label(
                            RichText::new(i18n::t("IDIOMA"))
                                .font(semi(7.2))
                                .color(FAINT),
                        );
                    });
                });

                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    if self.global_view == GlobalView::Systems {
                        ui.label(
                            RichText::new(i18n::t("LABORATORIO"))
                                .font(semi(8.0))
                                .color(FAINT)
                                .extra_letter_spacing(0.9),
                        );
                        ui.add_space(4.0);
                        for (lab, key) in [
                            (Lab::Rlc, "1"),
                            (Lab::Mas, "2"),
                            (Lab::Motor, "3"),
                            (Lab::Pneumatic, "4"),
                            (Lab::Hydraulic, "5"),
                            (Lab::Pendulum, "6"),
                        ] {
                            if lab_tab(ui, lab, self.lab, key).clicked() {
                                requested_lab = Some(lab);
                            }
                            ui.add_space(2.0);
                        }
                    }

                    let remaining = ui.available_width();
                    let right_width = 386.0;
                    if remaining > right_width {
                        ui.add_space(remaining - right_width);
                    }

                    if icon_button(ui, "play", playing).clicked() {
                        self.playing = !self.playing;
                        if self.playing {
                            self.history = None;
                        }
                        self.accumulator = 0.0;
                    }
                    ui.add_space(2.0);
                    if icon_button(ui, "reset", false).clicked() {
                        self.reset_active();
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new(i18n::t("VEL.")).font(semi(7.2)).color(FAINT));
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
                    ui.add_space(7.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            RichText::new(format!("t = {active_time:.3} s"))
                                .font(mono(9.6))
                                .color(TEXT_SOFT),
                        );
                        ui.label(
                            RichText::new(format!("orden {order} · {:.0} FPS", self.fps))
                                .font(mono(8.0))
                                .color(FAINT),
                        );
                    });
                    ui.add_space(7.0);
                    live_badge(ui, playing, pulse);
                });
            });

        self.speed = speed;
        if let Some(view) = requested_view {
            self.switch_global_view(view);
        }
        if let Some(lab) = requested_lab {
            self.switch_lab(lab);
        }
    }

    fn draw_left(&mut self, ctx: &egui::Context, mirror: bool) {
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
            .default_width(292.0)
            .width_range(220.0..=420.0)
            .resizable(true)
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
                            section_label(
                                ui,
                                if mirror {
                                    "Sistema activo · espejo"
                                } else {
                                    "Sistema activo"
                                },
                            );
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
                                    i18n::t(status_text),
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
                            &mut self.pneumatic,
                            &mut self.hydraulic,
                            &mut self.pendulum,
                            !mirror,
                        );
                        new_order = self.active_order();
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(if mirror {
                                "Los sliders y la regulación son un espejo de Sistemas dinámicos: cualquier cambio se aplica a las dos vistas."
                            } else {
                                "Arrastra los componentes al lienzo · Espacio pausa · R reinicia · 1–5 cambia de sistema · H inicio"
                            })
                            .size(8.5)
                            .color(if mirror { CYAN } else { FAINT }),
                        );
                    });
            });

        if new_order != self.last_order {
            self.toast = Some((
                format!("Modelo actualizado · la TF pasa a orden {}", new_order),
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
        let pneumatic_analysis = &self.pneumatic.model.analysis;
        let hydraulic_analysis = &self.hydraulic.model.analysis;
        let pendulum_analysis = &self.pendulum.model.analysis;
        let trace = match lab {
            Lab::Rlc => &self.rlc.sim.trace,
            Lab::Mas => &self.mas.sim.trace,
            Lab::Motor => &self.motor.sim.trace,
            Lab::Pneumatic => &self.pneumatic.sim.trace,
            Lab::Hydraulic => &self.hydraulic.sim.trace,
            Lab::Pendulum => &self.pendulum.sim.trace,
        };
        let control = match lab {
            Lab::Rlc => &self.rlc.sim.control,
            Lab::Mas => &self.mas.sim.control,
            Lab::Motor => &self.motor.sim.control,
            Lab::Pneumatic => &self.pneumatic.sim.control,
            Lab::Hydraulic => &self.hydraulic.sim.control,
            Lab::Pendulum => &self.pendulum.sim.control,
        };
        let closed = self
            .control_cache
            .as_ref()
            .filter(|cache| cache.lab == lab)
            .and_then(|cache| cache.data.as_ref());
        let action = egui::SidePanel::right("analysis-panel")
            .default_width(430.0)
            .width_range(320.0..=600.0)
            .resizable(true)
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(12, 11))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| match lab {
                Lab::Rlc => draw_analysis_panel(
                    ui,
                    lab,
                    rlc_analysis,
                    analysis_view,
                    control,
                    closed,
                    trace,
                ),
                Lab::Mas => draw_analysis_panel(
                    ui,
                    lab,
                    mas_analysis,
                    analysis_view,
                    control,
                    closed,
                    trace,
                ),
                Lab::Motor => draw_analysis_panel(
                    ui,
                    lab,
                    motor_analysis,
                    analysis_view,
                    control,
                    closed,
                    trace,
                ),
                Lab::Pneumatic => draw_analysis_panel(
                    ui,
                    lab,
                    pneumatic_analysis,
                    analysis_view,
                    control,
                    closed,
                    trace,
                ),
                Lab::Hydraulic => draw_analysis_panel(
                    ui,
                    lab,
                    hydraulic_analysis,
                    analysis_view,
                    control,
                    closed,
                    trace,
                ),
                Lab::Pendulum => draw_analysis_panel(
                    ui,
                    lab,
                    pendulum_analysis,
                    analysis_view,
                    control,
                    closed,
                    trace,
                ),
            })
            .inner;
        if let Some(action) = action {
            self.perform_export(action);
        }
    }

    fn draw_central(&mut self, ctx: &egui::Context) {
        let lab = self.lab;
        let analysis = self.active_analysis();
        let closed_loop = self.active_control().is_closed_loop();
        let dc_gain = if closed_loop {
            // En lazo cerrado la referencia ya está en unidades de salida.
            1.0
        } else {
            analysis.metrics.dc_gain.unwrap_or(1.0)
        };
        let playing = self.playing;
        let time_window = self.time_window;
        let show_input = self.show_input;
        let rlc = &self.rlc;
        let mas = &self.mas;
        let motor = &self.motor;
        let pneumatic = &self.pneumatic;
        let hydraulic = &self.hydraulic;
        let pendulum = &self.pendulum;
        let trace = self.active_trace();
        let mut window = self.time_window;
        let mut show_input_local = self.show_input;
        let mut history = self.history;
        let mut drop_response: Option<egui::Response> = None;
        let pulse = (ctx.input(|i| i.time) * 2.0).sin() as f32 * 0.5 + 0.5;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::same(12)))
            .show(ctx, |ui| {
                let avail = ui.available_height();
                let gap = 10.0;
                let min_scope_h = 300.0;
                let anim_h = ((avail - gap) * 0.52)
                    .clamp(300.0, 540.0)
                    .min((avail - gap - min_scope_h).max(180.0));
                let scope_h = (avail - gap - anim_h).max(180.0);

                drop_response = Some(match lab {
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
                    Lab::Pneumatic => draw_animation_card(
                        ui,
                        anim_h,
                        lab,
                        &pneumatic.model.analysis,
                        playing,
                        pulse,
                        |ui, rect| {
                            animation::draw_fluid(ui, rect, pneumatic, &pneumatic.model.analysis);
                        },
                    ),
                    Lab::Hydraulic => draw_animation_card(
                        ui,
                        anim_h,
                        lab,
                        &hydraulic.model.analysis,
                        playing,
                        pulse,
                        |ui, rect| {
                            animation::draw_fluid(ui, rect, hydraulic, &hydraulic.model.analysis);
                        },
                    ),
                    Lab::Pendulum => draw_animation_card(
                        ui,
                        anim_h,
                        lab,
                        &pendulum.model.analysis,
                        playing,
                        pulse,
                        |ui, rect| {
                            animation::draw_pendulum(ui, rect, pendulum);
                        },
                    ),
                });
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
                    &mut history,
                    playing,
                    closed_loop,
                );
                let _ = analysis;
            });

        self.time_window = window;
        self.show_input = show_input_local;
        self.history = history;

        if let Some(response) = drop_response {
            if let Some(component) = response.dnd_release_payload::<DraggedComponent>() {
                self.apply_drop(*component);
            }
        }
    }

    fn draw_scope_central(&mut self, ctx: &egui::Context) {
        let lab = self.lab;
        let analysis = self.active_analysis();
        let mut playing = self.playing;
        let pulse = (ctx.input(|i| i.time) * 2.0).sin() as f32 * 0.5 + 0.5;
        let open_dc_gain = analysis.metrics.dc_gain.unwrap_or(1.0);
        let control_trace = self.active_trace();
        let control = self.active_control();
        let empty_trace = Trace::default();
        let open_trace = self
            .open_shadow
            .as_ref()
            .map(|shadow| shadow.plant.trace())
            .unwrap_or(&empty_trace);
        let rlc = &self.rlc;
        let mas = &self.mas;
        let motor = &self.motor;
        let pneumatic = &self.pneumatic;
        let hydraulic = &self.hydraulic;
        let pendulum = &self.pendulum;
        let mut window = self.time_window;
        let mut show_input = self.show_input;
        let mut settings = self.scope_settings.clone();
        let mut history = self.history;
        let mut action = scope_screen::ScopeAction::default();

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::same(12)))
            .show(ctx, |ui| {
                // La miniatura es solo contexto: los osciloscopios son los
                // protagonistas de esta vista y se llevan el resto del alto.
                // Aun así necesita altura suficiente para que la escena no se
                // aplaste como una franja.
                let mini_h = 148.0_f32.min((ui.available_height() * 0.24).max(120.0));
                match lab {
                    Lab::Rlc => {
                        mini::draw_rlc(ui, mini_h, rlc, playing, pulse);
                    }
                    Lab::Mas => {
                        mini::draw_mas(ui, mini_h, mas, playing, pulse);
                    }
                    Lab::Motor => {
                        mini::draw_motor(ui, mini_h, motor, playing, pulse);
                    }
                    Lab::Pneumatic => {
                        mini::draw_fluid(ui, mini_h, pneumatic, playing, pulse);
                    }
                    Lab::Hydraulic => {
                        mini::draw_fluid(ui, mini_h, hydraulic, playing, pulse);
                    }
                    Lab::Pendulum => {
                        mini::draw_pendulum(ui, mini_h, pendulum, playing, pulse);
                    }
                }
                ui.add_space(8.0);
                action = scope_screen::draw_workspace(
                    ui,
                    ScopeWorkspace {
                        lab,
                        open_trace,
                        control_trace,
                        control,
                        playing: &mut playing,
                        history: &mut history,
                        time_window: &mut window,
                        show_reference: &mut show_input,
                        settings: &mut settings,
                        open_dc_gain,
                    },
                );
            });

        self.playing = playing;
        self.history = history;
        self.time_window = window;
        self.show_input = show_input;
        self.scope_settings = settings;
        if action.enable_pid {
            self.enable_pid_control();
        }
    }

    fn draw_diagram_central(&mut self, ctx: &egui::Context) {
        let lab = self.lab;
        let analysis = match lab {
            Lab::Rlc => &self.rlc.model.analysis,
            Lab::Mas => &self.mas.model.analysis,
            Lab::Motor => &self.motor.model.analysis,
            Lab::Pneumatic => &self.pneumatic.model.analysis,
            Lab::Hydraulic => &self.hydraulic.model.analysis,
            Lab::Pendulum => &self.pendulum.model.analysis,
        };
        let control = match lab {
            Lab::Rlc => &self.rlc.sim.control,
            Lab::Mas => &self.mas.sim.control,
            Lab::Motor => &self.motor.sim.control,
            Lab::Pneumatic => &self.pneumatic.sim.control,
            Lab::Hydraulic => &self.hydraulic.sim.control,
            Lab::Pendulum => &self.pendulum.sim.control,
        };
        let closed = self
            .control_cache
            .as_ref()
            .filter(|cache| cache.lab == lab)
            .and_then(|cache| cache.data.as_ref());
        let waveform = match lab {
            Lab::Rlc => self.rlc.drive.waveform,
            Lab::Mas => self.mas.drive.waveform,
            Lab::Motor => self.motor.drive.waveform,
            Lab::Pneumatic => self.pneumatic.drive.waveform,
            Lab::Hydraulic => self.hydraulic.drive.waveform,
            Lab::Pendulum => self.pendulum.drive.waveform,
        };
        let trace = match lab {
            Lab::Rlc => &self.rlc.sim.trace,
            Lab::Mas => &self.mas.sim.trace,
            Lab::Motor => &self.motor.sim.trace,
            Lab::Pneumatic => &self.pneumatic.sim.trace,
            Lab::Hydraulic => &self.hydraulic.sim.trace,
            Lab::Pendulum => &self.pendulum.sim.trace,
        };
        let sensor = &mut self.sensor;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                block_diagram::draw_tab(
                    ui,
                    lab,
                    analysis,
                    control,
                    closed,
                    sensor,
                    waveform,
                    trace,
                    self.diagram_visit,
                );
            });
    }

    fn draw_mobile(&mut self, ctx: &egui::Context) {
        let portrait = ctx.screen_rect().width() < 700.0;
        self.draw_mobile_top(ctx);
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::same(12)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.set_max_width(560.0);
                    match self.mobile_pane {
                        MobilePane::Physics => self.draw_mobile_physics(ui, portrait),
                        MobilePane::ControlScope => self.draw_mobile_control_scope(ui, portrait),
                        MobilePane::Analysis => self.draw_mobile_analysis(ui),
                        MobilePane::Diagram => self.draw_mobile_diagram(ui),
                    }
                });
            });
    }

    fn draw_mobile_top(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("mobile-top")
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(10, 7))
                    .stroke(Stroke::new(1.0_f32, BORDER)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (logo, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                    draw_logo(ui.painter(), logo);
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(RichText::new("SysDynamiCraft").font(semi(14.0)).color(TEXT));
                        ui.label(RichText::new(self.lab.title()).font(mono(8.2)).color(MUTED));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(ui, "reset", false).clicked() {
                            self.reset_active();
                        }
                        if icon_button(ui, "play", self.playing).clicked() {
                            self.playing = !self.playing;
                            if self.playing {
                                self.history = None;
                            }
                            self.accumulator = 0.0;
                        }
                        if home_button(ui).clicked() {
                            self.open_launcher();
                        }
                    });
                });
                ui.add_space(4.0);
                egui::ScrollArea::horizontal()
                    .id_salt("mobile-panes")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for pane in MobilePane::ALL {
                                let active = self.mobile_pane == pane;
                                if mobile_chip(
                                    ui,
                                    i18n::t(pane.label()),
                                    active,
                                    if active { ACCENT } else { MUTED },
                                )
                                .clicked()
                                {
                                    if pane == MobilePane::Diagram
                                        && self.mobile_pane != MobilePane::Diagram
                                    {
                                        self.diagram_visit = self.diagram_visit.wrapping_add(1);
                                    }
                                    self.mobile_pane = pane;
                                    self.global_view = match pane {
                                        MobilePane::ControlScope => GlobalView::Scope,
                                        MobilePane::Diagram => GlobalView::Diagram,
                                        _ => GlobalView::Systems,
                                    };
                                }
                            }
                        });
                    });
                ui.add_space(3.0);
                egui::ScrollArea::horizontal()
                    .id_salt("mobile-labs")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for lab in Lab::ALL {
                                let active = self.lab == lab;
                                if mobile_chip(
                                    ui,
                                    lab.short(),
                                    active,
                                    if active { lab_color(lab) } else { MUTED },
                                )
                                .clicked()
                                {
                                    self.switch_lab(lab);
                                }
                            }
                            let mut lang = self.lang;
                            egui::ComboBox::from_id_salt("mobile-language")
                                .width(44.0)
                                .selected_text(
                                    RichText::new(lang.code()).font(semi(8.6)).color(ACCENT),
                                )
                                .show_ui(ui, |ui| {
                                    for option in Lang::ALL {
                                        ui.selectable_value(&mut lang, option, option.name());
                                    }
                                });
                            if lang != self.lang {
                                self.lang = lang;
                                i18n::set_lang(lang);
                            }
                        });
                    });
            });
    }

    fn mobile_animation_card(&self, ui: &mut Ui, height: f32, pulse: f32) {
        let playing = self.playing;
        match self.lab {
            Lab::Rlc => draw_animation_card(
                ui,
                height,
                Lab::Rlc,
                &self.rlc.model.analysis,
                playing,
                pulse,
                |ui, rect| {
                    animation::draw_rlc(ui, rect, &self.rlc, &self.rlc.model.analysis);
                },
            ),
            Lab::Mas => draw_animation_card(
                ui,
                height,
                Lab::Mas,
                &self.mas.model.analysis,
                playing,
                pulse,
                |ui, rect| {
                    animation::draw_mas(ui, rect, &self.mas, &self.mas.model.analysis);
                },
            ),
            Lab::Motor => draw_animation_card(
                ui,
                height,
                Lab::Motor,
                &self.motor.model.analysis,
                playing,
                pulse,
                |ui, rect| {
                    animation::draw_motor(ui, rect, &self.motor, &self.motor.model.analysis);
                },
            ),
            Lab::Pneumatic => draw_animation_card(
                ui,
                height,
                Lab::Pneumatic,
                &self.pneumatic.model.analysis,
                playing,
                pulse,
                |ui, rect| {
                    animation::draw_fluid(
                        ui,
                        rect,
                        &self.pneumatic,
                        &self.pneumatic.model.analysis,
                    );
                },
            ),
            Lab::Hydraulic => draw_animation_card(
                ui,
                height,
                Lab::Hydraulic,
                &self.hydraulic.model.analysis,
                playing,
                pulse,
                |ui, rect| {
                    animation::draw_fluid(
                        ui,
                        rect,
                        &self.hydraulic,
                        &self.hydraulic.model.analysis,
                    );
                },
            ),
            Lab::Pendulum => draw_animation_card(
                ui,
                height,
                Lab::Pendulum,
                &self.pendulum.model.analysis,
                playing,
                pulse,
                |ui, rect| {
                    animation::draw_pendulum(ui, rect, &self.pendulum);
                },
            ),
        };
    }

    fn draw_mobile_physics(&mut self, ui: &mut Ui, portrait: bool) {
        let lab = self.lab;
        let analysis = self.active_analysis();
        let closed_loop = self.active_control().is_closed_loop();
        let dc_gain = if closed_loop {
            1.0
        } else {
            analysis.metrics.dc_gain.unwrap_or(1.0)
        };
        let trace = self.active_trace();
        let mut window = self.time_window;
        let mut show_input = self.show_input;
        let mut history = self.history;
        let pulse = (ui.input(|i| i.time) * 2.0).sin() as f32 * 0.5 + 0.5;

        if portrait {
            egui::ScrollArea::vertical()
                .id_salt("mobile-physics")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    self.mobile_animation_card(ui, 230.0, pulse);
                    ui.add_space(8.0);
                    draw_scope_card(
                        ui,
                        300.0,
                        lab,
                        trace,
                        dc_gain,
                        window,
                        show_input,
                        &mut window,
                        &mut show_input,
                        &mut history,
                        self.playing,
                        closed_loop,
                    );
                });
        } else {
            let size = ui.available_size();
            let gap = 8.0;
            let col_w = ((size.x - gap) * 0.5).max(280.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_ui_with_layout(
                    Vec2::new(col_w, size.y),
                    Layout::top_down(Align::Min),
                    |ui| {
                        self.mobile_animation_card(ui, (size.y - 6.0).max(220.0), pulse);
                    },
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    Vec2::new(col_w, size.y),
                    Layout::top_down(Align::Min),
                    |ui| {
                        draw_scope_card(
                            ui,
                            (size.y - 6.0).max(220.0),
                            lab,
                            trace,
                            dc_gain,
                            window,
                            show_input,
                            &mut window,
                            &mut show_input,
                            &mut history,
                            self.playing,
                            closed_loop,
                        );
                    },
                );
            });
        }

        self.time_window = window;
        self.show_input = show_input;
        self.history = history;
    }

    fn draw_mobile_control_scope(&mut self, ui: &mut Ui, portrait: bool) {
        let lab = self.lab;
        egui::ScrollArea::vertical()
            .id_salt("mobile-control-scope")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(format!("{} · {}", i18n::t("Sistema activo"), lab.title()))
                        .font(semi(13.0))
                        .color(TEXT),
                );
                ui.label(RichText::new(lab.description()).size(9.2).color(MUTED));
                ui.add_space(6.0);
                draw_controls(
                    ui,
                    lab,
                    &mut self.rlc,
                    &mut self.mas,
                    &mut self.motor,
                    &mut self.pneumatic,
                    &mut self.hydraulic,
                    &mut self.pendulum,
                    true,
                );
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);
                let scope_height = if portrait { 560.0 } else { 380.0 };
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), scope_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.draw_mobile_scope(ui, portrait),
                );
            });
        let new_order = self.active_order();
        if new_order != self.last_order {
            self.last_order = new_order;
        }
    }

    fn draw_mobile_scope(&mut self, ui: &mut Ui, portrait: bool) {
        let lab = self.lab;
        let analysis = self.active_analysis();
        let mut playing = self.playing;
        let open_dc_gain = analysis.metrics.dc_gain.unwrap_or(1.0);
        let control_trace = self.active_trace();
        let control = self.active_control();
        let empty_trace = Trace::default();
        let open_trace = self
            .open_shadow
            .as_ref()
            .map(|shadow| shadow.plant.trace())
            .unwrap_or(&empty_trace);
        let mut window = self.time_window;
        let mut show_input = self.show_input;
        let mut settings = self.scope_settings.clone();
        if portrait {
            settings.layout = scope_screen::ScopeLayout::Stacked;
        } else if ui.available_width() >= 760.0 {
            settings.layout = scope_screen::ScopeLayout::SideBySide;
        }
        let mut history = self.history;
        let action = scope_screen::draw_workspace(
            ui,
            ScopeWorkspace {
                lab,
                open_trace,
                control_trace,
                control,
                playing: &mut playing,
                history: &mut history,
                time_window: &mut window,
                show_reference: &mut show_input,
                settings: &mut settings,
                open_dc_gain,
            },
        );
        self.playing = playing;
        self.history = history;
        self.time_window = window;
        self.show_input = show_input;
        self.scope_settings = settings;
        if action.enable_pid {
            self.enable_pid_control();
        }
    }

    fn draw_mobile_analysis(&mut self, ui: &mut Ui) {
        let lab = self.lab;
        let analysis_view = &mut self.analysis_view;
        let analysis = match lab {
            Lab::Rlc => &self.rlc.model.analysis,
            Lab::Mas => &self.mas.model.analysis,
            Lab::Motor => &self.motor.model.analysis,
            Lab::Pneumatic => &self.pneumatic.model.analysis,
            Lab::Hydraulic => &self.hydraulic.model.analysis,
            Lab::Pendulum => &self.pendulum.model.analysis,
        };
        let control = match lab {
            Lab::Rlc => &self.rlc.sim.control,
            Lab::Mas => &self.mas.sim.control,
            Lab::Motor => &self.motor.sim.control,
            Lab::Pneumatic => &self.pneumatic.sim.control,
            Lab::Hydraulic => &self.hydraulic.sim.control,
            Lab::Pendulum => &self.pendulum.sim.control,
        };
        let closed = self
            .control_cache
            .as_ref()
            .filter(|cache| cache.lab == lab)
            .and_then(|cache| cache.data.as_ref());
        let trace = match lab {
            Lab::Rlc => &self.rlc.sim.trace,
            Lab::Mas => &self.mas.sim.trace,
            Lab::Motor => &self.motor.sim.trace,
            Lab::Pneumatic => &self.pneumatic.sim.trace,
            Lab::Hydraulic => &self.hydraulic.sim.trace,
            Lab::Pendulum => &self.pendulum.sim.trace,
        };
        egui::ScrollArea::vertical()
            .id_salt("mobile-analysis")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                draw_analysis_panel(ui, lab, analysis, analysis_view, control, closed, trace);
            });
    }

    fn draw_mobile_diagram(&mut self, ui: &mut Ui) {
        let lab = self.lab;
        let analysis = match lab {
            Lab::Rlc => &self.rlc.model.analysis,
            Lab::Mas => &self.mas.model.analysis,
            Lab::Motor => &self.motor.model.analysis,
            Lab::Pneumatic => &self.pneumatic.model.analysis,
            Lab::Hydraulic => &self.hydraulic.model.analysis,
            Lab::Pendulum => &self.pendulum.model.analysis,
        };
        let control = match lab {
            Lab::Rlc => &self.rlc.sim.control,
            Lab::Mas => &self.mas.sim.control,
            Lab::Motor => &self.motor.sim.control,
            Lab::Pneumatic => &self.pneumatic.sim.control,
            Lab::Hydraulic => &self.hydraulic.sim.control,
            Lab::Pendulum => &self.pendulum.sim.control,
        };
        let closed = self
            .control_cache
            .as_ref()
            .filter(|cache| cache.lab == lab)
            .and_then(|cache| cache.data.as_ref());
        let waveform = match lab {
            Lab::Rlc => self.rlc.drive.waveform,
            Lab::Mas => self.mas.drive.waveform,
            Lab::Motor => self.motor.drive.waveform,
            Lab::Pneumatic => self.pneumatic.drive.waveform,
            Lab::Hydraulic => self.hydraulic.drive.waveform,
            Lab::Pendulum => self.pendulum.drive.waveform,
        };
        let trace = match lab {
            Lab::Rlc => &self.rlc.sim.trace,
            Lab::Mas => &self.mas.sim.trace,
            Lab::Motor => &self.motor.sim.trace,
            Lab::Pneumatic => &self.pneumatic.sim.trace,
            Lab::Hydraulic => &self.hydraulic.sim.trace,
            Lab::Pendulum => &self.pendulum.sim.trace,
        };
        block_diagram::draw_tab(
            ui,
            lab,
            analysis,
            control,
            closed,
            &mut self.sensor,
            waveform,
            trace,
            self.diagram_visit,
        );
    }

    fn draw_toast(&mut self, ctx: &egui::Context) {
        if let Some((text, until)) = self.toast.clone() {
            if Instant::now() < until {
                toast_overlay(ctx, &text);
            } else {
                self.toast = None;
            }
        }
    }
}

impl eframe::App for SysDynamicsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        i18n::set_lang(self.lang);
        let now = Instant::now();
        let wall_dt = (now - self.last_tick).as_secs_f64().clamp(0.0, 0.08);
        self.last_tick = now;
        if wall_dt > 1e-5 {
            let inst = 1.0 / wall_dt;
            self.fps = self.fps * 0.92 + inst as f32 * 0.08;
        }

        if self.launcher {
            self.draw_launcher(ctx);
            ctx.request_repaint_after(Duration::from_millis(120));
            return;
        }

        self.handle_shortcuts(ctx);
        if ctx.screen_rect().width() < 1100.0 || ctx.screen_rect().height() < 620.0 {
            // Interfaz móvil: una sola columna navegable, válida tanto en
            // retrato como en apaisado, sin las tres columnas del escritorio.
            self.refresh_active();
            self.ensure_control_cache();
            if self.mobile_pane == MobilePane::ControlScope {
                self.ensure_scope_shadow();
            }
            self.advance_active(wall_dt);
            self.draw_mobile(ctx);
            self.draw_toast(ctx);
            if self.playing || self.toast.is_some() {
                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            return;
        }
        self.draw_top(ctx);
        match self.global_view {
            GlobalView::Systems => self.draw_left(ctx, false),
            GlobalView::Scope => self.draw_left(ctx, true),
            GlobalView::Diagram => {}
        }
        self.refresh_active();
        self.ensure_control_cache();
        if self.global_view == GlobalView::Scope {
            self.ensure_scope_shadow();
        }
        self.advance_active(wall_dt);
        match self.global_view {
            GlobalView::Systems => {
                self.draw_right(ctx);
                self.draw_central(ctx);
            }
            GlobalView::Scope => self.draw_scope_central(ctx),
            GlobalView::Diagram => self.draw_diagram_central(ctx),
        }
        self.draw_toast(ctx);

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

fn home_button(ui: &mut Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(34.0, 36.0), Sense::click());
    let hovered = response.hovered();
    if hovered {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), CARD_ALT);
    }
    let c = rect.center();
    let color = if hovered { ACCENT } else { MUTED };
    // Tejado.
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(c.x - 8.0, c.y - 1.0),
            egui::pos2(c.x, c.y - 8.0),
            egui::pos2(c.x + 8.0, c.y - 1.0),
        ],
        Color32::TRANSPARENT,
        Stroke::new(1.4_f32, color),
    ));
    ui.painter().line_segment(
        [
            egui::pos2(c.x - 6.0, c.y - 1.0),
            egui::pos2(c.x - 6.0, c.y + 7.0),
        ],
        Stroke::new(1.4_f32, color),
    );
    ui.painter().line_segment(
        [
            egui::pos2(c.x + 6.0, c.y - 1.0),
            egui::pos2(c.x + 6.0, c.y + 7.0),
        ],
        Stroke::new(1.4_f32, color),
    );
    ui.painter().line_segment(
        [
            egui::pos2(c.x - 6.0, c.y + 7.0),
            egui::pos2(c.x + 6.0, c.y + 7.0),
        ],
        Stroke::new(1.4_f32, color),
    );
    ui.painter().rect_filled(
        Rect::from_center_size(egui::pos2(c.x, c.y + 3.0), Vec2::new(4.0, 7.0)),
        CornerRadius::same(1),
        color,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.on_hover_text(i18n::t("Volver al menú de inicio (H)"))
}

fn launcher_card(ui: &mut Ui, lab: Lab, width: f32) -> egui::Response {
    let height = 198.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let color = lab_color(lab);
    let hovered = response.hovered();
    let fill = if hovered { CARD_STRONG } else { CARD };
    let stroke = if hovered {
        color.gamma_multiply(0.8)
    } else {
        BORDER
    };
    paint_card(ui.painter(), rect, fill, stroke);
    if hovered {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(14), color.gamma_multiply(0.035));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let icon_rect = Rect::from_min_size(rect.min + Vec2::new(16.0, 16.0), Vec2::splat(50.0));
    ui.painter().rect_filled(
        icon_rect,
        CornerRadius::same(11),
        color.gamma_multiply(0.09),
    );
    ui.painter().rect_stroke(
        icon_rect,
        CornerRadius::same(11),
        Stroke::new(1.0_f32, color.gamma_multiply(0.35)),
        StrokeKind::Inside,
    );
    draw_lab_icon(ui.painter(), icon_rect.shrink(8.0), lab, color);

    ui.painter().text(
        rect.min + Vec2::new(78.0, 20.0),
        Align2::LEFT_TOP,
        lab.title(),
        semi(16.5),
        TEXT,
    );
    ui.painter().text(
        rect.min + Vec2::new(78.0, 42.0),
        Align2::LEFT_TOP,
        lab.subtitle(),
        FontId::new(9.2, egui::FontFamily::Monospace),
        color,
    );
    let desc = ui.painter().layout(
        lab.description().to_string(),
        FontId::new(10.4, egui::FontFamily::Proportional),
        MUTED,
        width - 34.0,
    );
    ui.painter()
        .galley(rect.min + Vec2::new(17.0, 82.0), desc, MUTED);

    let badge_y = rect.bottom() - 43.0;
    let mut bx = rect.left() + 16.0;
    for (text, c) in [
        (
            format!(
                "ORDEN {}",
                match lab {
                    Lab::Rlc | Lab::Mas | Lab::Motor => 2,
                    Lab::Pneumatic | Lab::Hydraulic | Lab::Pendulum => 2,
                }
            ),
            color,
        ),
        (i18n::t("DRAG & DROP").to_string(), CYAN),
        (i18n::t("ANÁLISIS").to_string(), VIOLET),
    ] {
        let galley = ui.painter().layout_no_wrap(text, semi(8.2), c);
        let r = Rect::from_min_size(
            egui::pos2(bx, badge_y),
            galley.size() + Vec2::new(13.0, 5.0),
        );
        ui.painter()
            .rect_filled(r, CornerRadius::same(20), c.gamma_multiply(0.08));
        ui.painter().galley(r.min + Vec2::new(6.5, 2.5), galley, c);
        bx = r.right() + 6.0;
    }
    ui.painter().text(
        rect.right_bottom() - Vec2::new(17.0, 21.0),
        Align2::RIGHT_BOTTOM,
        i18n::t("ABRIR  →"),
        semi(10.0),
        if hovered { color } else { FAINT },
    );
    response.on_hover_text(format!("Abrir {}", lab.title()))
}

fn draw_lab_icon(painter: &egui::Painter, rect: Rect, lab: Lab, color: Color32) {
    let c = rect.center();
    match lab {
        Lab::Rlc => {
            painter.line_segment(
                [
                    egui::pos2(rect.left(), c.y),
                    egui::pos2(rect.left() + 8.0, c.y),
                ],
                Stroke::new(1.4_f32, color),
            );
            let mut pts = vec![egui::pos2(rect.left() + 8.0, c.y)];
            for k in 0..3 {
                let x = rect.left() + 8.0 + k as f32 * 6.0;
                pts.push(egui::pos2(x + 3.0, c.y - 5.0));
                pts.push(egui::pos2(x + 6.0, c.y + 5.0));
            }
            pts.push(egui::pos2(rect.left() + 28.0, c.y));
            painter.add(egui::Shape::line(pts, Stroke::new(1.3_f32, color)));
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 28.0, c.y),
                    egui::pos2(rect.left() + 34.0, c.y),
                ],
                Stroke::new(1.4_f32, color),
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 34.0, c.y - 7.0),
                    egui::pos2(rect.left() + 34.0, c.y + 7.0),
                ],
                Stroke::new(1.8_f32, color),
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 38.0, c.y - 7.0),
                    egui::pos2(rect.left() + 38.0, c.y + 7.0),
                ],
                Stroke::new(1.8_f32, color),
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 38.0, c.y),
                    egui::pos2(rect.right(), c.y),
                ],
                Stroke::new(1.4_f32, color),
            );
        }
        Lab::Mas => {
            painter.rect_filled(
                Rect::from_min_max(
                    egui::pos2(rect.left(), c.y - 11.0),
                    egui::pos2(rect.left() + 4.0, c.y + 11.0),
                ),
                CornerRadius::same(1),
                color.gamma_multiply(0.7),
            );
            let mut pts = vec![egui::pos2(rect.left() + 4.0, c.y)];
            for k in 0..4 {
                let x = rect.left() + 4.0 + k as f32 * 5.0;
                pts.push(egui::pos2(x + 2.5, c.y - 6.0));
                pts.push(egui::pos2(x + 5.0, c.y + 6.0));
            }
            pts.push(egui::pos2(rect.left() + 25.0, c.y));
            painter.add(egui::Shape::line(pts, Stroke::new(1.2_f32, color)));
            painter.rect_filled(
                Rect::from_min_size(
                    egui::pos2(rect.left() + 25.0, c.y - 9.0),
                    Vec2::new(17.0, 18.0),
                ),
                CornerRadius::same(3),
                color.gamma_multiply(0.5),
            );
            painter.rect_stroke(
                Rect::from_min_size(
                    egui::pos2(rect.left() + 25.0, c.y - 9.0),
                    Vec2::new(17.0, 18.0),
                ),
                CornerRadius::same(3),
                Stroke::new(1.2_f32, color),
                StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 2.0, c.y + 14.0),
                    egui::pos2(rect.right(), c.y + 14.0),
                ],
                Stroke::new(1.2_f32, color.gamma_multiply(0.5)),
            );
        }
        Lab::Motor => {
            painter.circle_filled(c, 15.0, color.gamma_multiply(0.12));
            painter.circle_stroke(c, 15.0, Stroke::new(1.5_f32, color));
            painter.text(c, Align2::CENTER_CENTER, "M", semi(14.0), color);
            painter.line_segment(
                [egui::pos2(c.x + 15.0, c.y), egui::pos2(rect.right(), c.y)],
                Stroke::new(2.0_f32, color.gamma_multiply(0.7)),
            );
        }
        Lab::Pneumatic | Lab::Hydraulic => {
            let fluid_color = color;
            painter.rect_stroke(
                Rect::from_min_max(
                    egui::pos2(rect.left() + 2.0, c.y - 12.0),
                    egui::pos2(rect.right() - 3.0, c.y + 12.0),
                ),
                CornerRadius::same(3),
                Stroke::new(1.4_f32, fluid_color),
                StrokeKind::Inside,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    egui::pos2(rect.left() + 14.0, c.y - 10.0),
                    egui::pos2(rect.left() + 18.0, c.y + 10.0),
                ),
                CornerRadius::same(1),
                fluid_color.gamma_multiply(0.7),
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 18.0, c.y),
                    egui::pos2(rect.right() - 2.0, c.y),
                ],
                Stroke::new(1.8_f32, fluid_color.gamma_multiply(0.6)),
            );
            for k in 0..3 {
                let x = rect.left() + 5.0 + k as f32 * 5.0;
                painter.circle_filled(
                    egui::pos2(x, c.y + 4.0),
                    1.5,
                    fluid_color.gamma_multiply(0.6),
                );
            }
        }
        Lab::Pendulum => {
            let pivot = egui::pos2(c.x, rect.top() + 4.0);
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 2.0, pivot.y),
                    egui::pos2(rect.right() - 2.0, pivot.y),
                ],
                Stroke::new(1.4_f32, color.gamma_multiply(0.5)),
            );
            painter.line_segment(
                [pivot, egui::pos2(pivot.x + 15.0, pivot.y + 22.0)],
                Stroke::new(1.6_f32, color),
            );
            painter.circle_filled(egui::pos2(pivot.x + 15.0, pivot.y + 22.0), 4.5, color);
            painter.circle_filled(pivot, 2.0, color.gamma_multiply(0.7));
        }
    }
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

fn global_tab(ui: &mut Ui, label: &str, active: bool, color: Color32) -> egui::Response {
    let label = i18n::t(label);
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        semi(10.4),
        if active { TEXT } else { MUTED },
    );
    let width = galley.size().x + 34.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    let hovered = response.hovered();
    if active {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), color.gamma_multiply(0.11));
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, color.gamma_multiply(0.42)),
            StrokeKind::Inside,
        );
        ui.painter().rect_filled(
            Rect::from_min_size(
                egui::pos2(rect.left() + 12.0, rect.bottom() - 3.0),
                Vec2::new(rect.width() - 24.0, 2.0),
            ),
            CornerRadius::same(2),
            color,
        );
    } else if hovered {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), CARD_ALT);
    }
    ui.painter().circle_filled(
        egui::pos2(rect.left() + 13.0, rect.center().y - 1.0),
        3.2,
        if active { color } else { FAINT },
    );
    ui.painter().galley(
        egui::pos2(
            rect.left() + 23.0,
            rect.center().y - galley.size().y * 0.5 - 1.0,
        ),
        galley,
        if active { TEXT } else { MUTED },
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn lab_tab(ui: &mut Ui, lab: Lab, current: Lab, key: &str) -> egui::Response {
    let active = lab == current;
    let color = lab_color(lab);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(96.0, 36.0), Sense::click());
    let hovered = response.hovered();
    if active {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), color.gamma_multiply(0.11));
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.0_f32, color.gamma_multiply(0.42)),
            StrokeKind::Inside,
        );
    } else if hovered {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), CARD_ALT);
    }
    let dot = egui::pos2(rect.left() + 13.0, rect.center().y);
    ui.painter()
        .circle_filled(dot, 3.4, if active { color } else { FAINT });
    ui.painter().text(
        egui::pos2(rect.left() + 23.0, rect.center().y),
        Align2::LEFT_CENTER,
        lab.short(),
        FontId::new(10.7, egui::FontFamily::Proportional),
        if active { TEXT } else { MUTED },
    );
    ui.painter().text(
        egui::pos2(rect.right() - 8.0, rect.center().y),
        Align2::RIGHT_CENTER,
        key,
        FontId::new(8.0, egui::FontFamily::Monospace),
        if active {
            color.gamma_multiply(0.7)
        } else {
            FAINT
        },
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.on_hover_text(lab.title())
}

fn mobile_chip(ui: &mut Ui, label: &str, active: bool, color: Color32) -> egui::Response {
    let button = Button::new(RichText::new(label).font(semi(8.8)).color(if active {
        BG_DEEP
    } else {
        color
    }))
    .fill(if active { color } else { CARD_ALT })
    .stroke(Stroke::new(1.0_f32, if active { color } else { BORDER }))
    .corner_radius(12)
    .min_size(Vec2::new(0.0, 22.0));
    ui.add(button)
}

fn live_badge(ui: &mut Ui, playing: bool, pulse: f32) {
    let color = if playing { GREEN } else { MUTED };
    let text = i18n::t(if playing { "EN VIVO" } else { "EN PAUSA" });
    Frame::new()
        .fill(color.gamma_multiply(0.07))
        .corner_radius(20)
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.28)))
        .inner_margin(Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                let alpha = if playing { 0.35 + 0.65 * pulse } else { 0.4 };
                ui.painter()
                    .circle_filled(rect.center(), 3.2, color.gamma_multiply(alpha));
                ui.label(RichText::new(text).font(semi(8.7)).color(color));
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
) -> egui::Response {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    paint_card(ui.painter(), rect, CARD, BORDER);
    let header = Rect::from_min_size(
        rect.min + Vec2::new(14.0, 10.0),
        Vec2::new(rect.width() - 28.0, 26.0),
    );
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
    let response = ui.interact(
        body_rect,
        ui.id().with(("canvas-drop", lab.short())),
        Sense::hover(),
    );
    if let Some(payload) = response.dnd_hover_payload::<DraggedComponent>() {
        let (text, color) = match (lab, *payload) {
            (Lab::Rlc, DraggedComponent::RlcStage) => ("Suelta para añadir una célula L–C", ACCENT),
            (Lab::Mas, DraggedComponent::MasMass) => ("Suelta para acoplar una masa", AMBER),
            (Lab::Motor, DraggedComponent::MotorFlywheel) => {
                ("Suelta para acoplar el volante flexible", CYAN)
            }
            (Lab::Pneumatic, DraggedComponent::PneumaticStage) => {
                ("Suelta para añadir una etapa neumática", VIOLET)
            }
            (Lab::Hydraulic, DraggedComponent::HydraulicStage) => {
                ("Suelta para añadir una etapa hidráulica", CORAL)
            }
            _ => ("Este componente no pertenece a este laboratorio", CORAL),
        };
        ui.painter().rect_filled(
            body_rect,
            CornerRadius::same(11),
            color.gamma_multiply(0.07),
        );
        ui.painter().rect_stroke(
            body_rect,
            CornerRadius::same(11),
            Stroke::new(2.0_f32, color),
            StrokeKind::Inside,
        );
        ui.painter().text(
            body_rect.center(),
            Align2::CENTER_CENTER,
            text,
            semi(14.0),
            color,
        );
    }
    response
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
    history: &mut Option<f64>,
    playing: bool,
    closed_loop: bool,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    paint_card(ui.painter(), rect, CARD, BORDER);
    let inner = rect.shrink(13.0);
    let compact_header = inner.width() < 560.0;
    let header_h = if compact_header { 56.0 } else { 28.0 };
    let t_start = trace.t.first().copied().unwrap_or(0.0);
    let t_end = trace.t.last().copied().unwrap_or(t_start);
    let mut toggle_history = false;
    let mut go_live = false;

    {
        let row1_h = 26.0;
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_size(
                    inner.min,
                    Vec2::new(inner.width(), row1_h),
                ))
                .id_salt("scope-header")
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.spacing_mut().item_spacing.x = 7.0;
        child.label(
            RichText::new(i18n::t("Monitor en vivo"))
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
        let checkbox = child.checkbox(
            show_input_state,
            if closed_loop { "Referencia" } else { "Entrada" },
        );
        if checkbox.hovered() {
            child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        let status_text = format!(
            "{} · {:.0} Hz · RK4",
            if playing { "EN VIVO" } else { "PAUSA" },
            SIM_HZ
        );
        if compact_header {
            let mut row2 = ui.new_child(
                UiBuilder::new()
                    .max_rect(Rect::from_min_size(
                        inner.min + Vec2::new(0.0, 26.0),
                        Vec2::new(inner.width(), row1_h),
                    ))
                    .id_salt("scope-header-tools")
                    .layout(Layout::right_to_left(Align::Center)),
            );
            row2.spacing_mut().item_spacing.x = 5.0;
            for (label, val) in [("16 s", 16.0), ("8 s", 8.0), ("4 s", 4.0)] {
                let active = (*window - val).abs() < 0.1;
                let b = Button::new(RichText::new(label).font(mono(8.2)).color(if active {
                    BG_DEEP
                } else {
                    MUTED
                }))
                .fill(if active { ACCENT } else { CARD_ALT })
                .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
                .corner_radius(5)
                .min_size(Vec2::new(28.0, 20.0));
                if row2.add(b).clicked() {
                    *window = val;
                }
            }
            if !playing {
                let active = history.is_some();
                let b = Button::new(
                    RichText::new(if active { "EN VIVO" } else { "HISTORIAL" })
                        .font(semi(8.0))
                        .color(if active { BG_DEEP } else { AMBER }),
                )
                .fill(if active { GREEN } else { CARD_ALT })
                .stroke(Stroke::new(1.0_f32, if active { GREEN } else { AMBER }))
                .corner_radius(5)
                .min_size(Vec2::new(28.0, 20.0));
                if row2.add(b).clicked() {
                    if active {
                        go_live = true;
                    } else {
                        toggle_history = true;
                    }
                }
            }
            row2.label(RichText::new(status_text).font(mono(7.6)).color(FAINT));
        } else {
            child.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for (label, val) in [("16 s", 16.0), ("8 s", 8.0), ("4 s", 4.0)] {
                    let active = (*window - val).abs() < 0.1;
                    let b = Button::new(RichText::new(label).font(mono(8.2)).color(if active {
                        BG_DEEP
                    } else {
                        MUTED
                    }))
                    .fill(if active { ACCENT } else { CARD_ALT })
                    .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
                    .corner_radius(5)
                    .min_size(Vec2::new(28.0, 20.0));
                    if ui.add(b).clicked() {
                        *window = val;
                    }
                }
                if !playing {
                    let active = history.is_some();
                    let b = Button::new(
                        RichText::new(if active { "EN VIVO" } else { "HISTORIAL" })
                            .font(semi(8.0))
                            .color(if active { BG_DEEP } else { AMBER }),
                    )
                    .fill(if active { GREEN } else { CARD_ALT })
                    .stroke(Stroke::new(1.0_f32, if active { GREEN } else { AMBER }))
                    .corner_radius(5)
                    .min_size(Vec2::new(28.0, 20.0));
                    if ui.add(b).clicked() {
                        if active {
                            go_live = true;
                        } else {
                            toggle_history = true;
                        }
                    }
                }
                ui.label(RichText::new(status_text).font(mono(7.6)).color(FAINT));
            });
        }
    }

    // Barra de revisión: la simulación está en pausa y el instante elegido se
    // pinta en el centro del osciloscopio.
    let history_h = if history.is_some() { 26.0 } else { 0.0 };
    if let Some(selected) = history.as_mut() {
        let strip = Rect::from_min_size(
            inner.min + Vec2::new(0.0, header_h + 1.0),
            Vec2::new(inner.width(), 22.0),
        );
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(strip)
                .id_salt("scope-history")
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.spacing_mut().item_spacing.x = 7.0;
        child.label(RichText::new("⏱").font(mono(9.0)).color(AMBER));
        let lo = t_start;
        let hi = t_end.max(lo + 0.001);
        let mut value = selected.clamp(lo, hi);
        let slider = egui::Slider::new(&mut value, lo..=hi)
            .show_value(false)
            .trailing_fill(true);
        if child
            .add_sized(Vec2::new((strip.width() - 230.0).max(70.0), 18.0), slider)
            .changed()
        {
            *selected = value;
        }
        let mut exact = value;
        let dv = egui::DragValue::new(&mut exact)
            .speed(0.01)
            .range(lo..=hi)
            .fixed_decimals(3)
            .suffix(" s");
        if child.add_sized(Vec2::new(86.0, 18.0), dv).changed() {
            *selected = exact;
        }
        child.label(RichText::new("· AHORA").font(mono(8.4)).color(AMBER));
    }
    if toggle_history {
        *history = Some(t_end);
    }
    if go_live {
        *history = None;
    }

    let body_top = inner.top() + header_h + history_h + 5.0;
    let body = Rect::from_min_max(egui::pos2(inner.left(), body_top), inner.max);
    if body.width() < 40.0 || body.height() < 40.0 {
        return;
    }
    let gap = 8.0;
    let main_w = (body.width() * 0.68 - gap).max(80.0);
    let main_rect = Rect::from_min_size(body.min, Vec2::new(main_w, body.height()));
    let phase_rect = Rect::from_min_max(egui::pos2(main_rect.right() + gap, body.top()), body.max);
    let response = ui.interact(
        main_rect,
        ui.id().with("live-scope"),
        Sense::click_and_drag(),
    );
    if response.dragged() {
        let sec_per_px = time_window / main_rect.width().max(1.0) as f64;
        let dt = -response.drag_delta().x as f64 * sec_per_px;
        let hi = t_end.max(t_start + 0.001);
        match history.as_mut() {
            Some(selected) => *selected = (*selected + dt).clamp(t_start, hi),
            None => *history = Some((t_end + dt).clamp(t_start, hi)),
        }
    }
    let style = ScopeStyle {
        lab,
        window: time_window,
        dc_gain,
        show_input,
        center: *history,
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
        .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -14.0))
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
                        ui.label(RichText::new(text).font(semi(10.2)).color(ACCENT));
                    });
                });
        });
}

// Reexport usado por el resto del módulo.
use eframe::egui::FontId;
