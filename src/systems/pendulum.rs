//! Péndulo simple e invertido (carro–péndulo) con linealización por serie de
//! Taylor.
//!
//! La planta se integra de forma no lineal (RK4) con `sin`/`cos` exactos. En
//! paralelo se integra una réplica con `sin`/`cos` sustituidos por su serie de
//! Taylor truncada al orden seleccionado, para comparar en el osciloscopio. El
//! análisis (polos, Bode, control) usa siempre la linealización de primer orden
//! alrededor del equilibrio.
//!
//! Estados:
//! - Simple: `[θ, ω]` (ángulo y velocidad angular).
//! - Invertido: `[x, ẋ, θ, θ̇]` (posición y velocidad del carro, ángulo y
//!   velocidad angular del péndulo).

use std::f64::consts::PI;

use crate::analysis::Analysis;
use crate::math::{rk4_step_fn, Mat, StateSpace};
use crate::systems::{
    key_drive, key_f64, key_finish, key_start, key_usize, CachedAnalysis, Drive, SimCore, Waveform,
    DEFAULT_TS,
};

/// Período de muestreo de la traza (240 Hz), coherente con `SimCore`.
const SAMPLE_PERIOD: f64 = 1.0 / 240.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendulumMode {
    Simple,
    Inverted,
}

impl PendulumMode {
    pub const ALL: [Self; 2] = [Self::Simple, Self::Inverted];

    pub fn label(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Simple => "Péndulo simple",
            Self::Inverted => "Péndulo invertido",
        })
    }
}

/// Grado del polinomio de Taylor que sustituye a `sin`/`cos`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaylorOrder {
    First,
    Third,
    Fifth,
    Seventh,
}

impl TaylorOrder {
    pub const ALL: [Self; 4] = [Self::First, Self::Third, Self::Fifth, Self::Seventh];

    pub fn degree(self) -> usize {
        match self {
            Self::First => 1,
            Self::Third => 3,
            Self::Fifth => 5,
            Self::Seventh => 7,
        }
    }

    /// Etiqueta corta: muestra hasta qué potencia de θ se trunca la serie.
    pub fn label(self) -> &'static str {
        match self {
            Self::First => "θ",
            Self::Third => "θ − θ³/6",
            Self::Fifth => "θ − θ³/6 + θ⁵/120",
            Self::Seventh => "θ − θ³/6 + θ⁵/120 − θ⁷/5040",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perturbation {
    None,
    Impulse,
    Step,
    Sine,
}

impl Perturbation {
    pub const ALL: [Self; 4] = [Self::None, Self::Impulse, Self::Step, Self::Sine];

    pub fn label(self) -> &'static str {
        crate::i18n::t(match self {
            Self::None => "Sin perturbación",
            Self::Impulse => "Impulso",
            Self::Step => "Escalón",
            Self::Sine => "Senoidal",
        })
    }
}

#[derive(Clone, Debug)]
pub struct PendulumSystem {
    pub mode: PendulumMode,
    pub taylor_order: TaylorOrder,
    pub perturbation: Perturbation,
    pub perturbation_amplitude: f64,
    pub perturbation_frequency: f64,
    // Péndulo simple.
    pub mass: f64,
    pub length: f64,
    pub gravity: f64,
    pub damping: f64,
    // Carro–péndulo invertido.
    pub cart_mass: f64,
    pub pole_mass: f64,
    pub pole_length: f64,
    pub cart_friction: f64,
    pub pole_friction: f64,
    pub drive: Drive,
    pub sim: SimCore,
    /// Estado de la réplica con Taylor truncado (misma entrada de control).
    taylor_x: Vec<f64>,
    impulse_pending: bool,
    pub model: CachedAnalysis,
}

impl PendulumSystem {
    pub fn new() -> Self {
        let mut system = Self {
            mode: PendulumMode::Simple,
            taylor_order: TaylorOrder::Third,
            perturbation: Perturbation::None,
            perturbation_amplitude: 2.0,
            perturbation_frequency: 0.5,
            mass: 1.0,
            length: 1.0,
            gravity: 9.81,
            damping: 0.2,
            cart_mass: 1.0,
            pole_mass: 0.1,
            pole_length: 0.5,
            cart_friction: 0.1,
            pole_friction: 0.05,
            drive: Drive::new(Waveform::Step, 0.15, 0.4),
            sim: SimCore::new(2),
            taylor_x: vec![0.0; 2],
            impulse_pending: false,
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

    pub fn state_len(&self) -> usize {
        match self.mode {
            PendulumMode::Simple => 2,
            PendulumMode::Inverted => 4,
        }
    }

    pub fn order(&self) -> usize {
        self.state_len()
    }

    pub fn set_mode(&mut self, mode: PendulumMode) {
        if self.mode == mode {
            return;
        }
        self.mode = mode;
        self.reset();
        self.refresh(DEFAULT_TS, true);
    }

    pub fn set_taylor_order(&mut self, order: TaylorOrder) {
        self.taylor_order = order;
        self.reset();
    }

    pub fn set_perturbation(&mut self, perturbation: Perturbation) {
        self.perturbation = perturbation;
        self.reset();
    }

    /// Re-arma el impulso (botón «Perturbar») para aplicarlo en el siguiente paso.
    pub fn trigger_perturbation(&mut self) {
        if self.perturbation == Perturbation::Impulse {
            self.impulse_pending = true;
        }
    }

    pub fn reset(&mut self) {
        let n = self.state_len();
        self.sim.reset(n);
        self.taylor_x = vec![0.0; n];
        // Condición inicial: ligeramente desplazada del equilibrio para que el
        // transitorio (y el control) tengan algo que hacer.
        match self.mode {
            PendulumMode::Simple => {
                self.sim.x[0] = 0.4;
                self.taylor_x[0] = 0.4;
            }
            PendulumMode::Inverted => {
                self.sim.x[2] = 0.15;
                self.taylor_x[2] = 0.15;
            }
        }
        self.impulse_pending = self.perturbation == Perturbation::Impulse;
    }

    pub fn model_key(&self, ts: f64) -> u64 {
        let mut h = key_start("pendulo-v1");
        key_usize(&mut h, self.mode as usize);
        key_usize(&mut h, self.taylor_order as usize);
        key_usize(&mut h, self.perturbation as usize);
        key_f64(&mut h, self.perturbation_amplitude);
        key_f64(&mut h, self.perturbation_frequency);
        key_f64(&mut h, self.mass);
        key_f64(&mut h, self.length);
        key_f64(&mut h, self.gravity);
        key_f64(&mut h, self.damping);
        key_f64(&mut h, self.cart_mass);
        key_f64(&mut h, self.pole_mass);
        key_f64(&mut h, self.pole_length);
        key_f64(&mut h, self.cart_friction);
        key_f64(&mut h, self.pole_friction);
        key_drive(&mut h, &self.drive);
        key_f64(&mut h, ts);
        key_finish(h)
    }

    pub fn refresh(&mut self, ts: f64, reset_sim: bool) {
        let key = self.model_key(ts);
        let changed = self.model.key != key;
        if changed || reset_sim {
            let ss = self.state_space();
            self.model.update_if_needed(key, ts, ss);
            if reset_sim || changed {
                self.reset();
            }
        }
    }

    /// Linealización de primer orden alrededor del equilibrio (θ = 0).
    pub fn state_space(&self) -> StateSpace {
        match self.mode {
            PendulumMode::Simple => {
                let m = self.mass.max(1e-9);
                let l = self.length.max(1e-9);
                let inertia = m * l * l;
                let mut a = Mat::zeros(2, 2);
                a.set(0, 1, 1.0);
                a.set(1, 0, -self.gravity / l);
                a.set(1, 1, -self.damping / inertia);
                let b = vec![0.0, 1.0 / inertia];
                let c = vec![1.0, 0.0];
                StateSpace::new(a, b, c, 0.0)
            }
            PendulumMode::Inverted => {
                let m = self.pole_mass.max(1e-9);
                let l = self.pole_length.max(1e-9);
                let big_m = self.cart_mass.max(1e-9);
                let bx = self.cart_friction;
                let bt = self.pole_friction;
                let i_cm = m * l * l / 3.0;
                let d = i_cm + m * l * l;
                let a_tot = big_m + m;
                let b0 = m * l;
                let den = (a_tot * d - b0 * b0).max(1e-12);

                let mut a = Mat::zeros(4, 4);
                a.set(0, 1, 1.0);
                a.set(1, 1, -d * bx / den);
                a.set(1, 2, -b0 * m * self.gravity * l / den);
                a.set(1, 3, b0 * bt / den);
                a.set(2, 3, 1.0);
                a.set(3, 1, b0 * bx / den);
                a.set(3, 2, a_tot * m * self.gravity * l / den);
                a.set(3, 3, -a_tot * bt / den);

                let mut b = vec![0.0; 4];
                b[1] = d / den;
                b[3] = -b0 / den;
                let c = vec![0.0, 0.0, 1.0, 0.0];
                StateSpace::new(a, b, c, 0.0)
            }
        }
    }

    fn sin_taylor(&self, x: f64) -> f64 {
        let x2 = x * x;
        let x3 = x2 * x;
        let x5 = x3 * x2;
        let x7 = x5 * x2;
        match self.taylor_order {
            TaylorOrder::First => x,
            TaylorOrder::Third => x - x3 / 6.0,
            TaylorOrder::Fifth => x - x3 / 6.0 + x5 / 120.0,
            TaylorOrder::Seventh => x - x3 / 6.0 + x5 / 120.0 - x7 / 5040.0,
        }
    }

    fn cos_taylor(&self, x: f64) -> f64 {
        let x2 = x * x;
        let x4 = x2 * x2;
        let x6 = x4 * x2;
        match self.taylor_order {
            TaylorOrder::First => 1.0,
            TaylorOrder::Third => 1.0 - x2 / 2.0,
            TaylorOrder::Fifth => 1.0 - x2 / 2.0 + x4 / 24.0,
            TaylorOrder::Seventh => 1.0 - x2 / 2.0 + x4 / 24.0 - x6 / 720.0,
        }
    }

    /// Derivada del estado `x` con entrada `u` (par o fuerza). Si `taylor` es
    /// `true`, sustituye `sin`/`cos` por su serie truncada.
    fn derivatives(&self, x: &[f64], u: f64, taylor: bool) -> Vec<f64> {
        match self.mode {
            PendulumMode::Simple => {
                let th = x[0];
                let w = x[1];
                let sinth = if taylor {
                    self.sin_taylor(th)
                } else {
                    th.sin()
                };
                let m = self.mass.max(1e-9);
                let l = self.length.max(1e-9);
                let inertia = m * l * l;
                let th_dot = w;
                let w_dot =
                    -(self.gravity / l) * sinth - (self.damping / inertia) * w + u / inertia;
                vec![th_dot, w_dot]
            }
            PendulumMode::Inverted => {
                let xd = x[1];
                let th = x[2];
                let w = x[3];
                let sinth = if taylor {
                    self.sin_taylor(th)
                } else {
                    th.sin()
                };
                let costh = if taylor {
                    self.cos_taylor(th)
                } else {
                    th.cos()
                };
                let m = self.pole_mass.max(1e-9);
                let l = self.pole_length.max(1e-9);
                let big_m = self.cart_mass.max(1e-9);
                let bx = self.cart_friction;
                let bt = self.pole_friction;
                let i_cm = m * l * l / 3.0;
                let d = i_cm + m * l * l;
                let a_tot = big_m + m;
                let b = m * l * costh;
                let c = m * l * sinth * w * w;
                let den = (a_tot * d - b * b).max(1e-12);
                let fx = u - bx * xd + c;
                let ft = m * self.gravity * l * sinth - bt * w;
                let xdd = (d * fx - b * ft) / den;
                let wdd = (a_tot * ft - b * fx) / den;
                vec![xd, xdd, w, wdd]
            }
        }
    }

    /// Perturbación aditiva (escalón o senoidal) sobre la entrada.
    fn disturbance(&self, t: f64) -> f64 {
        match self.perturbation {
            Perturbation::None => 0.0,
            Perturbation::Impulse => 0.0, // se aplica como golpe de velocidad
            Perturbation::Step => self.perturbation_amplitude,
            Perturbation::Sine => {
                self.perturbation_amplitude * (2.0 * PI * self.perturbation_frequency * t).sin()
            }
        }
    }

    pub fn output(&self) -> f64 {
        match self.mode {
            PendulumMode::Simple => self.sim.x.first().copied().unwrap_or(0.0),
            PendulumMode::Inverted => self.sim.x.get(2).copied().unwrap_or(0.0),
        }
    }

    pub fn aux(&self) -> f64 {
        match self.mode {
            PendulumMode::Simple => self.taylor_x.first().copied().unwrap_or(0.0),
            PendulumMode::Inverted => self.taylor_x.get(2).copied().unwrap_or(0.0),
        }
    }

    pub fn angle(&self) -> f64 {
        self.output()
    }

    pub fn omega(&self) -> f64 {
        match self.mode {
            PendulumMode::Simple => self.sim.x.get(1).copied().unwrap_or(0.0),
            PendulumMode::Inverted => self.sim.x.get(3).copied().unwrap_or(0.0),
        }
    }

    pub fn cart_position(&self) -> f64 {
        match self.mode {
            PendulumMode::Simple => 0.0,
            PendulumMode::Inverted => self.sim.x.first().copied().unwrap_or(0.0),
        }
    }

    pub fn cart_velocity(&self) -> f64 {
        match self.mode {
            PendulumMode::Simple => 0.0,
            PendulumMode::Inverted => self.sim.x.get(1).copied().unwrap_or(0.0),
        }
    }

    pub fn advance(&mut self, h: f64) {
        // Golpe de velocidad del impulso (una sola vez por armado).
        if self.impulse_pending {
            self.impulse_pending = false;
            match self.mode {
                PendulumMode::Simple => self.sim.x[1] += self.perturbation_amplitude,
                PendulumMode::Inverted => self.sim.x[1] += self.perturbation_amplitude,
            }
        }

        let raw_reference = self.drive.value(self.sim.time);
        // La referencia es el ángulo deseado (unidades de salida), sin escalado
        // por ganancia DC: el péndulo no tiene ganancia DC finita.
        let reference = raw_reference;
        let output = self.output();
        let action = self
            .sim
            .control
            .evaluate(&mut self.sim.controller, reference, output, h);
        self.sim.last_control = action;
        let effort = if action.effort.is_finite() {
            action.effort
        } else {
            0.0
        };
        let u = effort + self.disturbance(self.sim.time);

        let t = self.sim.time;
        let mut x = std::mem::take(&mut self.sim.x);
        let mut tx = std::mem::take(&mut self.taylor_x);
        rk4_step_fn(&mut x, t, h, |xx, _tt| self.derivatives(xx, u, false));
        rk4_step_fn(&mut tx, t, h, |xx, _tt| self.derivatives(xx, u, true));
        self.sim.x = x;
        self.taylor_x = tx;

        self.sim.time += h;
        self.sim.steps += 1;
        self.sim.sample_acc += h;
        if self.sim.sample_acc >= SAMPLE_PERIOD {
            self.sim.sample_acc %= SAMPLE_PERIOD;
            let y = self.output();
            let aux = self.aux();
            self.sim.push_sample(y, aux);
        }
    }

    pub fn state_labels(&self) -> Vec<String> {
        match self.mode {
            PendulumMode::Simple => vec!["θ".to_string(), "ω".to_string()],
            PendulumMode::Inverted => vec![
                "x".to_string(),
                "ẋ".to_string(),
                "θ".to_string(),
                "θ̇".to_string(),
            ],
        }
    }

    pub fn description(&self) -> String {
        match self.mode {
            PendulumMode::Simple => format!(
                "péndulo simple · L = {:.2} m · Taylor orden {}",
                self.length,
                self.taylor_order.degree()
            ),
            PendulumMode::Inverted => format!(
                "carro–péndulo · m = {:.2} kg · Taylor orden {}",
                self.pole_mass,
                self.taylor_order.degree()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(system: &mut PendulumSystem, seconds: f64) {
        let h = 1.0 / 6000.0;
        for _ in 0..(seconds / h).round() as usize {
            system.advance(h);
        }
    }

    #[test]
    fn simple_pendulum_linearization_has_expected_poles() {
        // Sin amortiguamiento: polos en ±j·√(g/l).
        let mut p = PendulumSystem::new();
        p.damping = 0.0;
        p.refresh(DEFAULT_TS, false);
        let poles = p.model.analysis.poles.clone();
        assert_eq!(poles.len(), 2);
        let wn = (p.gravity / p.length).sqrt();
        // Los polos deben ser imaginarios puros ±j·wn (marginal).
        assert!(poles
            .iter()
            .any(|z| z.re.abs() < 1e-6 && (z.im.abs() - wn).abs() < 1e-3));
    }

    #[test]
    fn inverted_pendulum_is_unstable_in_open_loop() {
        let mut p = PendulumSystem::new();
        p.set_mode(PendulumMode::Inverted);
        assert_eq!(p.order(), 4);
        assert!(!p.model.analysis.metrics.stable);
    }

    #[test]
    fn simple_pendulum_swings_within_bounds() {
        let mut p = PendulumSystem::new();
        p.drive.amplitude = 0.5;
        p.refresh(DEFAULT_TS, true);
        settle(&mut p, 8.0);
        assert!(
            p.angle().abs() < 3.2,
            "ángulo fuera de rango: {}",
            p.angle()
        );
        assert!(p.sim.is_finite());
    }

    #[test]
    fn taylor_order_changes_aux_trace() {
        let mut p = PendulumSystem::new();
        p.set_taylor_order(TaylorOrder::First);
        settle(&mut p, 4.0);
        let first_last = p.aux();
        p.set_taylor_order(TaylorOrder::Seventh);
        settle(&mut p, 4.0);
        let seventh_last = p.aux();
        assert!((first_last - seventh_last).abs() > 1e-6);
    }

    #[test]
    fn impulse_perturbation_kicks_velocity() {
        let mut p = PendulumSystem::new();
        p.set_perturbation(Perturbation::Impulse);
        p.perturbation_amplitude = 5.0;
        let v_before = p.omega();
        p.advance(1.0 / 6000.0);
        let v_after = p.omega();
        assert!(v_after != v_before, "el impulso no modificó la velocidad");
    }
}
