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
    pub vertical_swing_angle: u8,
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

fn default_ip() -> String { "192.168.68.54".to_string() }
fn default_port() -> u16 { 6444 }
fn default_endian() -> String { "big".to_string() }
fn default_min_temp() -> f64 { 16.0 }
fn default_max_temp() -> f64 { 30.0 }
fn default_temp() -> f64 { 23.0 }
fn default_mode() -> String { "cool".to_string() }
fn default_fan() -> String { "auto".to_string() }
fn default_swing() -> String { "off".to_string() }
fn default_rate() -> u8 { 100 }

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
            vertical_swing_angle: 0,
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
}

impl AcState {
    pub fn merge_grace(&mut self, next: AcState) {
        self.online = next.online;
        self.ip = next.ip;
        self.port = next.port;
        self.device_id = next.device_id;
        self.udpid_endian = next.udpid_endian;
        self.sync_ms = next.sync_ms;
        self.min_temp = next.min_temp;
        self.max_temp = next.max_temp;
        self.freeze_protection = next.freeze_protection;
        self.indoor_temperature = next.indoor_temperature;
        self.outdoor_temperature = next.outdoor_temperature;
        self.updated_at = next.updated_at;
        self.error_code = next.error_code;
        self.compressor_freq_hz = next.compressor_freq_hz;
        self.compressor_current_a = next.compressor_current_a;
        self.compressor_voltage_v = next.compressor_voltage_v;
        self.indoor_coil_temp = next.indoor_coil_temp;
        self.outdoor_coil_temp = next.outdoor_coil_temp;
        self.discharge_temp = next.discharge_temp;
        self.indoor_fan_rpm = next.indoor_fan_rpm;
        self.outdoor_fan_rpm = next.outdoor_fan_rpm;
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
                if self.power { format!("{:.0}°", self.target_temperature) } else { "OFF".to_string() }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum WorkerCmd {
    Refresh,
    Set(Vec<(String, String)>),
}
