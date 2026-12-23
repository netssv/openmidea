use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerConfig {
    #[serde(default = "default_btu")]
    pub btu_preset: u32,
    #[serde(default = "default_seer")]
    pub seer: f64,
    #[serde(default = "default_min_w")]
    pub min_w: f64,
    #[serde(default = "default_nominal_w")]
    pub nominal_w: f64,
    #[serde(default = "default_max_w")]
    pub max_w: f64,
    #[serde(default = "default_standby_w")]
    pub standby_w: f64,
    #[serde(default = "default_calibration")]
    pub calibration: f64,
    #[serde(default = "default_smoothing_secs")]
    pub smoothing_secs: u64,
}

fn default_btu() -> u32 { 12000 }
fn default_seer() -> f64 { 22.0 }
fn default_min_w() -> f64 { 125.0 }
fn default_nominal_w() -> f64 { 1010.0 }
fn default_max_w() -> f64 { 1650.0 }
fn default_standby_w() -> f64 { 1.5 }
fn default_calibration() -> f64 { 1.0 }
fn default_smoothing_secs() -> u64 { 120 }

impl Default for PowerConfig {
    fn default() -> Self {
        Self {
            btu_preset: default_btu(),
            seer: default_seer(),
            min_w: default_min_w(),
            nominal_w: default_nominal_w(),
            max_w: default_max_w(),
            standby_w: default_standby_w(),
            calibration: default_calibration(),
            smoothing_secs: default_smoothing_secs(),
        }
    }
}

impl PowerConfig {
    /// Apply standard inverter wattage curve for a given BTU class, scaled by SEER.
    pub fn apply_btu_preset(&mut self, btu: u32) {
        let (min_w, nom_w, max_w) = match btu {
            9000 => (100.0, 760.0, 1250.0),
            12000 => (125.0, 1010.0, 1650.0),
            18000 => (210.0, 1580.0, 2350.0),
            24000 => (290.0, 2150.0, 3100.0),
            _ => (125.0, 1010.0, 1650.0),
        };
        self.btu_preset = btu;
        self.min_w = min_w;
        self.nominal_w = nom_w;
        self.max_w = max_w;
    }

    /// Relative efficiency factor anchored at SEER 22 (lower SEER => higher draw).
    pub fn seer_factor(&self) -> f64 {
        let s = self.seer.clamp(10.0, 32.0);
        (22.0 / s).clamp(0.68, 1.85)
    }

    pub fn effective_calibration(&self) -> f64 {
        self.calibration.clamp(0.50, 1.50) * self.seer_factor()
    }
}
