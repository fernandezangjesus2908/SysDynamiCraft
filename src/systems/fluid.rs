//! Sistemas de fluidos de segundo orden: neumático e hidráulico.
//!
//! Se modela una línea de fluido con analogía eléctrica R–L–C:
//!
//! ```text
//! p_s ── R1 ── L1 ──┬── R2 ── L2 ── ... ──┬── p_c
//!                    │                     │
//!                   C1                    Cm
//!                    │                     │
//!                   ─┴─                   ─┴─
//! ```
//!
//! - `R` es la resistencia al flujo (orificio, válvula o fuga).
//! - `L` es la inertancia del fluido (masa del fluido en la tubería).
//! - `C` es la capacitancia fluida (acumulador o volumen compresible).
//!
//! Con una sola etapa el modelo es de segundo orden:
//!
//! ```text
//! P_c(s)         1
//! ────── = ─────────────────
//! P_s(s)   L·C·s² + R·C·s + 1
//! ```
//!
//! Estados: [p_1 … p_m, q_1 … q_m], presiones nodales y caudales.

use crate::analysis::Analysis;
use crate::math::{fmt_num, Mat, StateSpace};
use crate::systems::{
    key_bool, key_drive, key_f64, key_finish, key_start, key_usize, CachedAnalysis, Drive, SimCore,
    Waveform, DEFAULT_TS,
};

/// Presión de referencia usada por la interfaz: 1 bar = 1e5 Pa.
const BAR: f64 = 1.0e5;
/// Conversión de m³/s a L/min.
const M3S_TO_LMIN: f64 = 60_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidKind {
    Pneumatic,
    Hydraulic,
}

impl FluidKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Pneumatic => "Sistema neumático",
            Self::Hydraulic => "Sistema hidráulico",
        }
    }

    pub fn medium(self) -> &'static str {
        match self {
            Self::Pneumatic => "aire comprimido",
            Self::Hydraulic => "aceite hidráulico",
        }
    }

    pub fn default_stage(self) -> FluidStage {
        match self {
            Self::Pneumatic => FluidStage {
                // Orificio de 0,0052 bar·s/L, inertancia de 1e-4 bar·s²/L y
                // acumulador de 1,8 L/bar. ωₙ ≈ 74,5 rad/s y ζ ≈ 0,35.
                r: 5.2e5,
                l: 1.0e4,
                c: 1.8e-8,
            },
            Self::Hydraulic => FluidStage {
                // Válvula de 0,35 bar·s/L, tubería de 0,01275 bar·s²/L y
                // acumulador de 0,05 L/bar. ωₙ ≈ 39,6 rad/s y ζ ≈ 0,35.
                r: 3.5e7,
                l: 1.275e6,
                c: 5.0e-10,
            },
        }
    }

    pub fn default_load(self) -> f64 {
        match self {
            Self::Pneumatic => 2.0e6,
            Self::Hydraulic => 2.0e8,
        }
    }

    pub fn default_drive(self) -> Drive {
        match self {
            Self::Pneumatic => Drive::new(Waveform::Step, 4.0, 0.8),
            Self::Hydraulic => Drive::new(Waveform::Step, 80.0, 0.8),
        }
    }

    pub fn r_range(self) -> std::ops::RangeInclusive<f64> {
        match self {
            // Valores en bar·s/L (unidad de presentación).
            Self::Pneumatic => 0.0005..=0.05,
            Self::Hydraulic => 0.02..=2.0,
        }
    }

    pub fn l_range(self) -> std::ops::RangeInclusive<f64> {
        // Valores en bar·s²/L.
        match self {
            Self::Pneumatic => 0.00002..=0.001,
            Self::Hydraulic => 0.001..=0.1,
        }
    }

    pub fn c_range(self) -> std::ops::RangeInclusive<f64> {
        // Valores en L/bar.
        match self {
            Self::Pneumatic => 0.2..=10.0,
            Self::Hydraulic => 0.005..=0.5,
        }
    }

    pub fn load_range(self) -> std::ops::RangeInclusive<f64> {
        // Valores en bar·s/L.
        match self {
            Self::Pneumatic => 0.0005..=0.05,
            Self::Hydraulic => 0.01..=2.0,
        }
    }

    pub fn amplitude_range(self) -> std::ops::RangeInclusive<f64> {
        match self {
            Self::Pneumatic => 0.5..=10.0,
            Self::Hydraulic => 10.0..=250.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct FluidStage {
    /// Resistencia al flujo [Pa·s/m³].
    pub r: f64,
    /// Inertancia del fluido [Pa·s²/m³].
    pub l: f64,
    /// Capacitancia fluida [m³/Pa].
    pub c: f64,
}

impl FluidStage {
    /// Resistencia de presentación en bar·s/L.
    pub fn r_display(&self) -> f64 {
        self.r * 1.0e-8
    }

    pub fn set_r_display(&mut self, value: f64) {
        self.r = value * 1.0e8;
    }

    /// Inertancia de presentación en bar·s²/L.
    pub fn l_display(&self) -> f64 {
        self.l * 1.0e-8
    }

    pub fn set_l_display(&mut self, value: f64) {
        self.l = value * 1.0e8;
    }

    /// Capacitancia de presentación en L/bar.
    pub fn c_display(&self) -> f64 {
        self.c * 1.0e8
    }

    pub fn set_c_display(&mut self, value: f64) {
        self.c = value * 1.0e-8;
    }
}

/// Tobera-aleta: divisor de presión neumático de primer orden.
///
/// La presión de alimentación entra por un restrictor fijo `R_f` y se escapa
/// por la tobera `R_n`, cuyo valor depende de la separación de la aleta. El
/// volumen intermedio aporta la capacidad `C_n`:
///
/// ```text
/// C_n·dp_n/dt = (p_s − p_n)/R_f − p_n/R_n
/// ```
///
/// La ganancia estática es `p_n/p_s = R_n/(R_f + R_n)`.
#[derive(Clone, Debug)]
pub struct NozzleFlapper {
    /// Restrictor fijo [Pa·s/m³].
    pub r_fixed: f64,
    /// Resistencia equivalente de la tobera [Pa·s/m³].
    pub r_nozzle: f64,
    /// Capacidad del volumen intermedio [m³/Pa].
    pub capacitance: f64,
}

impl NozzleFlapper {
    pub fn new() -> Self {
        Self {
            r_fixed: 5.2e5,
            r_nozzle: 5.2e5,
            capacitance: 1.8e-8,
        }
    }

    pub fn gain(&self) -> f64 {
        let total = self.r_fixed + self.r_nozzle;
        if total.abs() < 1e-12 {
            0.0
        } else {
            self.r_nozzle / total
        }
    }

    pub fn time_constant(&self) -> f64 {
        let parallel = self.r_fixed * self.r_nozzle / (self.r_fixed + self.r_nozzle).max(1e-12);
        self.capacitance * parallel
    }

    pub fn r_fixed_display(&self) -> f64 {
        self.r_fixed * 1.0e-8
    }

    pub fn set_r_fixed_display(&mut self, value: f64) {
        self.r_fixed = value.max(1e-6) * 1.0e8;
    }

    pub fn r_nozzle_display(&self) -> f64 {
        self.r_nozzle * 1.0e-8
    }

    pub fn set_r_nozzle_display(&mut self, value: f64) {
        self.r_nozzle = value.max(1e-6) * 1.0e8;
    }

    pub fn capacitance_display(&self) -> f64 {
        self.capacitance * 1.0e8
    }

    pub fn set_capacitance_display(&mut self, value: f64) {
        self.capacitance = value.max(1e-6) * 1.0e-8;
    }
}

impl Default for NozzleFlapper {
    fn default() -> Self {
        Self::new()
    }
}

/// Fuelle de salida: capacidad neumática con pared móvil, masa, muelle y
/// amortiguamiento.
///
/// La presión del nodo final ejerce una fuerza `A·p_c` sobre el fuelle y el
/// caudal consumido por el movimiento es `A·v`. Las ecuaciones son
///
/// ```text
/// m·v' + c·v + k·x = A·p_c
/// C·p_c' = q_m − p_c/R_L − A·v
/// ```
#[derive(Clone, Debug)]
pub struct Bellows {
    /// Área efectiva [m²].
    pub area: f64,
    /// Rigidez equivalente [N/m].
    pub stiffness: f64,
    /// Amortiguamiento mecánico [N·s/m].
    pub damping: f64,
    /// Masa móvil [kg].
    pub mass: f64,
}

impl Bellows {
    pub fn new() -> Self {
        Self {
            area: 1.2e-3,
            stiffness: 5.0e4,
            damping: 18.0,
            mass: 0.25,
        }
    }

    pub fn natural_frequency(&self) -> f64 {
        (self.stiffness / self.mass.max(1e-9)).sqrt()
    }
}

impl Default for Bellows {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug)]
pub struct FluidSystem {
    pub kind: FluidKind,
    pub stages: Vec<FluidStage>,
    pub load_enabled: bool,
    /// Resistencia de carga/fuga [Pa·s/m³].
    pub r_load: f64,
    /// Tobera-aleta opcional (solo neumática).
    pub nozzle: Option<NozzleFlapper>,
    /// Fuelle de salida opcional (solo neumática).
    pub bellows: Option<Bellows>,
    /// Presión de suministro en bar.
    pub drive: Drive,
    pub sim: SimCore,
    pub model: CachedAnalysis,
}

impl FluidSystem {
    pub fn new(kind: FluidKind) -> Self {
        let mut system = Self {
            kind,
            stages: vec![kind.default_stage()],
            load_enabled: false,
            r_load: kind.default_load(),
            nozzle: None,
            bellows: None,
            drive: kind.default_drive(),
            sim: SimCore::new(2),
            model: CachedAnalysis {
                analysis: Analysis::new(
                    StateSpace::new(Mat::zeros(1, 1), vec![0.0], vec![0.0], 0.0),
                    DEFAULT_TS,
                ),
                key: 0,
            },
        };
        system.refresh(DEFAULT_TS, true);
        system
    }

    pub fn order(&self) -> usize {
        2 * self.stages.len()
            + usize::from(self.nozzle.is_some())
            + if self.bellows.is_some() { 2 } else { 0 }
    }

    pub fn stage_count(&self) -> usize {
        self.stages.len()
    }

    pub fn add_nozzle_flapper(&mut self) -> bool {
        if self.kind != FluidKind::Pneumatic || self.nozzle.is_some() {
            return false;
        }
        self.nozzle = Some(NozzleFlapper::new());
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn remove_nozzle_flapper(&mut self) -> bool {
        if self.nozzle.take().is_none() {
            return false;
        }
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn add_bellows(&mut self) -> bool {
        if self.kind != FluidKind::Pneumatic || self.bellows.is_some() {
            return false;
        }
        self.bellows = Some(Bellows::new());
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn remove_bellows(&mut self) -> bool {
        if self.bellows.take().is_none() {
            return false;
        }
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn nozzle_index(&self) -> Option<usize> {
        self.nozzle.as_ref().map(|_| 2 * self.stages.len())
    }

    pub fn bellows_index(&self) -> Option<usize> {
        self.bellows
            .as_ref()
            .map(|_| 2 * self.stages.len() + usize::from(self.nozzle.is_some()))
    }

    pub fn add_stage(&mut self) -> bool {
        if self.stages.len() >= 4 {
            return false;
        }
        let mut stage = self.kind.default_stage();
        // Las etapas adicionales reparten la resistencia y la inertancia para
        // que la respuesta global siga siendo cómoda de visualizar.
        stage.r *= 0.55;
        stage.l *= 0.55;
        stage.c *= 0.75;
        self.stages.push(stage);
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn remove_stage(&mut self) -> bool {
        if self.stages.len() <= 1 {
            return false;
        }
        self.stages.pop();
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn set_preset(&mut self, preset: FluidPreset) {
        let zeta = match preset {
            FluidPreset::Under => 0.25,
            FluidPreset::Critical => 1.0,
            FluidPreset::Over => 2.0,
        };
        for stage in &mut self.stages {
            stage.r = 2.0 * zeta * (stage.l / stage.c).sqrt();
        }
        self.refresh(DEFAULT_TS, true);
    }

    pub fn reset(&mut self) {
        let ss = self.state_space();
        self.sim.reset(ss.n());
    }

    pub fn model_key(&self, ts: f64) -> u64 {
        let mut h = key_start(match self.kind {
            FluidKind::Pneumatic => "neumatico-v1",
            FluidKind::Hydraulic => "hidraulico-v1",
        });
        key_usize(&mut h, self.stages.len());
        for stage in &self.stages {
            key_f64(&mut h, stage.r);
            key_f64(&mut h, stage.l);
            key_f64(&mut h, stage.c);
        }
        key_bool(&mut h, self.load_enabled);
        key_f64(&mut h, self.r_load);
        if let Some(nozzle) = &self.nozzle {
            key_f64(&mut h, nozzle.r_fixed);
            key_f64(&mut h, nozzle.r_nozzle);
            key_f64(&mut h, nozzle.capacitance);
        }
        if let Some(bellows) = &self.bellows {
            key_f64(&mut h, bellows.area);
            key_f64(&mut h, bellows.stiffness);
            key_f64(&mut h, bellows.damping);
            key_f64(&mut h, bellows.mass);
        }
        key_drive(&mut h, &self.drive);
        key_f64(&mut h, ts);
        key_finish(h)
    }

    pub fn refresh(&mut self, ts: f64, reset_sim: bool) {
        let key = self.model_key(ts);
        let changed = self.model.key != key;
        if changed || reset_sim {
            let ss = self.state_space();
            let n = ss.n();
            self.model.update_if_needed(key, ts, ss);
            if reset_sim || changed {
                self.sim.reset(n);
            }
        }
    }

    pub fn state_space(&self) -> StateSpace {
        let m = self.stages.len();
        let n = self.order();
        let mut a = Mat::zeros(n, n);
        let mut b = vec![0.0; n];
        let mut c = vec![0.0; n];
        let nozzle_idx = self.nozzle_index();
        let bellows_x = self.bellows_index();
        let bellows_v = bellows_x.map(|i| i + 1);

        for k in 0..m {
            let cap = &self.stages[k];
            a.set(k, m + k, 1.0 / cap.c);
            if k + 1 < m {
                a.set(k, m + k + 1, -1.0 / cap.c);
            } else {
                if self.load_enabled && self.r_load > 1e-9 {
                    a.set(k, k, -1.0 / (self.r_load * cap.c));
                }
                // El fuelle consume caudal A·v en el nodo de salida.
                if let (Some(v), Some(bellows)) = (bellows_v, &self.bellows) {
                    a.add_assign_at(k, v, -bellows.area / cap.c);
                }
            }
        }

        // q_1: (p_entrada − p_1 − R_1·q_1)/L_1.
        let l0 = self.stages[0].l;
        let r0 = self.stages[0].r;
        a.set(m, 0, -1.0 / l0);
        a.set(m, m, -r0 / l0);
        if let Some(np) = nozzle_idx {
            // La tobera entrega p_n en Pa al primer nodo.
            a.set(m, np, 1.0 / l0);
        } else {
            // p_s entra directamente, expresada en bar.
            b[m] = BAR / l0;
        }

        for k in 1..m {
            let lk = self.stages[k].l;
            let rk = self.stages[k].r;
            a.set(m + k, k - 1, 1.0 / lk);
            a.set(m + k, k, -1.0 / lk);
            a.set(m + k, m + k, -rk / lk);
        }

        // Tobera-aleta: primer orden con ganancia R_n/(R_f+R_n).
        if let (Some(np), Some(nozzle)) = (nozzle_idx, &self.nozzle) {
            let cap = nozzle.capacitance.max(1e-15);
            let rf = nozzle.r_fixed.max(1e-9);
            let rn = nozzle.r_nozzle.max(1e-9);
            a.set(np, np, -(1.0 / rf + 1.0 / rn) / cap);
            b[np] = BAR / (rf * cap);
        }

        // Fuelle: masa, muelle y amortiguamiento acoplados a p_c.
        if let (Some(x), Some(v), Some(bellows)) = (bellows_x, bellows_v, &self.bellows) {
            let mass = bellows.mass.max(1e-9);
            a.set(x, v, 1.0);
            a.set(v, m - 1, bellows.area / mass);
            a.set(v, x, -bellows.stiffness / mass);
            a.set(v, v, -bellows.damping / mass);
        }

        // Salida: presión del último nodo en bar.
        c[m - 1] = 1.0 / BAR;
        StateSpace::new(a, b, c, 0.0)
    }

    pub fn output(&self) -> f64 {
        self.sim
            .x
            .get(self.stages.len() - 1)
            .copied()
            .unwrap_or(0.0)
            / BAR
    }

    pub fn flow(&self) -> f64 {
        let q = self
            .sim
            .x
            .get(2 * self.stages.len() - 1)
            .copied()
            .unwrap_or(0.0);
        // El régimen permanente sin carga deja un caudal residual de redondeo;
        // se muestra como cero para no ensuciar la telemetría.
        if q.abs() < 1.0e-12 {
            0.0
        } else {
            q * M3S_TO_LMIN
        }
    }

    pub fn aux(&self) -> f64 {
        self.flow()
    }

    pub fn node_pressures(&self) -> Vec<f64> {
        let m = self.stages.len();
        self.sim.x.iter().take(m).map(|p| p / BAR).collect()
    }

    pub fn stage_flows(&self) -> Vec<f64> {
        let m = self.stages.len();
        self.sim
            .x
            .iter()
            .skip(m)
            .take(m)
            .map(|q| q * M3S_TO_LMIN)
            .collect()
    }

    pub fn advance(&mut self, h: f64) {
        let scale = if self.sim.control.is_closed_loop() {
            self.model.analysis.metrics.dc_gain.unwrap_or(1.0)
        } else {
            1.0
        };
        let sample = self
            .sim
            .integrate(&self.model.analysis.ss, &self.drive, h, scale);
        if sample {
            let y = self.output();
            let aux = self.aux();
            self.sim.push_sample(y, aux);
        }
    }

    pub fn state_labels(&self) -> Vec<String> {
        let m = self.stages.len();
        let mut labels = Vec::with_capacity(self.order());
        for k in 0..m {
            labels.push(format!("p{}", subscript(k + 1)));
        }
        for k in 0..m {
            labels.push(format!("q{}", subscript(k + 1)));
        }
        if self.nozzle.is_some() {
            labels.push("p_n".to_string());
        }
        if self.bellows.is_some() {
            labels.push("x_b".to_string());
            labels.push("v_b".to_string());
        }
        labels
    }

    /// Presión de la cámara de la tobera-aleta en bar.
    pub fn nozzle_pressure(&self) -> Option<f64> {
        self.nozzle_index()
            .and_then(|i| self.sim.x.get(i))
            .map(|p| p / BAR)
    }

    /// Desplazamiento del fuelle en milímetros.
    pub fn bellows_displacement_mm(&self) -> Option<f64> {
        self.bellows_index()
            .and_then(|i| self.sim.x.get(i))
            .map(|x| x * 1000.0)
    }

    /// Velocidad del fuelle en mm/s.
    pub fn bellows_velocity_mm_s(&self) -> Option<f64> {
        self.bellows_index()
            .and_then(|i| self.sim.x.get(i + 1))
            .map(|v| v * 1000.0)
    }

    /// Frecuencia natural del polo dominante (o de la primera etapa si aún no
    /// hay análisis disponible).
    pub fn natural_frequency(&self) -> f64 {
        self.model.analysis.metrics.natural_freq.unwrap_or_else(|| {
            let stage = &self.stages[0];
            (1.0 / (stage.l * stage.c)).sqrt()
        })
    }

    /// Amortiguamiento del polo dominante.
    pub fn damping_ratio(&self) -> f64 {
        self.model.analysis.metrics.damping.unwrap_or_else(|| {
            let stage = &self.stages[0];
            stage.r / 2.0 * (stage.c / stage.l).sqrt()
        })
    }

    pub fn description(&self) -> String {
        let mut extra = Vec::new();
        if self.nozzle.is_some() {
            extra.push("tobera-aleta");
        }
        if self.bellows.is_some() {
            extra.push("fuelle");
        }
        let suffix = if extra.is_empty() {
            String::new()
        } else {
            format!(" · {}", extra.join(" + "))
        };
        format!(
            "{} · {} etapa{} R–L–C · salida p{}{}",
            self.kind.medium(),
            self.stages.len(),
            if self.stages.len() == 1 { "" } else { "s" },
            subscript(self.stages.len()),
            suffix
        )
    }

    pub fn fmt_r(&self, i: usize) -> String {
        fmt_num(self.stages[i].r_display())
    }

    pub fn fmt_l(&self, i: usize) -> String {
        fmt_num(self.stages[i].l_display())
    }

    pub fn fmt_c(&self, i: usize) -> String {
        fmt_num(self.stages[i].c_display())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidPreset {
    Under,
    Critical,
    Over,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(system: &mut FluidSystem, seconds: f64) {
        let h = 0.0005;
        for _ in 0..(seconds / h).round() as usize {
            system.advance(h);
        }
    }

    #[test]
    fn pneumatic_base_is_second_order_and_stable() {
        let system = FluidSystem::new(FluidKind::Pneumatic);
        assert_eq!(system.order(), 2);
        assert_eq!(system.model.analysis.order(), 2);
        assert!(system.model.analysis.metrics.stable);
        assert!((system.model.analysis.metrics.dc_gain.unwrap() - 1.0).abs() < 1e-6);
        assert!(system.damping_ratio() > 0.1);
    }

    #[test]
    fn hydraulic_base_is_second_order_and_stable() {
        let system = FluidSystem::new(FluidKind::Hydraulic);
        assert_eq!(system.order(), 2);
        assert_eq!(system.model.analysis.order(), 2);
        assert!(system.model.analysis.metrics.stable);
        assert!((system.model.analysis.metrics.dc_gain.unwrap() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn pressure_step_reaches_supply_pressure() {
        let mut system = FluidSystem::new(FluidKind::Pneumatic);
        settle(&mut system, 2.0);
        let expected = system.drive.amplitude;
        assert!(
            (system.output() - expected).abs() < expected.abs() * 0.01,
            "p_c={} esperado={}",
            system.output(),
            expected
        );
    }

    #[test]
    fn adding_stage_grows_order_to_four() {
        let mut system = FluidSystem::new(FluidKind::Hydraulic);
        assert!(system.add_stage());
        assert_eq!(system.order(), 4);
        assert_eq!(system.model.analysis.order(), 4);
        assert_eq!(system.model.analysis.poles.len(), 4);
        assert!(system.model.analysis.metrics.stable);
    }

    #[test]
    fn load_reduces_dc_gain() {
        let mut system = FluidSystem::new(FluidKind::Pneumatic);
        system.load_enabled = true;
        system.r_load = 5.2e5; // misma resistencia que la etapa
        system.refresh(DEFAULT_TS, true);
        let gain = system.model.analysis.metrics.dc_gain.unwrap();
        assert!((gain - 0.5).abs() < 1e-6, "ganancia={gain}");
    }

    #[test]
    fn nozzle_flapper_adds_first_order_gain() {
        let mut system = FluidSystem::new(FluidKind::Pneumatic);
        assert!(system.add_nozzle_flapper());
        assert_eq!(system.order(), 3);
        assert_eq!(system.model.analysis.order(), 3);
        assert!(system.model.analysis.metrics.stable);
        let expected = system.nozzle.as_ref().unwrap().gain();
        let gain = system.model.analysis.metrics.dc_gain.unwrap();
        assert!(
            (gain - expected).abs() < 1e-6,
            "ganancia={gain} esperada={expected}"
        );
        let labels = system.state_labels();
        assert_eq!(labels.len(), 3);
        assert_eq!(labels[2], "p_n");
    }

    #[test]
    fn bellows_adds_two_states_and_keeps_unity_dc_gain() {
        let mut system = FluidSystem::new(FluidKind::Pneumatic);
        assert!(system.add_bellows());
        assert_eq!(system.order(), 4);
        assert_eq!(system.model.analysis.order(), 4);
        assert!(system.model.analysis.metrics.stable);
        assert!((system.model.analysis.metrics.dc_gain.unwrap() - 1.0).abs() < 1e-6);
        assert_eq!(system.state_labels().len(), 4);
    }

    #[test]
    fn pneumatic_accessories_can_be_combined() {
        let mut system = FluidSystem::new(FluidKind::Pneumatic);
        assert!(system.add_nozzle_flapper());
        assert!(system.add_bellows());
        assert_eq!(system.order(), 5);
        assert_eq!(system.model.analysis.order(), 5);
        assert!(system.model.analysis.metrics.stable);
        assert!(system.remove_nozzle_flapper());
        assert_eq!(system.order(), 4);
        assert!(system.remove_bellows());
        assert_eq!(system.order(), 2);
        assert!(system.add_bellows());
        assert!(!system.add_bellows());
        assert!(system.add_nozzle_flapper());
        assert!(!system.add_nozzle_flapper());
    }

    #[test]
    fn accessories_are_rejected_for_hydraulic_systems() {
        let mut system = FluidSystem::new(FluidKind::Hydraulic);
        assert!(!system.add_nozzle_flapper());
        assert!(!system.add_bellows());
        assert_eq!(system.order(), 2);
    }

    #[test]
    fn bellows_responds_to_pressure_step() {
        let mut system = FluidSystem::new(FluidKind::Pneumatic);
        system.add_bellows();
        settle(&mut system, 2.0);
        let displacement = system.bellows_displacement_mm().unwrap();
        let expected = system.drive.amplitude * 1.0e5 * system.bellows.as_ref().unwrap().area
            / system.bellows.as_ref().unwrap().stiffness
            * 1000.0;
        assert!(
            (displacement - expected).abs() < expected.abs() * 0.02,
            "x={displacement} mm esperado={expected} mm"
        );
    }
}
