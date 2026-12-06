//! Control realimentado: PID con filtro derivativo y compensadores de
//! adelanto/atraso.
//!
//! El controlador se ejecuta a la misma frecuencia que la planta (6 kHz) y se
//! integra junto con ella. Para el análisis se construye su función de
//! transferencia continua y se calcula el lazo cerrado
//!
//! ```text
//! T(s) = C(s)·P(s) / (1 + C(s)·P(s))
//! ```
//!
//! La referencia de la simulación se expresa en unidades de salida: el valor de
//! la excitación se multiplica por la ganancia DC de la planta. Así un escalón
//! de 12 N en masa–resorte pide la misma posición final que tendría el sistema
//! en lazo abierto, pero el PID puede modificar el transitorio.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::analysis::{bode_data, stability_margins, Analysis, BodePoint};
use crate::math::{Poly, TransferFunction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlMode {
    Off,
    Pid,
    LeadLag,
}

impl ControlMode {
    pub const ALL: [Self; 3] = [Self::Off, Self::Pid, Self::LeadLag];

    pub fn label(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Off => "Lazo abierto",
            Self::Pid => "PID",
            Self::LeadLag => "Adelanto/Atraso",
        })
    }

    pub fn short(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Off => "ABIERTO",
            Self::Pid => "PID",
            Self::LeadLag => "LEAD/LAG",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompensatorKind {
    Lead,
    Lag,
}

impl CompensatorKind {
    pub const ALL: [Self; 2] = [Self::Lead, Self::Lag];

    pub fn label(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Lead => "Adelanto",
            Self::Lag => "Atraso",
        })
    }
}

#[derive(Clone, Debug)]
pub struct ControlConfig {
    pub mode: ControlMode,
    /// Ganancia proporcional.
    pub kp: f64,
    /// Ganancia integral (acción por segundo).
    pub ki: f64,
    /// Ganancia derivativa.
    pub kd: f64,
    /// Constante del filtro de la derivada.
    pub tau_d: f64,
    pub kind: CompensatorKind,
    pub comp_gain: f64,
    /// Cero del compensador [rad/s].
    pub comp_zero: f64,
    /// Polo del compensador [rad/s].
    pub comp_pole: f64,
    pub saturation: bool,
    pub u_min: f64,
    pub u_max: f64,
    pub anti_windup: bool,
}

impl Default for ControlConfig {
    fn default() -> Self {
        Self {
            mode: ControlMode::Off,
            kp: 1.0,
            ki: 0.4,
            kd: 0.03,
            tau_d: 0.02,
            kind: CompensatorKind::Lead,
            comp_gain: 1.0,
            comp_zero: 2.0,
            comp_pole: 20.0,
            saturation: false,
            u_min: -100.0,
            u_max: 100.0,
            anti_windup: true,
        }
    }
}

impl ControlConfig {
    pub fn is_closed_loop(&self) -> bool {
        self.mode != ControlMode::Off
    }

    pub fn derivative_time_constant(&self) -> f64 {
        self.tau_d.max(1e-4)
    }

    pub fn compensator_pole(&self) -> f64 {
        self.comp_pole.max(1e-4)
    }

    /// Función de transferencia del controlador, si está activo.
    pub fn controller_tf(&self) -> Option<TransferFunction> {
        match self.mode {
            ControlMode::Off => None,
            ControlMode::Pid => {
                let tau = self.derivative_time_constant();
                Some(TransferFunction {
                    // C(s) = Kp + Ki/s + Kd·s/(τs+1)
                    num: Poly::new(vec![
                        self.ki,
                        self.kp + self.ki * tau,
                        self.kp * tau + self.kd,
                    ]),
                    den: Poly::new(vec![0.0, 1.0, tau]),
                })
            }
            ControlMode::LeadLag => {
                let p = self.compensator_pole();
                Some(TransferFunction {
                    // C(s) = K·(s+z)/(s+p)
                    num: Poly::new(vec![self.comp_gain * self.comp_zero, self.comp_gain]),
                    den: Poly::new(vec![p, 1.0]),
                })
            }
        }
    }

    /// Lazo abierto L(s) = C(s)·P(s).
    pub fn loop_tf(&self, plant: &TransferFunction) -> Option<TransferFunction> {
        let controller = self.controller_tf()?;
        Some(
            TransferFunction {
                num: controller.num.mul(&plant.num),
                den: controller.den.mul(&plant.den),
            }
            .normalized(),
        )
    }

    /// Lazo cerrado con realimentación unitaria T(s) = L/(1+L).
    pub fn closed_loop_tf(&self, plant: &TransferFunction) -> Option<TransferFunction> {
        let loop_tf = self.loop_tf(plant)?;
        let num = loop_tf.num.clone();
        let den = loop_tf.den.add(&loop_tf.num);
        if den.is_zero() {
            return None;
        }
        Some(TransferFunction { num, den }.normalized())
    }

    /// Actualiza el controlador un paso de simulación.
    ///
    /// El PID usa integración condicional para evitar windup y un filtro
    /// exponencial exacto para la derivada. El compensador se discretiza con
    /// retenedor de orden cero, de modo que es estable incluso con polos
    /// rápidos.
    pub fn evaluate(
        &self,
        state: &mut ControllerState,
        reference: f64,
        output: f64,
        h: f64,
    ) -> ControlOutput {
        if self.mode == ControlMode::Off {
            if state.mode.is_some() {
                state.reset();
            }
            return ControlOutput {
                reference,
                effort: reference,
                error: 0.0,
                saturated: false,
            };
        }
        if state.mode != Some(self.mode) {
            // Cambiar de PID a adelanto/atraso (o volver al lazo abierto) no
            // debe conservar la integral ni el filtro del modo anterior.
            state.reset();
            state.mode = Some(self.mode);
        }
        let error = reference - output;
        if !state.initialized {
            state.integral = 0.0;
            // Arrancar el filtro en el error actual evita el golpe derivativo
            // que aparecería al pasar de cero a un escalón.
            state.derivative = error;
            state.comp_state = 0.0;
            state.initialized = true;
        }

        let (mut effort, saturated) = match self.mode {
            ControlMode::Pid => {
                let tau = self.derivative_time_constant();
                let derivative = if self.kd.abs() > 1e-15 {
                    self.kd / tau * (error - state.derivative)
                } else {
                    0.0
                };
                let candidate_integral = state.integral + h * error;
                let unsaturated = self.kp * error + self.ki * candidate_integral + derivative;

                let (clipped, saturated) = self.clip(unsaturated);
                let blocked = saturated
                    && ((unsaturated > self.u_max && error > 0.0)
                        || (unsaturated < self.u_min && error < 0.0));
                if !self.anti_windup || !blocked {
                    state.integral = candidate_integral;
                }

                let alpha = (-h / tau).exp();
                state.derivative = error + (state.derivative - error) * alpha;
                (clipped, saturated)
            }
            ControlMode::LeadLag => {
                let p = self.compensator_pole();
                let alpha = (-p * h).exp();
                let unsaturated = self.comp_gain * error
                    + self.comp_gain * (self.comp_zero - p) * state.comp_state;
                let (clipped, saturated) = self.clip(unsaturated);
                // x[k+1] = e^{−p·h}·x[k] + (1−e^{−p·h})/p · e[k]
                state.comp_state = state.comp_state * alpha + error * (1.0 - alpha) / p;
                (clipped, saturated)
            }
            ControlMode::Off => unreachable!(),
        };

        if !effort.is_finite() {
            effort = 0.0;
        }
        state.last_output = effort;
        state.saturated = saturated;

        ControlOutput {
            reference,
            effort,
            error,
            saturated,
        }
    }

    fn clip(&self, value: f64) -> (f64, bool) {
        if !self.saturation {
            return (value, false);
        }
        let lo = self.u_min.min(self.u_max);
        let hi = self.u_min.max(self.u_max);
        if value > hi {
            (hi, true)
        } else if value < lo {
            (lo, true)
        } else {
            (value, false)
        }
    }

    pub fn key(&self, plant: &TransferFunction, ts: f64) -> u64 {
        let mut h = DefaultHasher::new();
        "control-v1".hash(&mut h);
        (self.mode as usize).hash(&mut h);
        for v in [
            self.kp,
            self.ki,
            self.kd,
            self.tau_d,
            self.comp_gain,
            self.comp_zero,
            self.comp_pole,
            self.u_min,
            self.u_max,
        ] {
            v.to_bits().hash(&mut h);
        }
        (self.kind as usize).hash(&mut h);
        self.saturation.hash(&mut h);
        self.anti_windup.hash(&mut h);
        for v in &plant.num.c {
            v.to_bits().hash(&mut h);
        }
        for v in &plant.den.c {
            v.to_bits().hash(&mut h);
        }
        ts.to_bits().hash(&mut h);
        h.finish()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ControllerState {
    pub integral: f64,
    pub derivative: f64,
    pub comp_state: f64,
    pub last_output: f64,
    pub saturated: bool,
    pub initialized: bool,
    /// Modo con el que se calculó el estado; permite reiniciarlo al cambiar.
    pub mode: Option<ControlMode>,
}

impl ControllerState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ControlOutput {
    pub reference: f64,
    pub effort: f64,
    pub error: f64,
    pub saturated: bool,
}

/// Análisis completo del lazo cerrado, cacheado por la interfaz.
#[derive(Clone, Debug)]
pub struct ClosedLoopAnalysis {
    pub controller_tf: TransferFunction,
    pub loop_tf: TransferFunction,
    pub closed_tf: TransferFunction,
    pub analysis: Analysis,
    pub loop_bode: Vec<BodePoint>,
    pub phase_margin_deg: Option<f64>,
    pub gain_margin_db: Option<f64>,
}

impl ClosedLoopAnalysis {
    pub fn build(plant: &TransferFunction, config: &ControlConfig, ts: f64) -> Option<Self> {
        let controller_tf = config.controller_tf()?;
        let loop_tf = config.loop_tf(plant)?;
        let closed_tf = config.closed_loop_tf(plant)?;
        let ss = closed_tf.to_state_space()?;
        let analysis = Analysis::new(ss, ts);
        let loop_bode = bode_data(&loop_tf);
        let (phase_margin_deg, gain_margin_db) = stability_margins(&loop_tf);
        Some(Self {
            controller_tf,
            loop_tf,
            closed_tf,
            analysis,
            loop_bode,
            phase_margin_deg,
            gain_margin_db,
        })
    }

    pub fn order(&self) -> usize {
        self.analysis.order()
    }

    pub fn stable(&self) -> bool {
        self.analysis.metrics.stable
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Complex;

    fn rlc_plant() -> TransferFunction {
        // Planta de segundo orden típica: 1/(s² + 0.8s + 1).
        TransferFunction {
            num: Poly::new(vec![1.0]),
            den: Poly::new(vec![1.0, 0.8, 1.0]),
        }
    }

    fn first_order_plant() -> TransferFunction {
        TransferFunction {
            num: Poly::new(vec![1.0]),
            den: Poly::new(vec![1.0, 1.0]),
        }
    }

    #[test]
    fn pid_closed_loop_is_stable_and_tracks_reference() {
        let config = ControlConfig {
            mode: ControlMode::Pid,
            kp: 2.0,
            ki: 1.5,
            kd: 0.1,
            ..Default::default()
        };
        let plant = rlc_plant();
        let closed = ClosedLoopAnalysis::build(&plant, &config, 0.01).expect("lazo cerrado");
        assert!(closed.stable());
        assert_eq!(closed.order(), 4);
        let dc = closed.analysis.metrics.dc_gain.unwrap();
        assert!((dc - 1.0).abs() < 1e-6, "dc={dc}");
    }

    #[test]
    fn pid_time_simulation_rejects_step_error() {
        // Planta de primer orden con polos de lazo cerrado en −2 (críticos).
        let config = ControlConfig {
            mode: ControlMode::Pid,
            kp: 3.0,
            ki: 4.0,
            kd: 0.0,
            ..Default::default()
        };
        let plant = first_order_plant().to_state_space().unwrap();
        let mut state = ControllerState::default();
        let mut x = vec![0.0; plant.n()];
        let h = 1.0 / 6000.0;
        let mut u = 0.0;
        for k in 0..(4.0 / h) as usize {
            let t = k as f64 * h;
            let y = plant.output(&x);
            let action = config.evaluate(&mut state, 1.0, y, h);
            u = action.effort;
            crate::math::rk4_step(&plant, &mut x, t, h, |_| u);
        }
        let y = plant.output(&x);
        assert!((y - 1.0).abs() < 2e-3, "y={y}");
        assert!(u.is_finite());
    }

    #[test]
    fn lead_compensator_adds_phase() {
        let config = ControlConfig {
            mode: ControlMode::LeadLag,
            kind: CompensatorKind::Lead,
            comp_gain: 1.0,
            comp_zero: 2.0,
            comp_pole: 20.0,
            ..Default::default()
        };
        let tf = config.controller_tf().unwrap();
        let s = Complex::new(0.0, 6.0);
        let phase = tf.eval(s).arg().to_degrees();
        assert!(phase > 20.0, "fase={phase}");
    }

    #[test]
    fn changing_mode_resets_controller_memory() {
        let mut state = ControllerState::default();
        let pid = ControlConfig {
            mode: ControlMode::Pid,
            kp: 1.0,
            ki: 5.0,
            ..Default::default()
        };
        pid.evaluate(&mut state, 1.0, 0.0, 1.0 / 6000.0);
        assert!(state.initialized);
        assert!(state.integral > 0.0);
        assert_eq!(state.mode, Some(ControlMode::Pid));

        let lead = ControlConfig {
            mode: ControlMode::LeadLag,
            ..Default::default()
        };
        lead.evaluate(&mut state, 1.0, 0.0, 1.0 / 6000.0);
        assert_eq!(state.mode, Some(ControlMode::LeadLag));
        assert!(state.integral.abs() < 1e-12);
    }

    #[test]
    fn saturation_limits_pid_output() {
        let config = ControlConfig {
            mode: ControlMode::Pid,
            kp: 100.0,
            ki: 0.0,
            kd: 0.0,
            saturation: true,
            u_min: -1.0,
            u_max: 1.0,
            ..Default::default()
        };
        let mut state = ControllerState::default();
        let action = config.evaluate(&mut state, 10.0, 0.0, 1.0 / 6000.0);
        assert!((action.effort - 1.0).abs() < 1e-12);
        assert!(action.saturated);
    }
}
