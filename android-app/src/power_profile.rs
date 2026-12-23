use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerConfig {
    #[serde(default = "default_preset")]
    pub btu_preset: u32,
    #[serde(default = "default_model")]
    pub model_name: String,
    #[serde(default = "default_seer")]
    pub seer: f64,
    #[serde(default = "default_min_w")]
    pub min_w: f64,
    #[serde(default = "default_nominal_w")]
    pub nominal_w: f64,
    #[serde(default = "default_max_w")]
    pub max_w: f64,
    #[serde(default = "default_nominal_a")]
    pub nominal_a: f64,
    #[serde(default = "default_max_a")]
    pub max_a: f64,
    #[serde(default = "default_voltage_v")]
    pub voltage_v: f64,
    #[serde(default = "default_standby_w")]
    pub standby_w: f64,
    #[serde(default = "default_calibration")]
    pub calibration: f64,
    #[serde(default = "default_smoothing_secs")]
    pub smoothing_secs: u64,
}

fn default_preset() -> u32 { 11500 }
fn default_model() -> String { "MSAG-12CFN1CA".into() }
fn default_seer() -> f64 { 22.0 }
fn default_min_w() -> f64 { 220.0 }
fn default_nominal_w() -> f64 { 960.0 }
fn default_max_w() -> f64 { 2200.0 }
fn default_nominal_a() -> f64 { 7.0 }
fn default_max_a() -> f64 { 13.5 }
fn default_voltage_v() -> f64 { 220.0 }
fn default_standby_w() -> f64 { 1.5 }
fn default_calibration() -> f64 { 1.0 }
fn default_smoothing_secs() -> u64 { 120 }

impl Default for PowerConfig {
    fn default() -> Self {
        Self {
            btu_preset: default_preset(),
            model_name: default_model(),
            seer: default_seer(),
            min_w: default_min_w(),
            nominal_w: default_nominal_w(),
            max_w: default_max_w(),
            nominal_a: default_nominal_a(),
            max_a: default_max_a(),
            voltage_v: default_voltage_v(),
            standby_w: default_standby_w(),
            calibration: default_calibration(),
            smoothing_secs: default_smoothing_secs(),
        }
    }
}

impl PowerConfig {
    pub fn apply_btu_preset(&mut self, btu: u32) {
        let (model, min_w, nom_w, max_w, nom_a, max_a, v) = match btu {
            // Exact nameplate for Midea MSAG-12CFN1CA / MOX1-12CFN1CA (3370 W cooling, R410A).
            11500 => ("MSAG-12CFN1CA", 220.0, 960.0, 2200.0, 7.0, 13.5, 220.0),
            9000 => ("9000 BTU", 180.0, 760.0, 1250.0, 4.2, 7.5, 220.0),
            12000 => ("12000 BTU", 220.0, 1010.0, 1650.0, 5.5, 9.5, 220.0),
            18000 => ("18000 BTU", 320.0, 1580.0, 2350.0, 8.2, 13.0, 220.0),
            24000 => ("24000 BTU", 420.0, 2150.0, 3100.0, 11.0, 16.5, 220.0),
            _ => ("Manual", self.min_w, self.nominal_w, self.max_w, self.nominal_a, self.max_a, self.voltage_v),
        };
        self.btu_preset = btu;
        self.model_name = model.into();
        self.min_w = min_w;
        self.nominal_w = nom_w;
        self.max_w = max_w;
        self.nominal_a = nom_a;
        self.max_a = max_a;
        self.voltage_v = v;
    }

    pub fn seer_factor(&self) -> f64 {
        let s = self.seer.clamp(10.0, 32.0);
        (22.0 / s).clamp(0.68, 1.85)
    }

    pub fn effective_calibration(&self) -> f64 {
        self.calibration.clamp(0.50, 1.50) * self.seer_factor()
    }
}
