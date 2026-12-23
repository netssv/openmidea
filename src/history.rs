use crate::models::AcState;
use crate::power_est::{estimate_power_target, smooth_watts, PowerSample};
use crate::power_profile::PowerConfig;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const MAX_SAMPLES: usize = 288;
const MAX_DAYS: usize = 30;
const SAMPLE_INTERVAL_SECS: u64 = 300;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistorySample {
    pub ts: String,
    pub indoor: Option<f64>,
    pub target: f64,
    pub watts: f64,
    pub power: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailySummary {
    pub date: String,
    pub kwh: f64,
    pub runtime_secs: u64,
    pub peak_w: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryStore {
    #[serde(default)]
    pub today_date: String,
    #[serde(default)]
    pub today_kwh: f64,
    #[serde(default)]
    pub today_peak_w: f64,
    #[serde(default)]
    pub runtime_secs: u64,
    #[serde(default)]
    pub smoothed_watts: f64,
    #[serde(default)]
    pub last_sample_epoch: u64,
    #[serde(default)]
    pub samples: Vec<HistorySample>,
    #[serde(default)]
    pub daily: Vec<DailySummary>,
    #[serde(skip)]
    dirty_ticks: u32,
}

pub fn history_path() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("openmidea").join("history.json")
}

pub fn load_history() -> HistoryStore {
    let path = history_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return HistoryStore::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_history(store: &HistoryStore) {
    let path = history_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(store) {
        let _ = fs::write(path, json + "\n");
    }
}

impl HistoryStore {
    pub fn ensure_today(&mut self) {
        let today = Local::now().format("%Y-%m-%d").to_string();
        if self.today_date == today {
            return;
        }
        if !self.today_date.is_empty() && (self.today_kwh > 0.0 || self.runtime_secs > 0) {
            self.daily.push(DailySummary {
                date: self.today_date.clone(),
                kwh: self.today_kwh,
                runtime_secs: self.runtime_secs,
                peak_w: self.today_peak_w,
            });
            if self.daily.len() > MAX_DAYS {
                let drop = self.daily.len() - MAX_DAYS;
                self.daily.drain(0..drop);
            }
        }
        self.today_date = today;
        self.today_kwh = 0.0;
        self.today_peak_w = 0.0;
    }

    pub fn live_sample(&self, state: &AcState, pcfg: &PowerConfig) -> PowerSample {
        let target = estimate_power_target(state, pcfg);
        if !state.online || !state.power || self.smoothed_watts <= 0.0 {
            return target;
        }
        PowerSample {
            watts: self.smoothed_watts,
            phase: target.phase,
        }
    }

    pub fn record_tick(&mut self, state: &AcState, pcfg: &PowerConfig, elapsed_secs: u64) {
        self.ensure_today();
        if !state.online {
            return;
        }

        let target = estimate_power_target(state, pcfg);
        let watts = if state.power {
            self.runtime_secs = self.runtime_secs.saturating_add(elapsed_secs);
            let next_w = smooth_watts(
                self.smoothed_watts,
                target.watts,
                elapsed_secs as f64,
                pcfg.smoothing_secs,
            );
            self.smoothed_watts = next_w;
            if next_w > self.today_peak_w {
                self.today_peak_w = next_w;
            }
            next_w
        } else {
            self.runtime_secs = 0;
            self.smoothed_watts = 0.0;
            target.watts // standby_w included in daily energy
        };

        self.today_kwh += (watts / 1000.0) * (elapsed_secs as f64 / 3600.0);

        let now_epoch = Local::now().timestamp().max(0) as u64;
        if now_epoch.saturating_sub(self.last_sample_epoch) >= SAMPLE_INTERVAL_SECS {
            self.samples.push(HistorySample {
                ts: Local::now().format("%H:%M").to_string(),
                indoor: state.indoor_temperature,
                target: state.target_temperature,
                watts,
                power: state.power,
            });
            if self.samples.len() > MAX_SAMPLES {
                let drop = self.samples.len() - MAX_SAMPLES;
                self.samples.drain(0..drop);
            }
            self.last_sample_epoch = now_epoch;
            save_history(self);
            self.dirty_ticks = 0;
            return;
        }

        self.dirty_ticks += 1;
        if self.dirty_ticks >= 60 {
            save_history(self);
            self.dirty_ticks = 0;
        }
    }

    pub fn estimated_cost(&self, tariff_per_kwh: f64) -> f64 {
        self.today_kwh * tariff_per_kwh.max(0.0)
    }

    pub fn month_kwh(&self) -> f64 {
        let prefix = Local::now().format("%Y-%m").to_string();
        let past: f64 = self
            .daily
            .iter()
            .filter(|d| d.date.starts_with(&prefix))
            .map(|d| d.kwh)
            .sum();
        past + self.today_kwh
    }

    pub fn projected_month_kwh(&self) -> f64 {
        let prefix = Local::now().format("%Y-%m").to_string();
        let days_past = self
            .daily
            .iter()
            .filter(|d| d.date.starts_with(&prefix))
            .count();
        let denom = (days_past + 1) as f64;
        (self.month_kwh() / denom) * 30.0
    }

    pub fn runtime_label(&self) -> String {
        if self.runtime_secs == 0 {
            return "0m".to_string();
        }
        let h = self.runtime_secs / 3600;
        let m = (self.runtime_secs % 3600) / 60;
        if h > 0 { format!("{h}h {m:02}m") } else { format!("{m}m") }
    }
}
