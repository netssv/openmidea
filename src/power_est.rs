use crate::models::AcState;
use crate::power_profile::PowerConfig;
use crate::power_telemetry::{estimate_from_telemetry, extras_watts, indoor_fan_watts};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerPhase {
    Offline,
    Standby,
    Fan,
    Cycling,
    Modulating,
    Dry,
    Turbo,
}

impl PowerPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Offline => "OFFLINE",
            Self::Standby => "Standby",
            Self::Fan => "Vent.",
            Self::Cycling => "Ciclado",
            Self::Modulating => "Mod.",
            Self::Dry => "Seco",
            Self::Turbo => "Turbo",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PowerSample {
    pub watts: f64,
    pub phase: PowerPhase,
    pub from_telemetry: bool,
}

impl PowerSample {
    pub fn kwh_per_hour(&self) -> f64 {
        self.watts / 1000.0
    }
}

pub fn estimate_power_target(state: &AcState, pcfg: &PowerConfig) -> PowerSample {
    if !state.online {
        return PowerSample { watts: 0.0, phase: PowerPhase::Offline, from_telemetry: false };
    }
    if !state.power {
        return PowerSample {
            watts: pcfg.standby_w.clamp(0.0, 20.0),
            phase: PowerPhase::Standby,
            from_telemetry: false,
        };
    }

    let fan_w = indoor_fan_watts(state);
    let aux_w = extras_watts(state);
    if state.mode == "fan" {
        return PowerSample {
            watts: (fan_w + aux_w) * pcfg.calibration.clamp(0.50, 1.50),
            phase: PowerPhase::Fan,
            from_telemetry: state.indoor_fan_rpm.is_some(),
        };
    }

    // Prefer real hardware telemetry from Group 1 when available.
    if let Some(freq_hz) = state.compressor_freq_hz {
        return estimate_from_telemetry(freq_hz, state, pcfg, fan_w, aux_w);
    }

    // Fallback model when Group 1 telemetry is unavailable.
    let delta = state
        .indoor_temperature
        .map(|indoor| indoor - state.target_temperature)
        .unwrap_or(0.5);

    if delta <= -1.5 && !state.turbo {
        return PowerSample {
            watts: (fan_w + aux_w + 15.0) * pcfg.calibration.clamp(0.50, 1.50),
            phase: PowerPhase::Cycling,
            from_telemetry: false,
        };
    }

    let ext_factor = state
        .outdoor_temperature
        .map(|ext| (1.0 + (ext - state.target_temperature - 4.0) * 0.03).clamp(0.82, 1.25))
        .unwrap_or(1.0);

    let load_ratio = if delta <= 0.5 {
        0.08 + ((delta + 1.5) / 2.0) * 0.24
    } else if delta <= 2.5 {
        0.32 + ((delta - 0.5) / 2.0) * 0.63
    } else {
        1.0
    };

    let (base_max, mode_scale, phase) = if state.turbo {
        (pcfg.max_w, 1.0, PowerPhase::Turbo)
    } else if state.mode == "dry" {
        (pcfg.nominal_w, 0.42, PowerPhase::Dry)
    } else if state.mode == "auto" {
        (pcfg.nominal_w, 0.90, PowerPhase::Modulating)
    } else {
        (pcfg.nominal_w, 1.0, PowerPhase::Modulating)
    };

    let gear_cap = if state.turbo { 1.0 } else { match state.rate_select { 50 => 0.50, 75 => 0.75, _ => 1.0 } };
    let min_comp = (pcfg.min_w - fan_w).max(120.0);
    let max_comp = (base_max - fan_w).max(min_comp);
    let raw_comp = min_comp + (max_comp - min_comp) * load_ratio * mode_scale * ext_factor;
    let capped_comp = raw_comp.min(max_comp * gear_cap).max(min_comp);
    let eco_comp = if state.eco && !state.turbo { min_comp + (capped_comp - min_comp) * 0.78 } else { capped_comp };

    PowerSample {
        watts: (fan_w + aux_w + eco_comp * pcfg.effective_calibration()).max(0.0),
        phase,
        from_telemetry: false,
    }
}

pub fn smooth_watts(prev_w: f64, target_w: f64, dt_secs: f64, tau_secs: u64) -> f64 {
    if tau_secs == 0 || prev_w <= 0.0 || target_w <= 20.0 {
        return target_w;
    }
    let alpha = 1.0 - (-dt_secs / (tau_secs as f64)).exp();
    prev_w + (target_w - prev_w) * alpha
}
