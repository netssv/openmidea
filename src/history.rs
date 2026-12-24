pub use crate::history_model::{DailySummary, LearnedProfile};
use crate::models::AcState;
use crate::power_est::{estimate_power_target, smooth_watts, PowerSample};
use crate::power_profile::PowerConfig;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const MAX_DAYS: usize = 30;
const SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryStore {
    #[serde(default)]
    pub schema_version: u32,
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
    pub daily: Vec<DailySummary>,
    #[serde(default)]
    pub learned: LearnedProfile,
    #[serde(skip)]
    last_sample_ts: i64,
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
    let mut store: HistoryStore = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    if store.schema_version < SCHEMA_VERSION {
        store = HistoryStore {
            schema_version: SCHEMA_VERSION,
            today_date: Local::now().format("%Y-%m-%d").to_string(),
            ..Default::default()
        };
        save_history(&store);
    }
    store.ensure_today();
    store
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
                self.daily.drain(0..self.daily.len() - MAX_DAYS);
            }
        }
        self.today_date = today;
        self.today_kwh = 0.0;
        self.today_peak_w = 0.0;
        self.schema_version = SCHEMA_VERSION;
    }

    pub fn live_sample(&self, state: &AcState, pcfg: &PowerConfig) -> PowerSample {
        let target = estimate_power_target(state, pcfg);
        if !state.online || !state.power || self.smoothed_watts <= 0.0 {
            return target;
        }
        PowerSample {
            watts: self.smoothed_watts,
            phase: target.phase,
            from_telemetry: target.from_telemetry,
        }
    }

    pub fn tick(&mut self, state: &AcState, pcfg: &PowerConfig) {
        self.record_tick(state, pcfg, 1.0);
        self.dirty_ticks = self.dirty_ticks.saturating_add(1);
        if self.dirty_ticks >= 30 {
            self.dirty_ticks = 0;
            save_history(self);
        }
    }

    pub fn record_tick(&mut self, state: &AcState, pcfg: &PowerConfig, elapsed_secs: f64) {
        self.ensure_today();
        if !state.online || elapsed_secs <= 0.0 {
            return;
        }
        let dt = elapsed_secs.min(60.0);
        let target = estimate_power_target(state, pcfg);
        let watts = if state.power {
            self.runtime_secs = self.runtime_secs.saturating_add(dt as u64);
            let next_w = smooth_watts(self.smoothed_watts, target.watts, dt, pcfg.smoothing_secs);
            self.smoothed_watts = next_w;
            if next_w > self.today_peak_w { self.today_peak_w = next_w; }

            let lp = &mut self.learned;
            lp.active_secs = lp.active_secs.saturating_add(dt as u64);
            lp.watts_sec_sum += next_w * dt;
            if next_w > lp.max_observed_w { lp.max_observed_w = next_w; }
            if next_w > 80.0 && (lp.min_observed_w <= 0.0 || next_w < lp.min_observed_w) {
                lp.min_observed_w = next_w;
            }
            if let Some(hz) = state.compressor_freq_hz {
                lp.telemetry_secs = lp.telemetry_secs.saturating_add(dt as u64);
                lp.freq_sec_sum += (hz as f64) * dt;
                let now_ts = Local::now().timestamp();
                if now_ts - self.last_sample_ts >= 15 {
                    lp.sample_count = lp.sample_count.saturating_add(1);
                    self.last_sample_ts = now_ts;
                }
            }
            next_w
        } else {
            self.runtime_secs = 0;
            self.smoothed_watts = 0.0;
            target.watts
        };
        self.today_kwh += (watts / 1000.0) * (dt / 3600.0);
    }

    pub fn month_kwh(&self) -> f64 {
        let prefix = Local::now().format("%Y-%m").to_string();
        let past: f64 = self.daily.iter().filter(|d| d.date.starts_with(&prefix)).map(|d| d.kwh).sum();
        past + self.today_kwh
    }

    pub fn projected_month_kwh(&self) -> f64 {
        let prefix = Local::now().format("%Y-%m").to_string();
        let days_past = self.daily.iter().filter(|d| d.date.starts_with(&prefix)).count();
        (self.month_kwh() / ((days_past + 1) as f64)) * 30.0
    }

    pub fn estimated_cost(&self, tariff_per_kwh: f64) -> f64 {
        self.today_kwh * tariff_per_kwh.max(0.0)
    }

    pub fn runtime_label(&self) -> String {
        let h = self.runtime_secs / 3600;
        let m = (self.runtime_secs % 3600) / 60;
        if h > 0 { format!("{h}h {m:02}m") } else { format!("{m}m") }
    }

    pub fn to_export_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| format!("Error al serializar: {e}"))
    }

    pub fn import_from_json(&mut self, raw: &str) -> Result<String, String> {
        let mut parsed: HistoryStore =
            serde_json::from_str(raw.trim()).map_err(|e| format!("JSON inválido: {e}"))?;
        if parsed.schema_version < SCHEMA_VERSION {
            return Err(format!("Versión de esquema incompatible ({}).", parsed.schema_version));
        }
        parsed.ensure_today();
        let days = parsed.daily.len();
        let samples = parsed.learned.sample_count;
        *self = parsed;
        Ok(format!("Importados {days} día(s) y {samples} muestras reales."))
    }
}
