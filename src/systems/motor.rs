//! Motor de corriente continua con armadura y mecánica.
//!
//! Modelo base (orden 2):
//!   L·di/dt = v_a − R·i − Ke·ω
//!   J·dω/dt = Kt·i − b·ω
//!
//! Con volante flexible acoplado (orden 5) se añaden los estados angulares y la
//! dinámica torsional del eje:
//!   Jm·dωm/dt = Kt·i − bm·ωm − ks(θm−θl) − cs(ωm−ωl)
//!   Jl·dωl/dt = ks(θm−θl) + cs(ωm−ωl) − bl·ωl

use std::f64::consts::PI;

use crate::analysis::Analysis;
use crate::math::{fmt_num, wrap_angle, Mat, StateSpace};
use crate::systems::{
    key_bool, key_drive, key_f64, key_finish, key_start, CachedAnalysis, Drive, SimCore, Waveform,
    DEFAULT_TS,
};

#[derive(Clone, Debug)]
pub struct FlexLoad {
    pub jl: f64,
    pub ks: f64,
    pub cs: f64,
    pub bl: f64,
}

#[derive(Clone, Debug)]
pub struct MotorSystem {
    pub r: f64,
    pub l: f64,
    pub ke: f64,
    pub kt: f64,
    pub j: f64,
    pub b: f64,
    pub load: Option<FlexLoad>,
    pub drive: Drive,
    pub sim: SimCore,
    pub model: CachedAnalysis,
}

impl MotorSystem {
    pub fn new() -> Self {
        let mut system = Self {
            r: 1.2,
            l: 0.15,
            ke: 0.18,
            kt: 0.18,
            j: 0.018,
            b: 0.003,
            load: None,
            drive: Drive::new(Waveform::Step, 12.0, 1.0),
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
        if self.load.is_some() {
            5
        } else {
            2
        }
    }

    pub fn attach_load(&mut self) -> bool {
        if self.load.is_some() {
            return false;
        }
        self.load = Some(FlexLoad {
            jl: 0.06,
            ks: 1.2,
            cs: 0.01,
            bl: 0.001,
        });
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn detach_load(&mut self) -> bool {
        if self.load.is_none() {
            return false;
        }
        self.load = None;
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn reset(&mut self) {
        let ss = self.state_space();
        self.sim.reset(ss.n());
    }

    pub fn model_key(&self, ts: f64) -> u64 {
        let mut h = key_start("motor-v1");
        for v in [self.r, self.l, self.ke, self.kt, self.j, self.b, ts] {
            key_f64(&mut h, v);
        }
        key_bool(&mut h, self.load.is_some());
        if let Some(load) = &self.load {
            for v in [load.jl, load.ks, load.cs, load.bl] {
                key_f64(&mut h, v);
            }
        }
        key_drive(&mut h, &self.drive);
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
        match &self.load {
            None => {
                let a = Mat::new(
                    vec![
                        -self.r / self.l,
                        -self.ke / self.l,
                        self.kt / self.j,
                        -self.b / self.j,
                    ],
                    2,
                    2,
                );
                StateSpace::new(a, vec![1.0 / self.l, 0.0], vec![0.0, 1.0], 0.0)
            }
            Some(load) => {
                let mut a = Mat::zeros(5, 5);
                let mut b = vec![0.0; 5];
                let mut c = vec![0.0; 5];

                // i
                a.set(0, 0, -self.r / self.l);
                a.set(0, 1, -self.ke / self.l);
                b[0] = 1.0 / self.l;
                // ω_m
                a.set(1, 0, self.kt / self.j);
                a.set(1, 1, -(self.b + load.cs) / self.j);
                a.set(1, 2, -load.ks / self.j);
                a.set(1, 3, load.cs / self.j);
                a.set(1, 4, load.ks / self.j);
                // θ_m
                a.set(2, 1, 1.0);
                // ω_l
                a.set(3, 1, load.cs / load.jl);
                a.set(3, 2, load.ks / load.jl);
                a.set(3, 3, -(load.bl + load.cs) / load.jl);
                a.set(3, 4, -load.ks / load.jl);
                // θ_l
                a.set(4, 3, 1.0);

                c[1] = 1.0; // velocidad del motor
                StateSpace::new(a, b, c, 0.0)
            }
        }
    }

    pub fn current(&self) -> f64 {
        self.sim.x.first().copied().unwrap_or(0.0)
    }

    pub fn speed(&self) -> f64 {
        self.sim.x.get(1).copied().unwrap_or(0.0)
    }

    pub fn load_speed(&self) -> f64 {
        if self.load.is_some() {
            self.sim.x.get(3).copied().unwrap_or(0.0)
        } else {
            0.0
        }
    }

    pub fn output(&self) -> f64 {
        self.speed()
    }

    pub fn aux(&self) -> f64 {
        self.current()
    }

    pub fn theta_motor(&self) -> f64 {
        if self.load.is_some() {
            self.sim.x.get(2).copied().unwrap_or(0.0)
        } else {
            self.sim.visual_angle
        }
    }

    pub fn theta_load(&self) -> f64 {
        if self.load.is_some() {
            self.sim.x.get(4).copied().unwrap_or(0.0)
        } else {
            self.sim.visual_angle
        }
    }

    pub fn advance(&mut self, h: f64) {
        let omega = self.speed();
        let scale = if self.sim.control.is_closed_loop() {
            self.model.analysis.metrics.dc_gain.unwrap_or(1.0)
        } else {
            1.0
        };
        let sample = self
            .sim
            .integrate(&self.model.analysis.ss, &self.drive, h, scale);
        if self.load.is_some() {
            self.sim.visual_angle = self.sim.x.get(2).copied().unwrap_or(0.0);
        } else {
            // El rotor real de un motor didáctico gira demasiado rápido para
            // dibujarlo a escala; se usa una velocidad visual reducida.
            self.sim.visual_angle = wrap_angle(self.sim.visual_angle + omega * h * 0.22);
        }
        if sample {
            let y = self.output();
            let aux = self.aux();
            self.sim.push_sample(y, aux);
        }
    }

    pub fn state_labels(&self) -> Vec<String> {
        match self.load {
            None => vec!["i_a".to_string(), "ω_m".to_string()],
            Some(_) => vec![
                "i_a".to_string(),
                "ω_m".to_string(),
                "θ_m".to_string(),
                "ω_c".to_string(),
                "θ_c".to_string(),
            ],
        }
    }

    pub fn rpm(&self) -> f64 {
        self.speed() * 60.0 / (2.0 * PI)
    }

    pub fn description(&self) -> String {
        if let Some(load) = &self.load {
            format!(
                "Armadura + inercia + volante J={} kg·m² · eje k={} N·m/rad",
                fmt_num(load.jl),
                fmt_num(load.ks)
            )
        } else {
            format!(
                "R={} Ω · L={} H · J={} kg·m² · sin carga flexible",
                fmt_num(self.r),
                fmt_num(self.l),
                fmt_num(self.j)
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(system: &mut MotorSystem, seconds: f64) {
        let h = 0.002;
        for _ in 0..(seconds / h).round() as usize {
            system.advance(h);
        }
    }

    #[test]
    fn motor_tf_is_second_order_and_stable() {
        let motor = MotorSystem::new();
        let a = &motor.model.analysis;
        assert_eq!(a.order(), 2);
        assert!(a.metrics.stable);
        assert!((a.tf.den.c[2] - 1.0).abs() < 1e-12);
        assert!((a.tf.den.c[1] - (motor.r / motor.l + motor.b / motor.j)).abs() < 1e-9);
    }

    #[test]
    fn motor_steady_state_matches_dc_gain() {
        let mut motor = MotorSystem::new();
        settle(&mut motor, 45.0);
        let expected = motor.model.analysis.metrics.dc_gain.unwrap() * motor.drive.amplitude;
        assert!(
            (motor.speed() - expected).abs() < expected.abs() * 2e-3,
            "ω={} esperado={}",
            motor.speed(),
            expected
        );
    }

    #[test]
    fn motor_parameter_change_resets_and_updates_equilibrium() {
        let mut motor = MotorSystem::new();
        settle(&mut motor, 45.0);
        let old = motor.speed();
        assert!(old > 50.0);
        // Cambio de resistencia: la nueva ganancia DC debe reflejarse en la
        // simulación desde cero, sin arrastrar el estado anterior.
        motor.r = 0.25;
        motor.refresh(DEFAULT_TS, false);
        assert_eq!(motor.sim.time, 0.0);
        assert!(motor.sim.trace.is_empty());
        let gain = motor.model.analysis.metrics.dc_gain.unwrap();
        assert!((gain - 5.429864).abs() < 1e-3, "ganancia={gain}");
        settle(&mut motor, 45.0);
        let expected = gain * motor.drive.amplitude;
        assert!(
            (motor.speed() - expected).abs() < expected.abs() * 2e-3,
            "ω={} esperado={}",
            motor.speed(),
            expected
        );
    }

    #[test]
    fn attaching_flywheel_raises_order_and_stays_stable() {
        let mut motor = MotorSystem::new();
        motor.attach_load();
        assert_eq!(motor.order(), 5);
        assert_eq!(motor.model.analysis.order(), 5);
        // El modo de rotación rígida del conjunto motor–volante deja un polo
        // en el origen: es marginal, no inestable.
        assert!(motor.model.analysis.metrics.marginal);
        // La ganancia DC de la velocidad debe ser la del modelo físico, no el
        // cociente 0/0 del par polo-cero en el origen.
        let expected = motor.kt
            / (motor.r * (motor.b + motor.load.as_ref().unwrap().bl) + motor.ke * motor.kt);
        let gain = motor.model.analysis.metrics.dc_gain.unwrap();
        assert!(
            (gain - expected).abs() < 1e-6,
            "ganancia={gain} esperada={expected}"
        );
    }
}

#[cfg(test)]
mod debug_scope {
    use super::*;
    #[test]
    fn debug_scope_ticks() {
        let mut motor = MotorSystem::new();
        let h = 1.0 / 6000.0;
        let mut sample_acc = 0.0;
        for _ in 0..(15.0 / h) as usize {
            motor.advance(h);
            sample_acc += h;
            if sample_acc >= 1.0 / 240.0 {
                sample_acc %= 1.0 / 240.0;
            }
        }
        let t_end = motor.sim.trace.t.last().copied().unwrap_or(0.0);
        let x0 = (t_end - 8.0).max(0.0);
        let mut ymin = f64::INFINITY;
        let mut ymax = f64::NEG_INFINITY;
        for i in 0..motor.sim.trace.len() {
            if motor.sim.trace.t[i] < x0 {
                continue;
            }
            ymin = ymin.min(motor.sim.trace.output[i]);
            ymax = ymax.max(motor.sim.trace.output[i]);
        }
        let span = ymax - ymin;
        let y0 = ymin - span * 0.10;
        let y1 = ymax + span * 0.10;
        println!("t_end={t_end} first_t={:?} last_t={:?} n={} ymin={ymin} ymax={ymax} span={span} y0={y0} y1={y1}", motor.sim.trace.t.first(), motor.sim.trace.t.last(), motor.sim.trace.len());
        for tick in crate::math::nice_ticks(y0, y1, 5) {
            println!("tick={tick} label={}", crate::math::fmt_num(tick));
        }
        for i in 0..motor.sim.trace.len().min(8) {
            println!(
                "sample {i}: t={} out={}",
                motor.sim.trace.t[i], motor.sim.trace.output[i]
            );
        }
    }
}
