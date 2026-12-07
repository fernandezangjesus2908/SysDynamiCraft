//! Núcleo matemático: polinomios, números complejos, matrices, espacio de
//! estados, funciones de transferencia y simulación RK4.
//!
//! Se implementa sin dependencias externas para que el bucle de simulación y
//! los cálculos de análisis sean deterministas y ligeros.

use std::f64::consts::PI;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

// ---------------------------------------------------------------------------
// Números complejos
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };

    pub fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    pub fn from_polar(r: f64, theta: f64) -> Self {
        Self::new(r * theta.cos(), r * theta.sin())
    }

    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }

    pub fn norm_sqr(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }

    pub fn inv(self) -> Self {
        let d = self.norm_sqr();
        if d < 1e-300 {
            Self::ZERO
        } else {
            Self::new(self.re / d, -self.im / d)
        }
    }

    pub fn scale(self, k: f64) -> Self {
        Self::new(self.re * k, self.im * k)
    }

    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl AddAssign for Complex {
    fn add_assign(&mut self, rhs: Self) {
        self.re += rhs.re;
        self.im += rhs.im;
    }
}

impl Sub for Complex {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

#[allow(clippy::suspicious_arithmetic_impl)]
impl Div for Complex {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        self * rhs.inv()
    }
}

impl Neg for Complex {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

// ---------------------------------------------------------------------------
// Polinomios (coeficientes en orden ascendente)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Poly {
    /// `c[0] + c[1]·s + c[2]·s² + ...`
    pub c: Vec<f64>,
}

impl Poly {
    pub fn new(mut c: Vec<f64>) -> Self {
        while c.len() > 1 && c.last().map_or(false, |v| v.abs() < 1e-14) {
            c.pop();
        }
        if c.is_empty() {
            c.push(0.0);
        }
        Self { c }
    }

    pub fn zero() -> Self {
        Self::new(vec![0.0])
    }

    pub fn one() -> Self {
        Self::new(vec![1.0])
    }

    pub fn constant(v: f64) -> Self {
        Self::new(vec![v])
    }

    pub fn monomial(power: usize, coeff: f64) -> Self {
        let mut c = vec![0.0; power + 1];
        c[power] = coeff;
        Self::new(c)
    }

    pub fn degree(&self) -> usize {
        self.c.len().saturating_sub(1)
    }

    pub fn is_zero(&self) -> bool {
        self.c.iter().all(|v| v.abs() < 1e-15)
    }

    pub fn lead(&self) -> f64 {
        *self.c.last().unwrap_or(&0.0)
    }

    pub fn eval(&self, x: f64) -> f64 {
        self.c.iter().rev().fold(0.0, |acc, &k| acc * x + k)
    }

    pub fn eval_complex(&self, x: Complex) -> Complex {
        self.c
            .iter()
            .rev()
            .fold(Complex::ZERO, |acc, &k| acc * x + Complex::new(k, 0.0))
    }

    pub fn scale(&self, k: f64) -> Self {
        Self::new(self.c.iter().map(|v| v * k).collect())
    }

    pub fn add(&self, rhs: &Self) -> Self {
        let n = self.c.len().max(rhs.c.len());
        let mut out = vec![0.0; n];
        for (i, v) in self.c.iter().enumerate() {
            out[i] += v;
        }
        for (i, v) in rhs.c.iter().enumerate() {
            out[i] += v;
        }
        Self::new(out)
    }

    pub fn sub(&self, rhs: &Self) -> Self {
        self.add(&rhs.scale(-1.0))
    }

    pub fn mul(&self, rhs: &Self) -> Self {
        let mut out = vec![0.0; self.c.len() + rhs.c.len() - 1];
        for (i, &a) in self.c.iter().enumerate() {
            for (j, &b) in rhs.c.iter().enumerate() {
                out[i + j] += a * b;
            }
        }
        Self::new(out)
    }

    pub fn derivative(&self) -> Self {
        if self.c.len() <= 1 {
            return Self::zero();
        }
        Self::new(
            self.c[1..]
                .iter()
                .enumerate()
                .map(|(i, &v)| v * (i + 1) as f64)
                .collect(),
        )
    }

    /// Normaliza para que el coeficiente de mayor grado sea 1.
    pub fn monic(&self) -> Self {
        let l = self.lead();
        if l.abs() < 1e-15 {
            self.clone()
        } else {
            self.scale(1.0 / l)
        }
    }

    pub fn from_descending(desc: &[f64]) -> Self {
        let mut c = desc.to_vec();
        c.reverse();
        Self::new(c)
    }
}

/// Raíces de un polinomio con coeficientes reales.
///
/// Usa la fórmula cuadrática para grado 2 y Durand-Kerner con pulido de Newton
/// para grados superiores. Es suficientemente rápido para los modelos (n ≤ 12)
/// y no requiere autovalores de una matriz compañera.
pub fn roots(poly: &Poly) -> Vec<Complex> {
    let mut c = poly.c.clone();
    while c.len() > 1 && c.last().map_or(false, |v| v.abs() < 1e-14) {
        c.pop();
    }
    let n = c.len().saturating_sub(1);
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![Complex::new(-c[0] / c[1], 0.0)];
    }
    if n == 2 {
        return quadratic_roots(c[0], c[1], c[2]);
    }

    let lead = *c.last().unwrap();
    if lead.abs() < 1e-300 {
        return Vec::new();
    }
    // Forma mónica descendente: d[0]·s^n + ... + d[n].
    let mut d = vec![0.0; n + 1];
    for j in 0..=n {
        d[j] = c[n - j] / lead;
    }

    let max_coeff = d[1..].iter().map(|v| v.abs()).fold(0.0_f64, f64::max);
    let radius = (1.0 + max_coeff).max(0.25).min(1e5);
    let mut z: Vec<Complex> = (0..n)
        .map(|k| {
            let theta = 2.0 * PI * k as f64 / n as f64 + std::f64::consts::FRAC_PI_6;
            Complex::from_polar(radius, theta)
        })
        .collect();

    for _ in 0..900 {
        let mut max_delta: f64 = 0.0;
        for i in 0..n {
            let zi = z[i];
            // Horner.
            let mut p = Complex::new(d[0], 0.0);
            for &coef in &d[1..] {
                p = p * zi + Complex::new(coef, 0.0);
            }
            let mut den = Complex::new(1.0, 0.0);
            for j in 0..n {
                if i != j {
                    den = den * (zi - z[j]);
                }
            }
            if den.abs() < 1e-18 {
                z[i] = z[i] + Complex::new(1e-10 + i as f64 * 1e-12, 7e-11);
                continue;
            }
            let delta = p / den;
            max_delta = max_delta.max(delta.abs());
            z[i] = zi - delta;
        }
        if max_delta < 1e-12 {
            break;
        }
    }

    // Pulido de Newton.
    for i in 0..n {
        let mut zi = z[i];
        for _ in 0..12 {
            let mut p = Complex::new(d[0], 0.0);
            let mut dp = Complex::ZERO;
            for &coef in &d[1..] {
                dp = dp * zi + p;
                p = p * zi + Complex::new(coef, 0.0);
            }
            if dp.abs() < 1e-16 {
                break;
            }
            let delta = p / dp;
            zi = zi - delta;
            if delta.abs() < 1e-14 {
                break;
            }
        }
        z[i] = zi;
    }

    // Elimina ruido imaginario en raíces que deberían ser reales.
    for r in &mut z {
        if r.im.abs() < 1e-9 * (1.0 + r.re.abs()) {
            r.im = 0.0;
        }
    }

    z.sort_by(|a, b| {
        a.re.partial_cmp(&b.re)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.im.partial_cmp(&b.im).unwrap_or(std::cmp::Ordering::Equal))
    });
    z
}

fn quadratic_roots(c: f64, b: f64, a: f64) -> Vec<Complex> {
    if a.abs() < 1e-300 {
        if b.abs() < 1e-300 {
            return Vec::new();
        }
        return vec![Complex::new(-c / b, 0.0)];
    }
    let disc = b * b - 4.0 * a * c;
    if disc >= 0.0 {
        let sq = disc.sqrt();
        // Fórmula estable.
        let q = -0.5 * (b + b.signum() * sq);
        let r1 = if q.abs() < 1e-300 {
            -b / (2.0 * a)
        } else {
            q / a
        };
        let r2 = if q.abs() < 1e-300 { r1 } else { c / q };
        vec![Complex::new(r1, 0.0), Complex::new(r2, 0.0)]
    } else {
        let sq = (-disc).sqrt();
        vec![
            Complex::new(-b / (2.0 * a), sq / (2.0 * a)),
            Complex::new(-b / (2.0 * a), -sq / (2.0 * a)),
        ]
    }
}

// ---------------------------------------------------------------------------
// Matrices densas
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Mat {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Mat {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }

    pub fn new(data: Vec<f64>, rows: usize, cols: usize) -> Self {
        debug_assert_eq!(data.len(), rows * cols);
        Self { rows, cols, data }
    }

    pub fn identity(n: usize) -> Self {
        let mut m = Self::zeros(n, n);
        for i in 0..n {
            m.set(i, i, 1.0);
        }
        m
    }

    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.data[r * self.cols + c]
    }

    pub fn set(&mut self, r: usize, c: usize, v: f64) {
        self.data[r * self.cols + c] = v;
    }

    pub fn add_assign_at(&mut self, r: usize, c: usize, v: f64) {
        self.data[r * self.cols + c] += v;
    }

    pub fn mul(&self, rhs: &Self) -> Self {
        assert_eq!(self.cols, rhs.rows);
        let mut out = Self::zeros(self.rows, rhs.cols);
        for i in 0..self.rows {
            for k in 0..self.cols {
                let a = self.get(i, k);
                if a == 0.0 {
                    continue;
                }
                for j in 0..rhs.cols {
                    out.add_assign_at(i, j, a * rhs.get(k, j));
                }
            }
        }
        out
    }

    pub fn mul_vec(&self, v: &[f64]) -> Vec<f64> {
        assert_eq!(self.cols, v.len());
        let mut out = vec![0.0; self.rows];
        for i in 0..self.rows {
            let mut s = 0.0;
            for j in 0..self.cols {
                s += self.get(i, j) * v[j];
            }
            out[i] = s;
        }
        out
    }

    pub fn trace(&self) -> f64 {
        let n = self.rows.min(self.cols);
        (0..n).map(|i| self.get(i, i)).sum()
    }

    pub fn transpose(&self) -> Self {
        let mut out = Self::zeros(self.cols, self.rows);
        for i in 0..self.rows {
            for j in 0..self.cols {
                out.set(j, i, self.get(i, j));
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// Espacio de estados y función de transferencia
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct StateSpace {
    pub a: Mat,
    pub b: Vec<f64>,
    pub c: Vec<f64>,
    pub d: f64,
}

#[derive(Clone, Debug)]
pub struct TransferFunction {
    pub num: Poly,
    pub den: Poly,
}

impl StateSpace {
    pub fn new(a: Mat, b: Vec<f64>, c: Vec<f64>, d: f64) -> Self {
        debug_assert_eq!(a.rows, a.cols);
        debug_assert_eq!(a.rows, b.len());
        debug_assert_eq!(a.cols, c.len());
        Self { a, b, c, d }
    }

    pub fn n(&self) -> usize {
        self.a.rows
    }

    pub fn xdot(&self, x: &[f64], u: f64) -> Vec<f64> {
        let mut out = self.a.mul_vec(x);
        for (i, v) in out.iter_mut().enumerate() {
            *v += self.b[i] * u;
        }
        out
    }

    pub fn output(&self, x: &[f64]) -> f64 {
        let mut y = self.d * 0.0;
        for (i, &ci) in self.c.iter().enumerate() {
            y += ci * x[i];
        }
        y
    }

    pub fn output_with_input(&self, x: &[f64], u: f64) -> f64 {
        self.output(x) + self.d * u
    }

    /// H(s) = C·(sI−A)⁻¹·B + D mediante el algoritmo de Faddeev–LeVerrier.
    pub fn transfer(&self) -> TransferFunction {
        let n = self.n();
        let mut den = Vec::with_capacity(n + 1);
        den.push(1.0);
        let mut m_prev = Mat::identity(n);

        let c_mul = |m: &Mat, b: &[f64], c: &[f64]| -> f64 {
            let mb = m.mul_vec(b);
            c.iter().zip(mb.iter()).map(|(ci, v)| ci * v).sum()
        };

        // Numerador en orden descendente de grado (longitud n+1).
        let mut num = vec![0.0; n + 1];
        num[1] += c_mul(&m_prev, &self.b, &self.c);

        for k in 1..=n {
            let am = self.a.mul(&m_prev);
            let ck = -am.trace() / k as f64;
            den.push(ck);
            let mut m_next = am;
            for i in 0..n {
                m_next.add_assign_at(i, i, ck);
            }
            if k < n {
                num[1 + k] += c_mul(&m_next, &self.b, &self.c);
            }
            m_prev = m_next;
        }

        if self.d.abs() > 1e-15 {
            for j in 0..=n {
                num[j] += self.d * den[j];
            }
        }

        let num_poly = Poly::from_descending(&num);
        let den_poly = Poly::from_descending(&den);
        TransferFunction {
            num: num_poly,
            den: den_poly,
        }
    }

    pub fn poles(&self) -> Vec<Complex> {
        roots(&self.transfer().den)
    }

    pub fn zeros(&self) -> Vec<Complex> {
        roots(&self.transfer().num)
    }
}

impl TransferFunction {
    pub fn eval(&self, s: Complex) -> Complex {
        self.num.eval_complex(s) / self.den.eval_complex(s)
    }

    pub fn dc_gain(&self) -> Option<f64> {
        let mut num = self.num.c.clone();
        let mut den = self.den.c.clone();
        // Cancelación de factores s comunes en el origen. Aparecen, por
        // ejemplo, en el motor con volante flexible: el modo de rotación
        // rígida es un polo en 0 que también es cero de la salida de velocidad.
        loop {
            if num.len() <= 1 || den.len() <= 1 {
                break;
            }
            let num_scale = num.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
            let den_scale = den.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
            if num_scale <= 1e-300 || den_scale <= 1e-300 {
                break;
            }
            let num_zero = num[0].abs() <= num_scale * 1e-12;
            let den_zero = den[0].abs() <= den_scale * 1e-12;
            if num_zero && den_zero {
                num.remove(0);
                den.remove(0);
            } else {
                break;
            }
        }
        let d = den.first().copied().unwrap_or(0.0);
        if d.abs() < 1e-14 {
            None
        } else {
            Some(num.first().copied().unwrap_or(0.0) / d)
        }
    }

    /// Forma canónica de segundo orden si el denominador es de grado 2.
    pub fn second_order_parameters(&self) -> Option<SecondOrder> {
        if self.den.degree() != 2 {
            return None;
        }
        let a = self.den.c[2];
        let b = self.den.c[1];
        let c = self.den.c[0];
        if a.abs() < 1e-15 {
            return None;
        }
        let wn = (c / a).abs().sqrt();
        let zeta = if wn > 1e-15 { b / (2.0 * a * wn) } else { 0.0 };
        let gain = if c.abs() > 1e-15 {
            self.num.c[0] / c
        } else {
            0.0
        };
        Some(SecondOrder { wn, zeta, gain })
    }

    /// Normaliza la fracción para que el denominador sea mónico.
    pub fn normalized(&self) -> Self {
        let lead = self.den.lead();
        if lead.abs() < 1e-15 {
            self.clone()
        } else {
            Self {
                num: self.num.scale(1.0 / lead),
                den: self.den.scale(1.0 / lead),
            }
        }
    }

    /// Realización en forma canónica controlable.
    ///
    /// Es la operación inversa de [`StateSpace::transfer`] y permite analizar
    /// una función de transferencia (por ejemplo, el lazo cerrado de un
    /// controlador) reutilizando todo el código de simulación y métricas.
    /// Devuelve `None` si la fracción es impropia o el denominador es nulo.
    pub fn to_state_space(&self) -> Option<StateSpace> {
        let tf = self.normalized();
        let n = tf.den.degree();
        if n == 0 {
            // Ganancia estática: se representa con un estado nulo y D = ganancia.
            let gain =
                tf.num.c.first().copied().unwrap_or(0.0) / tf.den.c.first().copied().unwrap_or(1.0);
            return Some(StateSpace::new(
                Mat::zeros(1, 1),
                vec![0.0],
                vec![0.0],
                gain,
            ));
        }
        if tf.num.degree() > n {
            return None;
        }
        let q = if tf.num.degree() == n {
            tf.num.lead()
        } else {
            0.0
        };
        let remainder = if q.abs() > 1e-15 {
            tf.num.sub(&tf.den.scale(q))
        } else {
            tf.num.clone()
        };
        let mut c = vec![0.0; n];
        for i in 0..=remainder.degree().min(n.saturating_sub(1)) {
            c[i] = remainder.c.get(i).copied().unwrap_or(0.0);
        }
        let mut a = Mat::zeros(n, n);
        for i in 0..n.saturating_sub(1) {
            a.set(i, i + 1, 1.0);
        }
        for j in 0..n {
            a.set(n - 1, j, -tf.den.c.get(j).copied().unwrap_or(0.0));
        }
        let mut b = vec![0.0; n];
        b[n - 1] = 1.0;
        Some(StateSpace::new(a, b, c, q))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SecondOrder {
    pub wn: f64,
    pub zeta: f64,
    pub gain: f64,
}

// ---------------------------------------------------------------------------
// Integración RK4
// ---------------------------------------------------------------------------

/// Un paso de Runge-Kutta de cuarto orden para un sistema LTI SISO.
pub fn rk4_step<F>(ss: &StateSpace, x: &mut [f64], t: f64, h: f64, input: F)
where
    F: Fn(f64) -> f64,
{
    let n = ss.n();
    let k1 = ss.xdot(x, input(t));

    let mut x2 = vec![0.0; n];
    for i in 0..n {
        x2[i] = x[i] + 0.5 * h * k1[i];
    }
    let k2 = ss.xdot(&x2, input(t + 0.5 * h));

    let mut x3 = vec![0.0; n];
    for i in 0..n {
        x3[i] = x[i] + 0.5 * h * k2[i];
    }
    let k3 = ss.xdot(&x3, input(t + 0.5 * h));

    let mut x4 = vec![0.0; n];
    for i in 0..n {
        x4[i] = x[i] + h * k3[i];
    }
    let k4 = ss.xdot(&x4, input(t + h));

    for i in 0..n {
        x[i] += h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
        if !x[i].is_finite() {
            x[i] = 0.0;
        }
    }
}

/// Un paso de Runge-Kutta de cuarto orden para un sistema no lineal arbitrario.
///
/// A diferencia de [`rk4_step`], no depende de un `StateSpace`: la derivada la
/// proporciona el cierre `f(x, t)`. Se usa para el péndulo, cuyos `sin`/`cos`
/// se sustituyen por su serie de Taylor truncada.
pub fn rk4_step_fn<F>(x: &mut [f64], t: f64, h: f64, f: F)
where
    F: Fn(&[f64], f64) -> Vec<f64>,
{
    let n = x.len();
    let k1 = f(x, t);

    let mut x2 = vec![0.0; n];
    for i in 0..n {
        x2[i] = x[i] + 0.5 * h * k1[i];
    }
    let k2 = f(&x2, t + 0.5 * h);

    let mut x3 = vec![0.0; n];
    for i in 0..n {
        x3[i] = x[i] + 0.5 * h * k2[i];
    }
    let k3 = f(&x3, t + 0.5 * h);

    let mut x4 = vec![0.0; n];
    for i in 0..n {
        x4[i] = x[i] + h * k3[i];
    }
    let k4 = f(&x4, t + h);

    for i in 0..n {
        x[i] += h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
        if !x[i].is_finite() {
            x[i] = 0.0;
        }
    }
}

// ---------------------------------------------------------------------------
// Utilidades de formato y escalas
// ---------------------------------------------------------------------------

pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "—".to_string();
    }
    let a = v.abs();
    if a < 5e-11 {
        "0".to_string()
    } else if a >= 1e5 || a < 1e-3 {
        format!("{v:.3e}")
    } else if a >= 100.0 {
        format!("{v:.2}")
    } else if a >= 10.0 {
        format!("{v:.3}")
    } else if a >= 1.0 {
        format!("{v:.4}")
    } else {
        format!("{v:.5}")
    }
}

pub fn fmt_signed(v: f64) -> String {
    if v > 0.0 {
        format!("+{}", fmt_num(v))
    } else {
        fmt_num(v)
    }
}

pub fn fmt_poly(poly: &Poly, variable: &str) -> String {
    if poly.is_zero() {
        return "0".to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    for (power, &coeff) in poly.c.iter().enumerate().rev() {
        if coeff.abs() < 1e-12 {
            continue;
        }
        let mag = fmt_num(coeff.abs());
        let term = match power {
            0 => mag.clone(),
            1 => {
                if (coeff.abs() - 1.0).abs() < 1e-10 {
                    variable.to_string()
                } else {
                    format!("{mag}·{variable}")
                }
            }
            _ => {
                let sup = superscript(power);
                if (coeff.abs() - 1.0).abs() < 1e-10 {
                    format!("{variable}{sup}")
                } else {
                    format!("{mag}·{variable}{sup}")
                }
            }
        };
        if parts.is_empty() {
            parts.push(if coeff < 0.0 {
                format!("−{term}")
            } else {
                term
            });
        } else if coeff < 0.0 {
            parts.push(format!(" − {term}"));
        } else {
            parts.push(format!(" + {term}"));
        }
    }
    if parts.is_empty() {
        "0".to_string()
    } else {
        parts.concat()
    }
}

pub fn superscript(mut n: usize) -> String {
    if n == 0 {
        return "⁰".to_string();
    }
    let digits = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let mut out = String::new();
    while n > 0 {
        out.insert(0, digits[n % 10]);
        n /= 10;
    }
    out
}

pub fn nice_ticks(min: f64, max: f64, target: usize) -> Vec<f64> {
    if !min.is_finite() || !max.is_finite() || max <= min {
        return Vec::new();
    }
    let span = max - min;
    let raw = span / target.max(2) as f64;
    let mag = 10.0_f64.powf(raw.log10().floor());
    let norm = raw / mag;
    let step = if norm <= 1.0 {
        1.0
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 2.5 {
        2.5
    } else if norm <= 5.0 {
        5.0
    } else {
        10.0
    } * mag;
    let start = (min / step).ceil() * step;
    let mut ticks = Vec::new();
    let mut v = start;
    while v <= max + step * 1e-6 && ticks.len() < 64 {
        let rounded = if step >= 1.0 {
            (v / step).round() * step
        } else {
            v
        };
        ticks.push(rounded);
        v += step;
    }
    ticks
}

pub fn wrap_angle(a: f64) -> f64 {
    let tau = 2.0 * PI;
    a.rem_euclid(tau)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quadratic_poles() {
        let p = Poly::new(vec![1.0, 2.0, 1.0]); // (s+1)^2
        let r = roots(&p);
        assert_eq!(r.len(), 2);
        assert!(r.iter().all(|z| (z.re + 1.0).abs() < 1e-8));
    }

    #[test]
    fn transfer_matches_second_order() {
        // x' = [[0,1],[-1,-2]]x + [[0],[1]]u, y=x0
        let a = Mat::new(vec![0.0, 1.0, -1.0, -2.0], 2, 2);
        let ss = StateSpace::new(a, vec![0.0, 1.0], vec![1.0, 0.0], 0.0);
        let tf = ss.transfer();
        assert!((tf.den.c[2] - 1.0).abs() < 1e-9);
        assert!((tf.den.c[1] - 2.0).abs() < 1e-9);
        assert!((tf.den.c[0] - 1.0).abs() < 1e-9);
        assert!((tf.num.c[0] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn transfer_round_trip_through_state_space() {
        let tf = TransferFunction {
            num: Poly::new(vec![1.0, 0.8]),
            den: Poly::new(vec![2.0, 3.0, 1.0]),
        };
        let ss = tf.to_state_space().expect("realización");
        let back = ss.transfer();
        let s = Complex::new(0.37, 1.1);
        let e0 = tf.eval(s);
        let e1 = back.eval(s);
        assert!((e0.re - e1.re).abs() < 1e-9);
        assert!((e0.im - e1.im).abs() < 1e-9);
    }

    #[test]
    fn proper_transfer_with_direct_term_round_trips() {
        let tf = TransferFunction {
            num: Poly::new(vec![2.0, 1.0, 3.0]),
            den: Poly::new(vec![4.0, 5.0, 1.0]),
        };
        let ss = tf.to_state_space().expect("realización");
        assert!((ss.d - 3.0).abs() < 1e-12);
        let back = ss.transfer();
        let s = Complex::new(-0.2, 2.0);
        let e0 = tf.eval(s);
        let e1 = back.eval(s);
        assert!((e0.re - e1.re).abs() < 1e-9);
        assert!((e0.im - e1.im).abs() < 1e-9);
    }
}
