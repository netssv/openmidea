use crate::power_profile::PowerConfig;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Es,
    En,
}

impl Default for Lang {
    fn default() -> Self {
        Self::Es
    }
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Self::Es => "ES",
            Self::En => "EN",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Es => Self::En,
            Self::En => Self::Es,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Matte,
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::Matte
    }
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Matte => "Grafito",
            Self::Light => "Claro",
            Self::Dark => "Oscuro",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanCredentials {
    #[serde(default = "default_ip")]
    pub ip: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub token_hex: String,
    #[serde(default)]
    pub key_hex: String,
}

fn default_ip() -> String {
    "192.168.68.54".into()
}
fn default_port() -> u16 {
    6444
}

impl Default for LanCredentials {
    fn default() -> Self {
        Self {
            ip: default_ip(),
            port: default_port(),
            device_id: String::new(),
            token_hex: String::new(),
            key_hex: String::new(),
        }
    }
}

impl LanCredentials {
    pub fn is_complete(&self) -> bool {
        !self.ip.trim().is_empty()
            && self.port > 0
            && self.token_hex.trim().len() >= 64
            && self.key_hex.trim().len() >= 64
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub lang: Lang,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default = "default_tariff")]
    pub tariff_per_kwh: f64,
    #[serde(default = "default_currency")]
    pub currency: String,
    #[serde(default)]
    pub demo_mode: bool,
    #[serde(default = "default_poll")]
    pub poll_secs: u64,
    #[serde(default)]
    pub auto_off_enabled: bool,
    #[serde(default = "default_auto_off")]
    pub auto_off_mins: u32,
    #[serde(default = "default_sound")]
    pub sound: bool,
    #[serde(default)]
    pub sleep_target_epoch: Option<i64>,
    #[serde(default)]
    pub power: PowerConfig,
    #[serde(default)]
    pub lan: LanCredentials,
}

fn default_tariff() -> f64 {
    0.15
}
fn default_currency() -> String {
    "$".into()
}
fn default_poll() -> u64 {
    15
}
fn default_auto_off() -> u32 {
    480
}
fn default_sound() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            lang: Lang::Es,
            theme: ThemeMode::Matte,
            tariff_per_kwh: default_tariff(),
            currency: default_currency(),
            demo_mode: true,
            poll_secs: default_poll(),
            auto_off_enabled: false,
            auto_off_mins: default_auto_off(),
            sound: default_sound(),
            sleep_target_epoch: None,
            power: PowerConfig::default(),
            lan: LanCredentials::default(),
        }
    }
}

pub fn data_dir(android_dir: Option<PathBuf>) -> PathBuf {
    if let Some(p) = android_dir {
        return p;
    }
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("openmidea-apk")
}

pub fn load_config(dir: &std::path::Path) -> AppConfig {
    let path = dir.join("config.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(dir: &std::path::Path, cfg: &AppConfig) {
    let _ = fs::create_dir_all(dir);
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(dir.join("config.json"), json + "\n");
    }
}
