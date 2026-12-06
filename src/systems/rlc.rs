//! Red escalera R–L–C de orden 2·m.
//!
//! Topología:
//!
//! ```text
//! v_s ── R_s ──┬── L1 ──┬── L2 ── ... ── Lm ──┐
//!              │        │                       │
//!             C1       C2                      Cm   (salida v_Cm)
//!              │        │                       │
//!             ─┴─      ─┴─                     ─┴─
//! ```
//!
//! Estados: [v_C1 … v_Cm, i_L1 … i_Lm].

use crate::analysis::Analysis;
use crate::math::{fmt_num, Mat, StateSpace};
use crate::systems::{
    key_bool, key_drive, key_f64, key_finish, key_start, key_usize, CachedAnalysis, Drive, SimCore,
    Waveform, DEFAULT_TS,
};

#[derive(Clone, Debug)]
pub struct RlcStage {
    pub l: f64,
    pub c: f64,
}

#[derive(Clone, Debug)]
pub struct RlcSystem {
    pub r: f64,
    pub stages: Vec<RlcStage>,
    pub load_enabled: bool,
    pub r_load: f64,
    pub drive: Drive,
    pub sim: SimCore,
    pub model: CachedAnalysis,
}

impl RlcSystem {
    pub fn new() -> Self {
        let mut system = Self {
            r: 1.2,
            stages: vec![RlcStage { l: 0.35, c: 0.22 }],
            load_enabled: false,
            r_load: 50.0,
            drive: Drive::new(Waveform::Step, 10.0, 0.8),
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
    }

    pub fn stage_count(&self) -> usize {
        self.stages.len()
    }

    pub fn add_stage(&mut self) -> bool {
        if self.stages.len() >= 4 {
            return false;
        }
        self.stages.push(RlcStage { l: 0.12, c: 0.08 });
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

    pub fn set_preset(&mut self, preset: RlcPreset) {
        let n = self.stages.len();
        self.stages = vec![RlcStage { l: 0.35, c: 0.22 }];
        self.load_enabled = false;
        self.r = match preset {
            RlcPreset::Under => 0.35,
            RlcPreset::Critical => critical_resistance(0.35, 0.22),
            RlcPreset::Over => critical_resistance(0.35, 0.22) * 3.2,
        };
        // Mantén el orden sólo si el usuario ya había construido una escalera.
        if n > 1 {
            self.stages = (0..n)
                .map(|i| RlcStage {
                    l: 0.35 / (i as f64 + 1.0),
                    c: 0.22 / (i as f64 + 1.0),
                })
                .collect();
        }
        self.refresh(DEFAULT_TS, true);
    }

    pub fn reset(&mut self) {
        let ss = self.state_space();
        self.sim.reset(ss.n());
    }

    pub fn model_key(&self, ts: f64) -> u64 {
        let mut h = key_start("rlc-v1");
        key_f64(&mut h, self.r);
        key_usize(&mut h, self.stages.len());
        for stage in &self.stages {
            key_f64(&mut h, stage.l);
            key_f64(&mut h, stage.c);
        }
        key_bool(&mut h, self.load_enabled);
        key_f64(&mut h, self.r_load);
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
            // Un cambio de parámetros, excitación o discretización invalida el
            // estado actual: se reinicia para que la animación y la traza
            // correspondan al modelo recién calculado.
            if reset_sim || changed {
                self.sim.reset(n);
            }
        }
    }

    pub fn state_space(&self) -> StateSpace {
        let m = self.stages.len();
        let n = 2 * m;
        let mut a = Mat::zeros(n, n);
        let b = {
            let mut b = vec![0.0; n];
            b[m] = 1.0 / self.stages[0].l;
            b
        };
        let mut c = vec![0.0; n];
        c[m - 1] = 1.0; // tensión del último condensador

        for k in 0..m {
            let cap = &self.stages[k];
            if k + 1 < m {
                // C_k: i_k − i_{k+1}
                a.set(k, m + k, 1.0 / cap.c);
                a.set(k, m + k + 1, -1.0 / cap.c);
            } else {
                // Nodo final: i_m − v_m/R_load
                a.set(k, m + k, 1.0 / cap.c);
                if self.load_enabled && self.r_load > 1e-9 {
                    a.set(k, k, -1.0 / (self.r_load * cap.c));
                }
            }
        }

        // i_1: (v_s − R_s i_1 − v_1)/L_1
        let l0 = self.stages[0].l;
        a.set(m, 0, -1.0 / l0);
        a.set(m, m, -self.r / l0);

        // i_k: (v_{k−1} − v_k)/L_k
        for k in 1..m {
            let lk = self.stages[k].l;
            a.set(m + k, k - 1, 1.0 / lk);
            a.set(m + k, k, -1.0 / lk);
        }

        StateSpace::new(a, b, c, 0.0)
    }

    pub fn output(&self) -> f64 {
        let m = self.stages.len();
        self.sim.x.get(m - 1).copied().unwrap_or(0.0)
    }

    pub fn aux(&self) -> f64 {
        let m = self.stages.len();
        self.sim.x.get(2 * m - 1).copied().unwrap_or(0.0)
    }

    pub fn capacitor_voltages(&self) -> Vec<f64> {
        self.sim.x.iter().take(self.stages.len()).copied().collect()
    }

    pub fn inductor_currents(&self) -> Vec<f64> {
        let m = self.stages.len();
        self.sim.x.iter().skip(m).take(m).copied().collect()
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
        let mut labels = Vec::with_capacity(2 * m);
        for k in 0..m {
            labels.push(format!("v_C{}", subscript(k + 1)));
        }
        for k in 0..m {
            labels.push(format!("i_L{}", subscript(k + 1)));
        }
        labels
    }

    pub fn natural_frequency_rule(&self) -> f64 {
        let s = &self.stages[0];
        (1.0 / (s.l * s.c)).sqrt()
    }

    pub fn classic_zeta(&self) -> f64 {
        let s = &self.stages[0];
        self.r / 2.0 * (s.c / s.l).sqrt()
    }

    pub fn description(&self) -> String {
        format!(
            "R_s = {} Ω · {} célula{} L–C · carga {}",
            fmt_num(self.r),
            self.stages.len(),
            if self.stages.len() == 1 { "" } else { "s" },
            if self.load_enabled {
                "activa"
            } else {
                "abierta"
            }
        )
    }
}

fn critical_resistance(l: f64, c: f64) -> f64 {
    2.0 * (l / c).sqrt()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RlcPreset {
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
        6 => "₆",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(system: &mut RlcSystem, seconds: f64) {
        let h = 0.001;
        for _ in 0..(seconds / h).round() as usize {
            system.advance(h);
        }
    }

    #[test]
    fn rlc_base_is_second_order_and_stable() {
        let rlc = RlcSystem::new();
        assert_eq!(rlc.order(), 2);
        assert_eq!(rlc.model.analysis.order(), 2);
        assert!(rlc.model.analysis.metrics.stable);
        assert!((rlc.model.analysis.metrics.dc_gain.unwrap() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn rlc_steady_state_equals_dc_gain_times_step() {
        let mut rlc = RlcSystem::new();
        settle(&mut rlc, 25.0);
        let expected = rlc.model.analysis.metrics.dc_gain.unwrap() * rlc.drive.amplitude;
        assert!(
            (rlc.output() - expected).abs() < 0.01,
            "vC={} esperado={}",
            rlc.output(),
            expected
        );
    }

    #[test]
    fn adding_lc_cell_grows_order_to_four() {
        let mut rlc = RlcSystem::new();
        assert!(rlc.add_stage());
        assert_eq!(rlc.order(), 4);
        assert_eq!(rlc.model.analysis.order(), 4);
        assert_eq!(rlc.model.analysis.poles.len(), 4);
        assert_eq!(rlc.sim.x.len(), 4);
        assert!(rlc.model.analysis.metrics.stable);
    }

    #[test]
    fn parameter_change_resets_simulation() {
        let mut rlc = RlcSystem::new();
        settle(&mut rlc, 1.0);
        assert!(rlc.sim.time > 0.5);
        rlc.r = 4.0;
        rlc.refresh(DEFAULT_TS, false);
        assert_eq!(rlc.sim.time, 0.0);
        assert!(rlc.sim.trace.is_empty());
    }
}
