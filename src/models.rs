use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcState {
    #[serde(default)]
    pub online: bool,
    #[serde(default = "default_ip")]
    pub ip: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub device_id: String,
    #[serde(default = "default_endian")]
    pub udpid_endian: String,
    #[serde(default)]
    pub sync_ms: Option<u64>,
    #[serde(default = "default_min_temp")]
    pub min_temp: f64,
    #[serde(default = "default_max_temp")]
    pub max_temp: f64,
    #[serde(default)]
    pub freeze_protection: bool,
    #[serde(default)]
    pub power: bool,
    #[serde(default = "default_temp")]
    pub target_temperature: f64,
    #[serde(default)]
    pub indoor_temperature: Option<f64>,
    #[serde(default)]
    pub outdoor_temperature: Option<f64>,
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default = "default_fan")]
    pub fan_speed: String,
    #[serde(default = "default_swing")]
    pub swing_mode: String,
    #[serde(default)]
    pub eco: bool,
    #[serde(default = "default_rate")]
    pub rate_select: u8,
    #[serde(default)]
    pub turbo: bool,
    #[serde(default)]
    pub breeze_away: bool,
    #[serde(default)]
    pub purifier: bool,
    #[serde(default)]
    pub display_on: bool,
    #[serde(default)]
    pub sound: bool,
    #[serde(default)]
    pub error_code: i32,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub updated_at: String,
}

fn default_ip() -> String {
    "192.168.68.54".to_string()
}

fn default_port() -> u16 {
    6444
}

fn default_endian() -> String {
    "big".to_string()
}

fn default_min_temp() -> f64 {
    16.0
}

fn default_max_temp() -> f64 {
    30.0
}

fn default_temp() -> f64 {
    23.0
}

fn default_mode() -> String {
    "cool".to_string()
}

fn default_fan() -> String {
    "auto".to_string()
}

fn default_swing() -> String {
    "off".to_string()
}

fn default_rate() -> u8 {
    100
}

impl Default for AcState {
    fn default() -> Self {
        Self {
            online: false,
            ip: default_ip(),
            port: default_port(),
            device_id: String::new(),
            udpid_endian: default_endian(),
            sync_ms: None,
            min_temp: default_min_temp(),
            max_temp: default_max_temp(),
            freeze_protection: false,
            power: false,
            target_temperature: 23.0,
            indoor_temperature: None,
            outdoor_temperature: None,
            mode: default_mode(),
            fan_speed: default_fan(),
            swing_mode: default_swing(),
            eco: false,
            rate_select: default_rate(),
            turbo: false,
            breeze_away: false,
            purifier: false,
            display_on: false,
            sound: false,
            error_code: 0,
            error: None,
            updated_at: "--:--:--".to_string(),
        }
    }
}

impl AcState {
    pub fn sample_for_preview() -> Self {
        Self {
            online: true,
            ip: "192.168.68.54".to_string(),
            port: 6444,
            device_id: "150633096133232".to_string(),
            udpid_endian: "big".to_string(),
            sync_ms: Some(1180),
            min_temp: 16.0,
            max_temp: 30.0,
            freeze_protection: false,
            power: true,
            target_temperature: 23.0,
            indoor_temperature: Some(24.2),
            outdoor_temperature: Some(24.6),
            mode: "cool".to_string(),
            fan_speed: "high".to_string(),
            swing_mode: "vertical".to_string(),
            eco: false,
            rate_select: 100,
            turbo: false,
            breeze_away: false,
            purifier: false,
            display_on: false,
            sound: false,
            error_code: 29,
            error: None,
            updated_at: "23:21:04".to_string(),
        }
    }

    pub fn tray_label(&self) -> String {
        if !self.online {
            return "--".to_string();
        }
        match (self.indoor_temperature, self.outdoor_temperature) {
            (Some(ind), Some(out)) => format!("{ind:.0}°/{out:.0}°"),
            (Some(ind), None) => format!("{ind:.0}°/--"),
            (None, Some(out)) => format!("--/{out:.0}°"),
            (None, None) => {
                if self.power {
                    format!("{:.0}°", self.target_temperature)
                } else {
                    "OFF".to_string()
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum WorkerCmd {
    Refresh,
    Set(Vec<(String, String)>),
}
