//! Análisis de los modelos: TF, EDO, polos/ceros, Bode, discretización Tustin,
//! respuesta al escalón e índices de desempeño.

use std::f64::consts::PI;

use crate::math::{fmt_num, nice_ticks, roots, Complex, Poly, StateSpace, TransferFunction};

#[derive(Clone, Debug)]
pub struct BodePoint {
    pub omega: f64,
    pub mag_db: f64,
    pub phase_deg: f64,
}

#[derive(Clone, Debug)]
pub struct DiscreteModel {
    pub ts: f64,
    /// Coeficientes en potencias ascendentes de z.
    pub num_z: Poly,
    pub den_z: Poly,
    pub poles: Vec<Complex>,
    pub zeros: Vec<Complex>,
}

#[derive(Clone, Debug, Default)]
pub struct Metrics {
    pub stable: bool,
    pub marginal: bool,
    pub dc_gain: Option<f64>,
    pub overshoot_pct: Option<f64>,
    pub peak_time: Option<f64>,
    pub rise_time: Option<f64>,
    pub settling_time: Option<f64>,
    pub steady_error: Option<f64>,
    pub dominant_pole: Option<Complex>,
    pub damping: Option<f64>,
    pub natural_freq: Option<f64>,
    pub bandwidth_hz: Option<f64>,
    pub phase_margin_deg: Option<f64>,
    pub gain_margin_db: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct Analysis {
    pub ss: StateSpace,
    pub tf: TransferFunction,
    pub poles: Vec<Complex>,
    pub zeros: Vec<Complex>,
    pub step: Vec<(f64, f64)>,
    pub step_horizon: f64,
    pub bode: Vec<BodePoint>,
    pub discrete: DiscreteModel,
    pub metrics: Metrics,
    pub compute_us: f64,
}

impl Analysis {
    pub fn new(ss: StateSpace, ts: f64) -> Self {
        let started = std::time::Instant::now();
        let tf = ss.transfer();
        let poles = roots(&tf.den);
        let zeros = roots(&tf.num);
        let metrics0 = classify(&poles, &tf);

        let (step, step_horizon, mut metrics) = step_response(&ss, &tf, &metrics0);
        let bode = bode_data(&tf);
        metrics.bandwidth_hz = bandwidth_hz(&bode, metrics.dc_gain);
        let (pm, gm) = margins(&bode);
        metrics.phase_margin_deg = pm;
        metrics.gain_margin_db = gm;
        metrics.dominant_pole = dominant_pole(&poles);
        if let Some(p) = metrics.dominant_pole {
            let wn = p.abs();
            if wn > 1e-12 {
                metrics.natural_freq = Some(wn);
                metrics.damping = Some((-p.re / wn).clamp(0.0, 10.0));
            }
        }
        let discrete = tustin(&tf, ts);

        Self {
            ss,
            tf,
            poles,
            zeros,
            step,
            step_horizon,
            bode,
            discrete,
            metrics,
            compute_us: 0.0,
        }
        .with_timing(started)
    }

    fn with_timing(mut self, started: std::time::Instant) -> Self {
        self.compute_us = started.elapsed().as_secs_f64() * 1e6;
        self
    }

    pub fn order(&self) -> usize {
        self.ss.n()
    }

    pub fn canonical(&self) -> Option<crate::math::SecondOrder> {
        self.tf.second_order_parameters()
    }

    pub fn bandwidth_omega(&self) -> Option<f64> {
        self.metrics.bandwidth_hz.map(|f| 2.0 * PI * f)
    }
}

fn classify(poles: &[Complex], tf: &TransferFunction) -> Metrics {
    let max_re = poles.iter().map(|p| p.re).fold(f64::NEG_INFINITY, f64::max);
    let stable = poles.iter().all(|p| p.re < -1e-8);
    let marginal = !stable && max_re.abs() <= 1e-6;
    Metrics {
        stable,
        marginal,
        dc_gain: tf.dc_gain(),
        ..Default::default()
    }
}

fn dominant_pole(poles: &[Complex]) -> Option<Complex> {
    let mut candidates: Vec<Complex> = poles.iter().copied().filter(|p| p.abs() > 1e-10).collect();
    if candidates.is_empty() {
        return None;
    }
    candidates.sort_by(|a, b| {
        let ka = a.re.abs() + 0.15 * a.im.abs();
        let kb = b.re.abs() + 0.15 * b.im.abs();
        ka.partial_cmp(&kb).unwrap_or(std::cmp::Ordering::Equal)
    });
    // Preferir el polo complejo del par dominante, si existe.
    if let Some(p) = candidates.iter().find(|p| p.im.abs() > 1e-8) {
        Some(*p)
    } else {
        candidates.first().copied()
    }
}

fn step_response(
    ss: &StateSpace,
    tf: &TransferFunction,
    base: &Metrics,
) -> (Vec<(f64, f64)>, f64, Metrics) {
    let poles = roots(&tf.den);
    let stable = base.stable;
    let slowest = poles
        .iter()
        .filter(|p| p.re < -1e-8)
        .map(|p| -p.re)
        .fold(f64::INFINITY, f64::min);
    let fastest = poles.iter().map(|p| p.abs()).fold(0.0, f64::max);
    let mut horizon = if stable && slowest.is_finite() && slowest > 1e-9 {
        (7.5 / slowest).clamp(0.5, 45.0)
    } else {
        12.0
    };
    if let Some(canonical) = tf.second_order_parameters() {
        if canonical.wn > 1e-6 {
            let period = 2.0 * PI / canonical.wn;
            horizon = horizon.max(period * 4.0).min(45.0);
        }
    }
    let steps = ((horizon * fastest / 0.13).ceil() as usize).clamp(1800, 10_000);
    let dt = horizon / steps as f64;
    let mut x = vec![0.0; ss.n()];
    let mut samples = Vec::with_capacity(800);
    let sample_every = (steps / 700).max(1);
    let mut t = 0.0;
    for i in 0..=steps {
        if i % sample_every == 0 || i == steps {
            samples.push((t, ss.output_with_input(&x, 1.0)));
        }
        if i == steps {
            break;
        }
        crate::math::rk4_step(ss, &mut x, t, dt, |_| 1.0);
        t += dt;
        if x.iter().any(|v| !v.is_finite() || v.abs() > 1e12) {
            break;
        }
    }
    if samples.is_empty() {
        samples.push((0.0, 0.0));
    }

    let final_value = if stable {
        base.dc_gain
            .unwrap_or_else(|| samples.last().map(|v| v.1).unwrap_or(0.0))
    } else {
        samples.last().map(|v| v.1).unwrap_or(0.0)
    };

    let mut metrics = base.clone();
    metrics.dc_gain = base.dc_gain;
    if final_value.is_finite() {
        let peak = samples
            .iter()
            .map(|v| v.1)
            .fold(f64::NEG_INFINITY, f64::max);
        let peak_sample = samples
            .iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        if stable && final_value.abs() > 1e-9 {
            let overshoot = (peak - final_value) / final_value.abs() * 100.0;
            metrics.overshoot_pct = Some(overshoot.max(0.0));
            metrics.peak_time = peak_sample.map(|v| v.0);
        }
        if stable {
            metrics.steady_error = Some(1.0 - final_value);
        }
        if final_value.abs() > 1e-9 {
            let y10 = 0.1 * final_value;
            let y90 = 0.9 * final_value;
            let mut t10 = None;
            let mut t90 = None;
            for (tt, y) in &samples {
                if t10.is_none() && *y >= y10 {
                    t10 = Some(*tt);
                }
                if t90.is_none() && *y >= y90 {
                    t90 = Some(*tt);
                }
            }
            if let (Some(a), Some(b)) = (t10, t90) {
                metrics.rise_time = Some((b - a).max(0.0));
            }
            let band = 0.02 * final_value.abs().max(1e-9);
            let mut settling = 0.0;
            for (tt, y) in samples.iter().rev() {
                if (y - final_value).abs() > band {
                    settling = *tt;
                    break;
                }
            }
            metrics.settling_time = Some(settling.min(horizon));
        }
    }

    (samples, horizon, metrics)
}

pub fn bode_data(tf: &TransferFunction) -> Vec<BodePoint> {
    let poles = roots(&tf.den);
    let zeros = roots(&tf.num);
    let mut freqs: Vec<f64> = poles
        .iter()
        .chain(zeros.iter())
        .map(|p| p.abs())
        .filter(|v| v.is_finite() && *v > 1e-6)
        .collect();
    if freqs.is_empty() {
        freqs = vec![1.0];
    }
    freqs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let lo = (freqs[0] / 40.0).max(1e-3);
    let hi = (freqs[freqs.len() - 1] * 80.0).max(lo * 100.0).min(1e7);
    let n = 340;
    let mut points = Vec::with_capacity(n);
    let mut previous_phase: Option<f64> = None;
    for i in 0..n {
        let frac = i as f64 / (n - 1) as f64;
        let omega = lo * (hi / lo).powf(frac);
        let h = tf.eval(Complex::new(0.0, omega));
        let mag = h.abs();
        let mag_db = 20.0 * mag.max(1e-15).log10();
        let mut phase = h.arg().to_degrees();
        if let Some(prev) = previous_phase {
            while phase - prev > 180.0 {
                phase -= 360.0;
            }
            while phase - prev < -180.0 {
                phase += 360.0;
            }
        }
        previous_phase = Some(phase);
        points.push(BodePoint {
            omega,
            mag_db,
            phase_deg: phase,
        });
    }
    points
}

fn bandwidth_hz(bode: &[BodePoint], dc_gain: Option<f64>) -> Option<f64> {
    let dc = dc_gain?;
    if dc.abs() < 1e-12 {
        return None;
    }
    let target = 20.0 * dc.abs().log10() - 3.0;
    for pair in bode.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        if (a.mag_db - target).signum() != (b.mag_db - target).signum() || a.mag_db <= target {
            if a.mag_db <= target && b.mag_db <= target {
                let frac = (target - a.mag_db) / (b.mag_db - a.mag_db).max(1e-15);
                let omega = a.omega * (b.omega / a.omega).powf(frac.clamp(0.0, 1.0));
                return Some(omega / (2.0 * PI));
            }
        }
    }
    None
}

/// Márgenes de fase y ganancia de una función de transferencia de lazo.
pub fn stability_margins(tf: &TransferFunction) -> (Option<f64>, Option<f64>) {
    margins(&bode_data(tf))
}

fn margins(bode: &[BodePoint]) -> (Option<f64>, Option<f64>) {
    let mut phase_margin = None;
    let mut gain_margin = None;
    for pair in bode.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        // Cruce por 0 dB.
        if (a.mag_db.signum() != b.mag_db.signum()) && a.mag_db.abs() < 200.0 {
            let frac = (0.0 - a.mag_db) / (b.mag_db - a.mag_db);
            let phase = a.phase_deg + frac * (b.phase_deg - a.phase_deg);
            phase_margin = Some(180.0 + phase + 360.0 * ((phase / 360.0).round()));
        }
        // Cruce por −180°.
        let target = -180.0;
        if (a.phase_deg - target).signum() != (b.phase_deg - target).signum() {
            let frac = (target - a.phase_deg) / (b.phase_deg - a.phase_deg);
            let mag = a.mag_db + frac * (b.mag_db - a.mag_db);
            gain_margin = Some(-mag);
        }
    }
    (phase_margin, gain_margin)
}

fn binomial_poly(power: usize, second: f64) -> Poly {
    // (z + second)^power, coeficientes ascendentes.
    let mut c = vec![0.0; power + 1];
    let mut binom = 1.0_f64;
    for k in 0..=power {
        c[k] = binom * second.powi((power - k) as i32);
        binom = binom * (power - k) as f64 / (k + 1) as f64;
    }
    Poly::new(c)
}

fn tustin_poly(p: &Poly, n: usize, ts: f64) -> Poly {
    let k = 2.0 / ts;
    let mut out = Poly::zero();
    for i in 0..=p.degree() {
        let coeff = p.c[i];
        if coeff.abs() < 1e-16 {
            continue;
        }
        let left = binomial_poly(i, -1.0);
        let right = binomial_poly(n - i, 1.0);
        let term = left.mul(&right).scale(coeff * k.powi(i as i32));
        out = out.add(&term);
    }
    out
}

pub fn tustin(tf: &TransferFunction, ts: f64) -> DiscreteModel {
    let ts = ts.max(1e-5);
    let n = tf.num.degree().max(tf.den.degree());
    let mut num = tustin_poly(&tf.num, n, ts);
    let mut den = tustin_poly(&tf.den, n, ts);
    let lead = den.lead();
    if lead.abs() > 1e-15 {
        num = num.scale(1.0 / lead);
        den = den.scale(1.0 / lead);
    }
    let poles = roots(&den);
    let zeros = roots(&num);
    DiscreteModel {
        ts,
        num_z: num,
        den_z: den,
        poles,
        zeros,
    }
}

pub fn fmt_complex(z: Complex) -> String {
    let re = fmt_num(z.re);
    let im = fmt_num(z.im.abs());
    if z.im.abs() < 1e-8 {
        re
    } else if z.im > 0.0 {
        format!("{re} + {im}j")
    } else {
        format!("{re} − {im}j")
    }
}

pub fn nice_axis(min: f64, max: f64, target: usize) -> Vec<f64> {
    nice_ticks(min, max, target)
}
