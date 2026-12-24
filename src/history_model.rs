use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailySummary {
    pub date: String,
    pub kwh: f64,
    pub runtime_secs: u64,
    pub peak_w: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LearnedProfile {
    /// Total active telemetry-backed seconds observed across all days.
    #[serde(default)]
    pub telemetry_secs: u64,
    /// Total active seconds observed (with or without telemetry).
    #[serde(default)]
    pub active_secs: u64,
    /// Weighted sum of watts * secs while compressor is running (for running average).
    #[serde(default)]
    pub watts_sec_sum: f64,
    /// Weighted sum of freq_hz * secs while telemetry is present.
    #[serde(default)]
    pub freq_sec_sum: f64,
    /// Number of real hardware telemetry snapshots recorded.
    #[serde(default)]
    pub sample_count: u64,
    /// Observed max watts ever recorded.
    #[serde(default)]
    pub max_observed_w: f64,
    /// Observed min active watts (> 80 W) while compressor runs.
    #[serde(default)]
    pub min_observed_w: f64,
}

impl LearnedProfile {
    pub fn avg_watts(&self) -> Option<f64> {
        if self.active_secs >= 10 {
            Some(self.watts_sec_sum / self.active_secs as f64)
        } else {
            None
        }
    }

    pub fn avg_freq_hz(&self) -> Option<f64> {
        if self.telemetry_secs >= 10 {
            Some(self.freq_sec_sum / self.telemetry_secs as f64)
        } else {
            None
        }
    }

    pub fn confidence_label(&self) -> &'static str {
        let mins = self.telemetry_secs / 60;
        if mins >= 24 * 60 {
            "Alta (24h+ reales)"
        } else if mins >= 60 {
            "Media (1h+ real)"
        } else if self.telemetry_secs > 0 {
            "Inicial (recolectando)"
        } else {
            "Sin datos reales aún"
        }
    }
}
