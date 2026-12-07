//! Biblioteca de sensores genéricos de ingeniería.
//!
//! Solo se usan nombres técnicos genéricos y modelos lineales de primer orden
//! escritos para este proyecto. No hay logos, fotografías, datasheets ni
//! recursos de terceros, por lo que la biblioteca es original y no introduce
//! dependencias de licencia.

use crate::math::fmt_num;
use crate::systems::Lab;

/// Tipos de sensor que aparecen en la biblioteca del diagrama de bloques.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorKind {
    Ideal,
    Voltage,
    Hall,
    Encoder,
    Tachometer,
    Potentiometer,
    Lvdt,
    StrainGauge,
    Thermocouple,
    Pressure,
    Flow,
    Accelerometer,
}

impl SensorKind {
    pub const ALL: [Self; 12] = [
        Self::Ideal,
        Self::Voltage,
        Self::Hall,
        Self::Encoder,
        Self::Tachometer,
        Self::Potentiometer,
        Self::Lvdt,
        Self::StrainGauge,
        Self::Thermocouple,
        Self::Pressure,
        Self::Flow,
        Self::Accelerometer,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Ideal => "Sensor ideal",
            Self::Voltage => "Sensor de tensión",
            Self::Hall => "Sensor Hall",
            Self::Encoder => "Encoder incremental",
            Self::Tachometer => "Tacogenerador",
            Self::Potentiometer => "Potenciómetro",
            Self::Lvdt => "LVDT",
            Self::StrainGauge => "Galga extensométrica",
            Self::Thermocouple => "Termopar / RTD",
            Self::Pressure => "Transductor de presión",
            Self::Flow => "Caudalímetro",
            Self::Accelerometer => "Acelerómetro",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Self::Ideal => "IDEAL",
            Self::Voltage => "TENSIÓN",
            Self::Hall => "HALL",
            Self::Encoder => "ENCODER",
            Self::Tachometer => "TACÓMETRO",
            Self::Potentiometer => "POT.",
            Self::Lvdt => "LVDT",
            Self::StrainGauge => "GALGA",
            Self::Thermocouple => "TEMP.",
            Self::Pressure => "PRESIÓN",
            Self::Flow => "CAUDAL",
            Self::Accelerometer => "ACEL.",
        }
    }

    /// Magnitud física que mide el sensor.
    pub fn variable(self) -> &'static str {
        match self {
            Self::Ideal => "realimentación unitaria",
            Self::Voltage => "tensión",
            Self::Hall => "corriente",
            Self::Encoder => "posición angular",
            Self::Tachometer => "velocidad angular",
            Self::Potentiometer => "posición",
            Self::Lvdt => "desplazamiento",
            Self::StrainGauge => "deformación / fuerza",
            Self::Thermocouple => "temperatura",
            Self::Pressure => "presión",
            Self::Flow => "caudal",
            Self::Accelerometer => "aceleración",
        }
    }

    /// Unidad habitual de la señal acondicionada.
    pub fn output_unit(self) -> &'static str {
        match self {
            Self::Ideal => "—",
            Self::Voltage => "V",
            Self::Hall => "V",
            Self::Encoder => "pulsos",
            Self::Tachometer => "V",
            Self::Potentiometer => "V",
            Self::Lvdt => "V",
            Self::StrainGauge => "mV/V",
            Self::Thermocouple => "mV",
            Self::Pressure => "V",
            Self::Flow => "V",
            Self::Accelerometer => "V/g",
        }
    }

    pub fn model_short(self) -> &'static str {
        match self {
            Self::Ideal => "H_s(s) = 1",
            _ => "H_s(s) = K / (τs + 1)",
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Self::Ideal => {
                "Realimentación directa de la salida. Es el caso usado por el análisis de control clásico."
            }
            Self::Voltage => {
                "Divisor resistivo o amplificador de instrumentación. Mide la tensión de salida sin cargarla."
            }
            Self::Hall => {
                "Sensor de corriente por efecto Hall. Se linealiza alrededor del punto de operación."
            }
            Self::Encoder => {
                "Disco óptico con canales A/B. El modelo promedio es lineal; la cuantización depende de las ranuras."
            }
            Self::Tachometer => {
                "Dinamo pequeña acoplada al eje. La tensión es proporcional a la velocidad angular."
            }
            Self::Potentiometer => {
                "Contacto deslizante sobre una pista resistiva. Sencillo, con desgaste y ruido."
            }
            Self::Lvdt => {
                "Transformador diferencial de variación lineal. Mide desplazamiento con baja fricción."
            }
            Self::StrainGauge => {
                "Puente de galgas para deformación o fuerza. Requiere acondicionador de puente."
            }
            Self::Thermocouple => {
                "Junta de dos metales distintos o RTD. Se aproxima por una constante de tiempo térmica."
            }
            Self::Pressure => {
                "Cápsula piezorresistiva o capacitiva con electrónica de acondicionamiento."
            }
            Self::Flow => {
                "Turbina, diferencial de presión u orificio calibrado. Se linealiza en el rango de trabajo."
            }
            Self::Accelerometer => {
                "Masa sísmica con suspensión. Aquí se usa un modelo promedio de primer orden."
            }
        }
    }

    pub fn needs_dynamics(self) -> bool {
        self != Self::Ideal
    }

    pub fn recommended_for(self, lab: Lab) -> bool {
        match lab {
            Lab::Rlc => matches!(self, Self::Voltage | Self::Hall),
            Lab::Mas => {
                matches!(
                    self,
                    Self::Potentiometer | Self::Lvdt | Self::StrainGauge | Self::Accelerometer
                )
            }
            Lab::Motor => matches!(self, Self::Encoder | Self::Tachometer | Self::Hall),
            Lab::Pneumatic | Lab::Hydraulic => matches!(self, Self::Pressure | Self::Flow),
            Lab::Pendulum => matches!(self, Self::Encoder | Self::Accelerometer),
        }
    }

    pub fn default_gain(self) -> f64 {
        match self {
            Self::Ideal => 1.0,
            Self::Voltage => 1.0,
            Self::Hall => 0.15,
            Self::Encoder => 1.0,
            Self::Tachometer => 0.08,
            Self::Potentiometer => 1.0,
            Self::Lvdt => 12.0,
            Self::StrainGauge => 2.0,
            Self::Thermocouple => 0.04,
            Self::Pressure => 0.25,
            Self::Flow => 0.5,
            Self::Accelerometer => 0.1,
        }
    }

    pub fn default_tau(self) -> f64 {
        match self {
            Self::Ideal => 0.0,
            Self::Voltage => 0.0002,
            Self::Hall => 0.00005,
            Self::Encoder => 0.0001,
            Self::Tachometer => 0.002,
            Self::Potentiometer => 0.001,
            Self::Lvdt => 0.0008,
            Self::StrainGauge => 0.002,
            Self::Thermocouple => 0.8,
            Self::Pressure => 0.004,
            Self::Flow => 0.02,
            Self::Accelerometer => 0.001,
        }
    }
}

/// Sensor seleccionado para el bloque de realimentación del diagrama.
#[derive(Clone, Debug)]
pub struct SensorConfig {
    pub kind: SensorKind,
    pub gain: f64,
    pub tau: f64,
}

impl SensorConfig {
    pub fn new(kind: SensorKind) -> Self {
        Self {
            kind,
            gain: kind.default_gain(),
            tau: kind.default_tau(),
        }
    }

    pub fn default_for(lab: Lab) -> Self {
        let kind = match lab {
            Lab::Rlc => SensorKind::Voltage,
            Lab::Mas => SensorKind::Lvdt,
            Lab::Motor => SensorKind::Encoder,
            Lab::Pneumatic | Lab::Hydraulic => SensorKind::Pressure,
            Lab::Pendulum => SensorKind::Encoder,
        };
        Self::new(kind)
    }

    pub fn formula(&self) -> String {
        if !self.kind.needs_dynamics() {
            return "H_s(s) = 1".to_string();
        }
        if self.tau.abs() < 1e-9 {
            format!("H_s(s) = {}", fmt_num(self.gain))
        } else {
            format!(
                "H_s(s) = {} / ({} s + 1)",
                fmt_num(self.gain),
                fmt_num(self.tau)
            )
        }
    }

    pub fn bandwidth_hz(&self) -> Option<f64> {
        if !self.kind.needs_dynamics() || self.tau.abs() < 1e-12 {
            None
        } else {
            Some(1.0 / (2.0 * std::f64::consts::PI * self.tau.abs()))
        }
    }

    pub fn select(&mut self, kind: SensorKind) {
        if self.kind != kind {
            self.kind = kind;
            self.gain = kind.default_gain();
            self.tau = kind.default_tau();
        }
    }
}

impl Default for SensorConfig {
    fn default() -> Self {
        Self::new(SensorKind::Ideal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_lab_has_a_recommended_sensor() {
        for lab in Lab::ALL {
            let sensor = SensorConfig::default_for(lab);
            assert_ne!(sensor.kind, SensorKind::Ideal);
            assert!(sensor.kind.recommended_for(lab));
            assert!(sensor.kind.needs_dynamics());
        }
    }

    #[test]
    fn ideal_sensor_is_unity_feedback() {
        let sensor = SensorConfig::new(SensorKind::Ideal);
        assert_eq!(sensor.formula(), "H_s(s) = 1");
        assert!(sensor.bandwidth_hz().is_none());
    }

    #[test]
    fn first_order_sensor_formula_contains_gain_and_time_constant() {
        let sensor = SensorConfig::new(SensorKind::Lvdt);
        let formula = sensor.formula();
        assert!(formula.contains("H_s(s)"));
        assert!(formula.contains("s + 1"));
        assert!(sensor.bandwidth_hz().is_some());
    }
}
