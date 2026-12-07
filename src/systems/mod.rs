pub mod fluid;
pub mod mas;
pub mod motor;
pub mod pendulum;
pub mod rlc;
pub mod sensors;

use std::collections::hash_map::DefaultHasher;
use std::f64::consts::PI;
use std::hash::{Hash, Hasher};

use crate::analysis::Analysis;
use crate::control::{ControlConfig, ControlOutput, ControllerState};
use crate::math::{rk4_step, StateSpace};

/// Tiempo de muestreo inicial para la discretización Tustin.
pub const DEFAULT_TS: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lab {
    Rlc,
    Mas,
    Motor,
    Pneumatic,
    Hydraulic,
    Pendulum,
}

impl Lab {
    pub const ALL: [Self; 6] = [
        Self::Rlc,
        Self::Mas,
        Self::Motor,
        Self::Pneumatic,
        Self::Hydraulic,
        Self::Pendulum,
    ];

    pub fn title(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Rlc => "Circuito RLC",
            Self::Mas => "Masa–resorte",
            Self::Motor => "Motor DC",
            Self::Pneumatic => "Sistema neumático",
            Self::Hydraulic => "Sistema hidráulico",
            Self::Pendulum => "Péndulo",
        })
    }

    pub fn short(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Rlc => "RLC",
            Self::Mas => "M.A.S.",
            Self::Motor => "Motor",
            Self::Pneumatic => "Neumático",
            Self::Hydraulic => "Hidráulico",
            Self::Pendulum => "Péndulo",
        })
    }

    pub fn subtitle(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Rlc => "Red escalera R–L–C",
            Self::Mas => "Cadena mecánica acoplada",
            Self::Motor => "Armadura + inercia",
            Self::Pneumatic => "Aire comprimido · R–L–C",
            Self::Hydraulic => "Aceite a presión · R–L–C",
            Self::Pendulum => "Simple e invertido · Taylor",
        })
    }

    pub fn description(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Rlc => {
                "Circuito pasivo RLC. Añade células L–C y observa cómo crece el orden de la función de transferencia."
            }
            Self::Mas => {
                "Masa oscilando frente a un muro. Cada masa acoplada incorpora dos estados y eleva el orden del modelo."
            }
            Self::Motor => {
                "Motor de continua con dinámica eléctrica y mecánica. Acopla un volante flexible para excitar el eje."
            }
            Self::Pneumatic => {
                "Línea de aire comprimido con orificio, inercia del aire y acumulador. Un R–L–C fluido de segundo orden."
            }
            Self::Hydraulic => {
                "Circuito hidráulico con válvula, columna de aceite y acumulador. Un R–L–C fluido de segundo orden."
            }
            Self::Pendulum => {
                "Péndulo simple e invertido no lineales, linealizados con la serie de Taylor. Estabiliza el invertido y compara con la respuesta truncada."
            }
        })
    }

    pub fn input_name(self) -> &'static str {
        match self {
            Self::Rlc => "v_s(t)",
            Self::Mas => "F(t)",
            Self::Motor => "v_a(t)",
            Self::Pneumatic | Self::Hydraulic => "p_s(t)",
            Self::Pendulum => "τ(t)",
        }
    }

    pub fn output_name(self) -> &'static str {
        match self {
            Self::Rlc => "v_C(t)",
            Self::Mas => "x(t)",
            Self::Motor => "ω(t)",
            Self::Pneumatic | Self::Hydraulic => "p_c(t)",
            Self::Pendulum => "θ(t)",
        }
    }

    pub fn input_unit(self) -> &'static str {
        match self {
            Self::Rlc => "V",
            Self::Mas => "N",
            Self::Motor => "V",
            Self::Pneumatic | Self::Hydraulic => "bar",
            Self::Pendulum => "N·m",
        }
    }

    pub fn output_unit(self) -> &'static str {
        match self {
            Self::Rlc => "V",
            Self::Mas => "m",
            Self::Motor => "rad/s",
            Self::Pneumatic | Self::Hydraulic => "bar",
            Self::Pendulum => "rad",
        }
    }

    pub fn aux_name(self) -> &'static str {
        match self {
            Self::Rlc => "i_L(t)",
            Self::Mas => "v(t)",
            Self::Motor => "i_a(t)",
            Self::Pneumatic | Self::Hydraulic => "q(t)",
            Self::Pendulum => "θ_T(t)",
        }
    }

    pub fn aux_unit(self) -> &'static str {
        match self {
            Self::Rlc => "A",
            Self::Mas => "m/s",
            Self::Motor => "A",
            Self::Pneumatic | Self::Hydraulic => "L/min",
            Self::Pendulum => "rad",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waveform {
    Step,
    Sine,
    Square,
    Triangle,
}

impl Waveform {
    pub fn label(self) -> &'static str {
        crate::i18n::t(match self {
            Self::Step => "Escalón",
            Self::Sine => "Senoidal",
            Self::Square => "Cuadrada",
            Self::Triangle => "Triangular",
        })
    }

    pub const ALL: [Self; 4] = [Self::Step, Self::Sine, Self::Square, Self::Triangle];

    pub fn periodic(self) -> bool {
        self != Self::Step
    }
}

#[derive(Clone, Debug)]
pub struct Drive {
    pub waveform: Waveform,
    pub amplitude: f64,
    pub frequency: f64,
}

impl Drive {
    pub fn new(waveform: Waveform, amplitude: f64, frequency: f64) -> Self {
        Self {
            waveform,
            amplitude,
            frequency,
        }
    }

    pub fn value(&self, t: f64) -> f64 {
        if t < 0.0 {
            return 0.0;
        }
        let w = 2.0 * PI * self.frequency;
        let raw = match self.waveform {
            Waveform::Step => 1.0,
            Waveform::Sine => (w * t).sin(),
            Waveform::Square => {
                if (w * t).sin() >= 0.0 {
                    1.0
                } else {
                    -1.0
                }
            }
            Waveform::Triangle => (2.0 / PI) * (w * t).sin().clamp(-1.0, 1.0).asin(),
        };
        self.amplitude * raw
    }

    pub fn normalized(&self, t: f64) -> f64 {
        let a = self.amplitude;
        if a.abs() < 1e-12 {
            0.0
        } else {
            self.value(t) / a
        }
    }
}

// ---------------------------------------------------------------------------
// Trazas en vivo
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Trace {
    pub t: Vec<f64>,
    /// Referencia. En lazo abierto coincide con la excitación; en lazo cerrado
    /// está expresada en unidades de salida (valor deseado).
    pub input: Vec<f64>,
    pub output: Vec<f64>,
    /// Esfuerzo de control aplicado a la planta.
    pub effort: Vec<f64>,
    pub aux: Vec<f64>,
}

impl Trace {
    pub fn clear(&mut self) {
        self.t.clear();
        self.input.clear();
        self.output.clear();
        self.effort.clear();
        self.aux.clear();
    }

    pub fn push(&mut self, t: f64, input: f64, output: f64, effort: f64, aux: f64) {
        const MAX_POINTS: usize = 9_600; // 40 s a 240 Hz
        if self.t.len() >= MAX_POINTS {
            let drop = self.t.len() - MAX_POINTS + 1;
            self.t.drain(0..drop);
            self.input.drain(0..drop);
            self.output.drain(0..drop);
            self.effort.drain(0..drop);
            self.aux.drain(0..drop);
        }
        self.t.push(t);
        self.input.push(input);
        self.output.push(output);
        self.effort.push(effort);
        self.aux.push(aux);
    }

    pub fn len(&self) -> usize {
        self.t.len()
    }

    pub fn is_empty(&self) -> bool {
        self.t.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Núcleo de simulación
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct SimCore {
    pub time: f64,
    pub x: Vec<f64>,
    pub trace: Trace,
    pub sample_acc: f64,
    pub visual_angle: f64,
    pub steps: u64,
    pub control: ControlConfig,
    pub controller: ControllerState,
    pub last_control: ControlOutput,
}

impl SimCore {
    pub fn new(n: usize) -> Self {
        Self {
            time: 0.0,
            x: vec![0.0; n],
            trace: Trace::default(),
            sample_acc: 0.0,
            visual_angle: 0.0,
            steps: 0,
            control: ControlConfig::default(),
            controller: ControllerState::default(),
            last_control: ControlOutput::default(),
        }
    }

    pub fn reset(&mut self, n: usize) {
        self.time = 0.0;
        self.x = vec![0.0; n];
        self.trace.clear();
        self.sample_acc = 0.0;
        self.visual_angle = 0.0;
        self.steps = 0;
        self.controller.reset();
        self.last_control = ControlOutput::default();
    }

    /// Integra un paso. Devuelve `true` cuando toca muestrear la traza.
    ///
    /// `reference_scale` traduce la excitación a unidades de salida cuando el
    /// lazo está cerrado (normalmente la ganancia DC de la planta). El
    /// controlador se evalúa una vez por paso y su salida se mantiene constante
    /// durante el RK4; a 6 kHz el error de esta aproximación es despreciable.
    pub fn integrate(
        &mut self,
        ss: &StateSpace,
        drive: &Drive,
        h: f64,
        reference_scale: f64,
    ) -> bool {
        let raw_reference = drive.value(self.time);
        let reference = if self.control.is_closed_loop() {
            raw_reference * reference_scale
        } else {
            raw_reference
        };
        let output = ss.output(&self.x);
        let action = self
            .control
            .evaluate(&mut self.controller, reference, output, h);
        self.last_control = action;
        let effort = if action.effort.is_finite() {
            action.effort
        } else {
            0.0
        };
        rk4_step(ss, &mut self.x, self.time, h, |_| effort);
        self.time += h;
        self.steps += 1;
        self.sample_acc += h;
        let sample_period = 1.0 / 240.0;
        if self.sample_acc >= sample_period {
            self.sample_acc %= sample_period;
            true
        } else {
            false
        }
    }

    pub fn push_sample(&mut self, output: f64, aux: f64) {
        self.trace.push(
            self.time,
            self.last_control.reference,
            output,
            self.last_control.effort,
            aux,
        );
    }

    pub fn is_finite(&self) -> bool {
        self.x.iter().all(|v| v.is_finite() && v.abs() < 1e12)
    }
}

// ---------------------------------------------------------------------------
// Análisis cacheado
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct CachedAnalysis {
    pub analysis: Analysis,
    pub key: u64,
}

impl CachedAnalysis {
    pub fn build(ss: StateSpace, ts: f64) -> Self {
        let mut h = DefaultHasher::new();
        // La clave real la fija cada sistema; esta solo es la inicial.
        "initial".hash(&mut h);
        Self {
            analysis: Analysis::new(ss, ts),
            key: h.finish(),
        }
    }

    pub fn update_if_needed(&mut self, key: u64, ts: f64, ss: StateSpace) {
        if self.key != key {
            self.analysis = Analysis::new(ss, ts);
            self.key = key;
        }
    }
}

// ---------------------------------------------------------------------------
// Utilidades de claves de caché
// ---------------------------------------------------------------------------

pub fn key_start(tag: &str) -> DefaultHasher {
    let mut h = DefaultHasher::new();
    tag.hash(&mut h);
    h
}

pub fn key_f64(h: &mut DefaultHasher, v: f64) {
    v.to_bits().hash(h);
}

pub fn key_usize(h: &mut DefaultHasher, v: usize) {
    v.hash(h);
}

pub fn key_bool(h: &mut DefaultHasher, v: bool) {
    v.hash(h);
}

/// La excitación forma parte de la clave: cambiar amplitud, forma de onda o
/// frecuencia reinicia la simulación para mostrar la respuesta completa.
pub fn key_drive(h: &mut DefaultHasher, drive: &Drive) {
    key_usize(h, drive.waveform as usize);
    key_f64(h, drive.amplitude);
    key_f64(h, drive.frequency);
}

pub fn key_finish(h: DefaultHasher) -> u64 {
    h.finish()
}
