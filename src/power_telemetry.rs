use crate::models::AcState;
use crate::power_est::{PowerPhase, PowerSample};
use crate::power_profile::PowerConfig;

pub fn indoor_fan_watts(state: &AcState) -> f64 {
    if let Some(rpm) = state.indoor_fan_rpm {
        // DC indoor blower scales roughly linearly from ~12 W (500 RPM) to ~45 W (1350 RPM).
        return (8.0 + (rpm as f64) * 0.025).clamp(12.0, 50.0);
    }
    match state.fan_speed.as_str() {
        "silent" => 18.0,
        "low" => 24.0,
        "medium" => 31.0,
        "high" => 38.0,
        "max" => 46.0,
        _ => 30.0,
    }
}

pub fn outdoor_fan_watts(state: &AcState) -> f64 {
    match state.outdoor_fan_rpm {
        Some(0) => 0.0,
        Some(rpm) => (12.0 + (rpm as f64) * 0.045).clamp(15.0, 65.0),
        None => 28.0,
    }
}

pub fn extras_watts(state: &AcState) -> f64 {
    let mut w = 0.0;
    if state.purifier { w += 4.0; }
    if state.display_on { w += 1.0; }
    w
}

/// Uses Midea Group 1 real hardware telemetry (Hz, Amps, Volts) when available.
pub fn estimate_from_telemetry(
    freq_hz: u8,
    state: &AcState,
    pcfg: &PowerConfig,
    fan_w: f64,
    aux_w: f64,
) -> PowerSample {
    let cal = pcfg.calibration.clamp(0.50, 1.50);
    if freq_hz == 0 {
        return PowerSample {
            watts: (fan_w + aux_w + pcfg.standby_w.clamp(0.0, 15.0)) * cal,
            phase: PowerPhase::Cycling,
            from_telemetry: true,
        };
    }

    let out_fan_w = outdoor_fan_watts(state);
    // Midea 12k BTU inverter curve: ~12 Hz floor -> ~60 Hz nominal -> ~90 Hz max.
    let f = freq_hz as f64;
    let min_comp = (pcfg.min_w - fan_w - out_fan_w).max(120.0);
    let nom_comp = (pcfg.nominal_w - fan_w - out_fan_w).max(min_comp + 200.0);
    let max_comp = (pcfg.max_w - fan_w - out_fan_w).max(nom_comp + 150.0);

    let curve_comp = if f <= 12.0 {
        min_comp
    } else if f <= 60.0 {
        min_comp + (nom_comp - min_comp) * ((f - 12.0) / 48.0).powf(1.15)
    } else {
        nom_comp + (max_comp - nom_comp) * ((f - 60.0) / 30.0).clamp(0.0, 1.0)
    };

    // Blend with measured V*I*PF when outdoor unit reports integer amps > 0.
    // Note: Group 1 current is quantized to 1 A steps, so we softly blend (35%).
    let comp_w = match (state.compressor_voltage_v, state.compressor_current_a) {
        (Some(v), Some(a)) if v > 80 && a > 0 => {
            let pf = if f < 25.0 { 0.85 } else if f < 50.0 { 0.92 } else { 0.96 };
            let vi_est = (v as f64) * (a as f64) * pf;
            let lo = (vi_est - (v as f64) * 0.45).max(min_comp * 0.75);
            let hi = vi_est + (v as f64) * 0.45;
            (curve_comp * 0.65 + vi_est * 0.35).clamp(lo, hi)
        }
        _ => curve_comp,
    };

    let phase = if state.turbo || f >= 68.0 {
        PowerPhase::Turbo
    } else if state.mode == "dry" {
        PowerPhase::Dry
    } else {
        PowerPhase::Modulating
    };

    PowerSample {
        watts: (fan_w + out_fan_w + aux_w + comp_w * pcfg.effective_calibration()).max(0.0),
        phase,
        from_telemetry: true,
    }
}
