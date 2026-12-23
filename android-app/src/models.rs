use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcState {
    pub online: bool,
    pub demo_mode: bool,
    pub ip: String,
    pub port: u16,
    pub device_id: String,
    pub sync_ms: Option<u64>,
    pub min_temp: f64,
    pub max_temp: f64,
    pub freeze_protection: bool,
    pub power: bool,
    pub target_temperature: f64,
    pub indoor_temperature: Option<f64>,
    pub outdoor_temperature: Option<f64>,
    pub mode: String,
    pub fan_speed: String,
    pub swing_mode: String,
    #[serde(default)]
    pub vertical_swing_angle: u8,
    pub eco: bool,
    pub rate_select: u8,
    pub turbo: bool,
    pub breeze_away: bool,
    pub purifier: bool,
    pub display_on: bool,
    pub sound: bool,
    pub error_code: i32,
    pub error: Option<String>,
    pub updated_at: String,
    #[serde(default)]
    pub compressor_freq_hz: Option<u8>,
    #[serde(default)]
    pub compressor_current_a: Option<u8>,
    #[serde(default)]
    pub compressor_voltage_v: Option<u8>,
    #[serde(default)]
    pub indoor_coil_temp: Option<f64>,
    #[serde(default)]
    pub outdoor_coil_temp: Option<f64>,
    #[serde(default)]
    pub discharge_temp: Option<u8>,
    #[serde(default)]
    pub indoor_fan_rpm: Option<u16>,
    #[serde(default)]
    pub outdoor_fan_rpm: Option<u16>,
}

impl Default for AcState {
    fn default() -> Self {
        Self::sample_demo()
    }
}

impl AcState {
    pub fn sample_demo() -> Self {
        Self {
            online: true,
            demo_mode: true,
            ip: "192.168.68.54".into(),
            port: 6444,
            device_id: String::new(),
            sync_ms: Some(42),
            min_temp: 16.0,
            max_temp: 30.0,
            freeze_protection: false,
            power: true,
            target_temperature: 23.0,
            indoor_temperature: Some(24.5),
            outdoor_temperature: Some(27.0),
            mode: "cool".into(),
            fan_speed: "auto".into(),
            swing_mode: "vertical".into(),
            vertical_swing_angle: 0,
            eco: false,
            rate_select: 100,
            turbo: false,
            breeze_away: false,
            purifier: false,
            display_on: true,
            sound: true,
            error_code: 0,
            error: None,
            updated_at: "Demo".into(),
            compressor_freq_hz: None,
            compressor_current_a: None,
            compressor_voltage_v: None,
            indoor_coil_temp: None,
            outdoor_coil_temp: None,
            discharge_temp: None,
            indoor_fan_rpm: None,
            outdoor_fan_rpm: None,
        }
    }

    pub fn apply_kv(&mut self, key: &str, val: &str) {
        let on = matches!(val, "1" | "true" | "on" | "yes");
        match key {
            "power" => self.power = on,
            "target_temperature" => {
                if let Ok(t) = val.parse::<f64>() {
                    self.target_temperature = (t * 2.0).round() / 2.0;
                    self.target_temperature =
                        self.target_temperature.clamp(self.min_temp, self.max_temp);
                }
            }
            "mode" => self.mode = val.to_string(),
            "fan_speed" => self.fan_speed = val.to_string(),
            "swing_mode" => self.swing_mode = val.to_string(),
            "vertical_swing_angle" => {
                if let Ok(a) = val.parse::<u8>() {
                    self.vertical_swing_angle = a;
                }
            }
            "eco" => self.eco = on,
            "rate_select" => {
                if let Ok(r) = val.parse::<u8>() {
                    self.rate_select = r;
                }
            }
            "turbo" => self.turbo = on,
            "breeze_away" => self.breeze_away = on,
            "purifier" => self.purifier = on,
            "display_on" => self.display_on = on,
            "toggle_display" => self.display_on = !self.display_on,
            "sound" => self.sound = on,
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
pub enum WorkerCmd {
    Refresh,
    Set(Vec<(String, String)>),
}
