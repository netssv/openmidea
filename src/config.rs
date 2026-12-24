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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenePreset {
    pub id: String,
    pub label: String,
    pub mode: String,
    pub target_temperature: f64,
    pub fan_speed: String,
    pub swing_mode: String,
    pub eco: bool,
    pub rate_select: u8,
    pub turbo: bool,
}

impl ScenePreset {
    pub fn defaults() -> Vec<Self> {
        vec![
            Self {
                id: "noche".into(), label: "NOCHE".into(), mode: "cool".into(),
                target_temperature: 25.0, fan_speed: "silent".into(), swing_mode: "off".into(),
                eco: true, rate_select: 50, turbo: false,
            },
            Self {
                id: "trabajo".into(), label: "TRABAJO".into(), mode: "cool".into(),
                target_temperature: 23.0, fan_speed: "low".into(), swing_mode: "vertical".into(),
                eco: true, rate_select: 75, turbo: false,
            },
            Self {
                id: "ahorro".into(), label: "AHORRO".into(), mode: "cool".into(),
                target_temperature: 24.0, fan_speed: "auto".into(), swing_mode: "off".into(),
                eco: true, rate_select: 50, turbo: false,
            },
            Self {
                id: "frio".into(), label: "FRÍO".into(), mode: "cool".into(),
                target_temperature: 20.0, fan_speed: "max".into(), swing_mode: "both".into(),
                eco: false, rate_select: 100, turbo: true,
            },
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum WindowAnchor {
    TopLeft, TopCenter, #[default] TopRight,
    CenterLeft, Center, CenterRight,
    BottomLeft, BottomCenter, BottomRight, Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub lang: Lang,
    #[serde(default = "default_theme")]
    pub theme: ThemeMode,
    #[serde(default = "default_device_name")]
    pub device_name: String,
    #[serde(default = "default_poll_secs")]
    pub poll_interval_secs: u64,
    #[serde(default = "default_true")]
    pub show_extras: bool,
    #[serde(default = "default_true")]
    pub show_outdoor: bool,
    #[serde(default = "default_true")]
    pub show_scenes: bool,
    #[serde(default)]
    pub close_on_focus_out: bool,
    #[serde(default)]
    pub auto_off_enabled: bool,
    #[serde(default)]
    pub auto_off_mins: u64,
    #[serde(default = "default_true")]
    pub sound: bool,
    #[serde(default)]
    pub sleep_target_epoch: Option<i64>,
    #[serde(default = "default_tariff")]
    pub tariff_per_kwh: f64,
    #[serde(default = "default_currency")]
    pub currency_symbol: String,
    #[serde(default = "ScenePreset::defaults")]
    pub scenes: Vec<ScenePreset>,
    #[serde(default)]
    pub power: PowerConfig,
    #[serde(default)]
    pub window_anchor: WindowAnchor,
    #[serde(default)]
    pub window_x: Option<i32>,
    #[serde(default)]
    pub window_y: Option<i32>,
}

fn default_theme() -> ThemeMode { ThemeMode::Matte }
fn default_device_name() -> String { "Luchinas".to_string() }
fn default_poll_secs() -> u64 { 15 }
fn default_true() -> bool { true }
fn default_tariff() -> f64 { 0.15 }
fn default_currency() -> String { "$".to_string() }

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            lang: Lang::Es,
            theme: default_theme(),
            device_name: default_device_name(),
            poll_interval_secs: default_poll_secs(),
            show_extras: true,
            show_outdoor: true,
            show_scenes: true,
            close_on_focus_out: false,
            auto_off_enabled: false,
            auto_off_mins: 0,
            sound: true,
            sleep_target_epoch: None,
            tariff_per_kwh: default_tariff(),
            currency_symbol: default_currency(),
            scenes: ScenePreset::defaults(),
            power: PowerConfig::default(),
            window_anchor: WindowAnchor::default(),
            window_x: None,
            window_y: None,
        }
    }
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("openmidea").join("config.json")
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppConfig::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_config(cfg: &AppConfig) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, json + "\n");
    }
}
