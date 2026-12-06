//! Cadena de masas unidas por resortes y amortiguadores.
//!
//! ```text
//! muro ── k1,c1 ──[m1]── k2,c2 ──[m2]── ... ──[mn]
//!                    ↑ F(t)
//! ```
//!
//! Estados: [x₁ … xₙ, v₁ … vₙ]. Cada masa acoplada añade dos estados.

use crate::analysis::Analysis;
use crate::math::{fmt_num, Mat, StateSpace};
use crate::systems::{
    key_drive, key_f64, key_finish, key_start, key_usize, CachedAnalysis, Drive, SimCore, Waveform,
    DEFAULT_TS,
};

#[derive(Clone, Debug)]
pub struct MasSystem {
    pub masses: Vec<f64>,
    /// k_i conecta la masa i con la anterior (o el muro para i = 0).
    pub springs: Vec<f64>,
    /// c_i conecta la masa i con la anterior (o el muro para i = 0).
    pub dampers: Vec<f64>,
    pub output_index: usize,
    pub drive: Drive,
    pub sim: SimCore,
    pub model: CachedAnalysis,
}

impl MasSystem {
    pub fn new() -> Self {
        let mut system = Self {
            masses: vec![1.0],
            springs: vec![45.0],
            dampers: vec![2.5],
            output_index: 0,
            drive: Drive::new(Waveform::Step, 12.0, 0.8),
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

    pub fn count(&self) -> usize {
        self.masses.len()
    }

    pub fn order(&self) -> usize {
        2 * self.masses.len()
    }

    pub fn add_mass(&mut self) -> bool {
        if self.masses.len() >= 5 {
            return false;
        }
        self.masses.push(1.0);
        self.springs.push(28.0);
        self.dampers.push(1.4);
        self.output_index = self.masses.len() - 1;
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn remove_mass(&mut self) -> bool {
        if self.masses.len() <= 1 {
            return false;
        }
        self.masses.pop();
        self.springs.pop();
        self.dampers.pop();
        self.output_index = self.output_index.min(self.masses.len() - 1);
        self.refresh(DEFAULT_TS, true);
        true
    }

    pub fn set_preset(&mut self, preset: MasPreset) {
        let m = self.masses[0];
        let k = 45.0;
        self.springs[0] = k;
        self.dampers[0] = match preset {
            MasPreset::Under => 1.0,
            MasPreset::Critical => 2.0 * (k * m).sqrt(),
            MasPreset::Over => 2.0 * (k * m).sqrt() * 3.0,
        };
        self.refresh(DEFAULT_TS, true);
    }

    pub fn reset(&mut self) {
        let ss = self.state_space();
        self.sim.reset(ss.n());
    }

    pub fn model_key(&self, ts: f64) -> u64 {
        let mut h = key_start("mas-v1");
        key_usize(&mut h, self.masses.len());
        key_usize(&mut h, self.output_index);
        for &m in &self.masses {
            key_f64(&mut h, m);
        }
        for &k in &self.springs {
            key_f64(&mut h, k);
        }
        for &c in &self.dampers {
            key_f64(&mut h, c);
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
        let n = self.masses.len();
        let mut a = Mat::zeros(2 * n, 2 * n);
        let mut b = vec![0.0; 2 * n];
        let mut c = vec![0.0; 2 * n];

        for i in 0..n {
            let m = self.masses[i];
            if m.abs() < 1e-9 {
                continue;
            }
            a.set(i, n + i, 1.0);

            let k_left = self.springs[i];
            let c_left = self.dampers[i];
            a.add_assign_at(n + i, i, -k_left / m);
            a.add_assign_at(n + i, n + i, -c_left / m);
            if i > 0 {
                a.add_assign_at(n + i, i - 1, k_left / m);
                a.add_assign_at(n + i, n + i - 1, c_left / m);
            }

            if i + 1 < n {
                let k_right = self.springs[i + 1];
                let c_right = self.dampers[i + 1];
                a.add_assign_at(n + i, i, -k_right / m);
                a.add_assign_at(n + i, n + i, -c_right / m);
                a.add_assign_at(n + i, i + 1, k_right / m);
                a.add_assign_at(n + i, n + i + 1, c_right / m);
            }
        }

        b[n] = 1.0 / self.masses[0].max(1e-9);
        let out = self.output_index.min(n - 1);
        c[out] = 1.0;
        StateSpace::new(a, b, c, 0.0)
    }

    pub fn output(&self) -> f64 {
        self.sim.x.get(self.output_index).copied().unwrap_or(0.0)
    }

    pub fn aux(&self) -> f64 {
        let n = self.masses.len();
        self.sim
            .x
            .get(n + self.output_index)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn displacements(&self) -> Vec<f64> {
        let n = self.masses.len();
        self.sim.x.iter().take(n).copied().collect()
    }

    pub fn velocities(&self) -> Vec<f64> {
        let n = self.masses.len();
        self.sim.x.iter().skip(n).take(n).copied().collect()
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
        let n = self.masses.len();
        let mut labels = Vec::with_capacity(2 * n);
        for i in 0..n {
            labels.push(format!("x{}", subscript(i + 1)));
        }
        for i in 0..n {
            labels.push(format!("v{}", subscript(i + 1)));
        }
        labels
    }

    pub fn classic_zeta(&self) -> f64 {
        let m = self.masses[0];
        let k = self.springs[0];
        let c = self.dampers[0];
        if k <= 0.0 || m <= 0.0 {
            0.0
        } else {
            c / (2.0 * (k * m).sqrt())
        }
    }

    pub fn classic_wn(&self) -> f64 {
        (self.springs[0] / self.masses[0].max(1e-9)).sqrt()
    }

    pub fn description(&self) -> String {
        format!(
            "{} masa{} · {} resorte{} · salida x{}",
            self.masses.len(),
            if self.masses.len() == 1 { "" } else { "s" },
            self.springs.len(),
            if self.springs.len() == 1 { "" } else { "s" },
            subscript(self.output_index + 1)
        )
    }

    pub fn static_deflection(&self) -> f64 {
        self.drive.amplitude.abs() / self.springs[0].max(1e-9)
    }

    pub fn fmt_spring(&self, i: usize) -> String {
        fmt_num(self.springs[i])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MasPreset {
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

    fn settle(system: &mut MasSystem, seconds: f64) {
        let h = 0.001;
        for _ in 0..(seconds / h).round() as usize {
            system.advance(h);
        }
    }

    #[test]
    fn mas_base_is_second_order_and_stable() {
        let mas = MasSystem::new();
        assert_eq!(mas.order(), 2);
        assert_eq!(mas.model.analysis.order(), 2);
        assert!(mas.model.analysis.metrics.stable);
    }

    #[test]
    fn mas_steady_state_matches_dc_gain() {
        let mut mas = MasSystem::new();
        settle(&mut mas, 30.0);
        let expected = mas.model.analysis.metrics.dc_gain.unwrap() * mas.drive.amplitude;
        assert!(
            (mas.output() - expected).abs() < expected.abs() * 5e-3,
            "x={} esperado={}",
            mas.output(),
            expected
        );
    }

    #[test]
    fn adding_mass_grows_order_and_input_output_are_consistent() {
        let mut mas = MasSystem::new();
        assert!(mas.add_mass());
        assert_eq!(mas.order(), 4);
        assert_eq!(mas.model.analysis.order(), 4);
        assert_eq!(mas.sim.x.len(), 4);
        mas.output_index = 1;
        mas.refresh(DEFAULT_TS, false);
        assert_eq!(mas.model.analysis.order(), 4);
        assert!(mas.model.analysis.metrics.stable);
    }
}
