use crate::power_profile::PowerConfig;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomScene {
    pub name: String,
    #[serde(default = "yes")]
    pub power: bool,
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default = "default_temp")]
    pub target_temp: f64,
    #[serde(default = "default_gear")]
    pub rate_select: u8,
    #[serde(default = "default_fan")]
    pub fan_speed: String,
    #[serde(default)]
    pub eco: bool,
    #[serde(default)]
    pub turbo: bool,
    #[serde(default)]
    pub breeze_away: bool,
    #[serde(default)]
    pub purifier: bool,
    #[serde(default = "yes")]
    pub display_on: bool,
    #[serde(default = "yes")]
    pub sound: bool,
}

fn yes() -> bool { true }
fn default_mode() -> String { "cool".into() }
fn default_temp() -> f64 { 25.0 }
fn default_gear() -> u8 { 75 }
fn default_fan() -> String { "auto".into() }

impl Default for CustomScene {
    fn default() -> Self {
        Self {
            name: "Mi escena".into(),
            power: true,
            mode: default_mode(),
            target_temp: default_temp(),
            rate_select: default_gear(),
            fan_speed: default_fan(),
            eco: false,
            turbo: false,
            breeze_away: false,
            purifier: false,
            display_on: true,
            sound: true,
        }
    }
}

impl CustomScene {
    pub fn to_batch(&self) -> Vec<(String, String)> {
        if !self.power {
            return vec![("power".into(), "false".into())];
        }
        vec![
            ("power".into(), "true".into()),
            ("mode".into(), self.mode.clone()),
            ("target_temperature".into(), format!("{:.1}", self.target_temp)),
            ("fan_speed".into(), self.fan_speed.clone()),
            ("rate_select".into(), self.rate_select.to_string()),
            ("eco".into(), self.eco.to_string()),
            ("turbo".into(), self.turbo.to_string()),
            ("breeze_away".into(), self.breeze_away.to_string()),
            ("purifier".into(), self.purifier.to_string()),
            ("display_on".into(), self.display_on.to_string()),
            ("sound".into(), self.sound.to_string()),
        ]
    }

    pub fn summary(&self) -> String {
        if !self.power {
            return "Apagar equipo (standby)".into();
        }
        let m = match self.mode.as_str() {
            "cool" => "Frío",
            "dry" => "Seco",
            "fan" => "Vent.",
            _ => "Auto",
        };
        let f = match self.fan_speed.as_str() {
            "silent" => "Silencio",
            "low" => "Bajo",
            "medium" => "Medio",
            "high" => "Alto",
            _ => "Auto",
        };
        let mut s = format!("{m} {:.0}° · Gear {}% · {f}", self.target_temp, self.rate_select);
        if self.eco { s.push_str(" · ECO"); }
        if self.turbo { s.push_str(" · Turbo"); }
        if self.breeze_away { s.push_str(" · Breeze"); }
        if self.purifier { s.push_str(" · Ion"); }
        if !self.display_on { s.push_str(" · LED off"); }
        s
    }
}

pub struct SceneMetrics {
    pub avg_w: f64,
    pub kj_h: f64,
    pub kwh_8h: f64,
    pub cop: f64,
    pub saturated: bool,
    pub note: &'static str,
}

/// Estimates steady-state power, kJ/h, COP and Gear saturation for El Salvador climate.
pub fn estimate_scene(s: &CustomScene, pcfg: &PowerConfig, t_out: f64) -> SceneMetrics {
    if !s.power {
        let w = pcfg.standby_w.clamp(0.0, 20.0);
        return SceneMetrics {
            avg_w: w, kj_h: w * 3.6, kwh_8h: w * 8.0 / 1000.0,
            cop: 0.0, saturated: false, note: "En espera (mínimo consumo)",
        };
    }
    if s.mode == "fan" {
        let w = match s.fan_speed.as_str() {
            "silent" => 18.0, "low" => 24.0, "medium" => 31.0, "high" => 38.0, _ => 28.0,
        };
        return SceneMetrics {
            avg_w: w, kj_h: w * 3.6, kwh_8h: w * 8.0 / 1000.0,
            cop: 0.0, saturated: false, note: "Solo ventilación (sin enfriar)",
        };
    }

    let q_design = (pcfg.btu_preset as f64) / 3.41214;
    let cop_nom = (q_design / pcfg.nominal_w.max(200.0)).clamp(2.5, 5.0);
    let (lat_w, sol_w) = if t_out <= 25.0 { (260.0, 0.0) }
        else if t_out <= 29.0 { (360.0, 450.0) }
        else { (450.0, 850.0) };
    let dt = (t_out - s.target_temp).max(0.5);
    let load_w = 115.0 * dt + 240.0 + lat_w + sol_w;
    let cop_eff = (cop_nom * (1.0 + 0.022 * (35.0 - t_out)) * (1.0 - 0.025 * (27.0 - s.target_temp)))
        .clamp(2.4, 4.6);

    let gear = if s.turbo { 100.0 } else { s.rate_select as f64 };
    let p_cap_w = pcfg.nominal_w * (gear / 100.0) * if s.eco && !s.turbo { 0.88 } else { 1.0 };
    let q_cap_w = (p_cap_w - 24.0).max(120.0) * cop_eff;
    let (avg_w, saturated) = if load_w > q_cap_w {
        (p_cap_w, true)
    } else {
        ((load_w / cop_eff) + 24.0, false)
    };
    let note = if saturated {
        "Tope Gear: puede no alcanzar la temp. meta"
    } else if s.target_temp >= 25.0 && s.target_temp <= 26.5 {
        "Óptimo confort + eficiencia (El Salvador)"
    } else if s.target_temp >= 27.0 {
        "Máximo ahorro (sensación tibia)"
    } else {
        "Mayor frío (+8–10% gasto por °C)"
    };
    SceneMetrics {
        avg_w,
        kj_h: avg_w * 3.6,
        kwh_8h: avg_w * 8.0 / 1000.0,
        cop: cop_eff,
        saturated,
        note,
    }
}

pub fn load_scenes(dir: &Path) -> Vec<CustomScene> {
    fs::read_to_string(dir.join("scenes.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_scenes(dir: &Path, scenes: &[CustomScene]) {
    let _ = fs::create_dir_all(dir);
    if let Ok(json) = serde_json::to_string_pretty(scenes) {
        let _ = fs::write(dir.join("scenes.json"), json + "\n");
    }
}
