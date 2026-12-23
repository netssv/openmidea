use crate::history::HistoryStore;
use crate::models::AcState;
use crate::power_est::PowerSample;
use crate::power_profile::PowerConfig;
use crate::theme::{card_frame, Palette};
use egui::{RichText, Ui};

const FILTER_INTERVAL_HOURS: f64 = 120.0;

fn electrical_alerts(st: &AcState, pcfg: &PowerConfig) -> Vec<(String, bool)> {
    let mut alerts = Vec::new();
    if let Some(a) = st.compressor_current_a {
        let af = a as f64;
        if af >= pcfg.max_a * 0.90 {
            alerts.push((format!("Corriente crítica: {a} A (máx. placa {:.1} A)", pcfg.max_a), true));
        } else if af > pcfg.nominal_a {
            alerts.push((format!("Corriente sobre nominal: {a} A (nom. {:.1} A)", pcfg.nominal_a), false));
        }
    }
    if let Some(v) = st.compressor_voltage_v {
        if v < 198 || v > 245 {
            alerts.push((format!("Voltaje fuera de rango (208–230 V): {v} V"), true));
        }
    }
    alerts
}

fn eer_label(st: &AcState, pcfg: &PowerConfig, sample: PowerSample) -> String {
    if !st.power || sample.watts < 60.0 {
        return "--".into();
    }
    let cooling_w = if pcfg.btu_preset == 11500 {
        3370.0
    } else if pcfg.btu_preset > 0 {
        (pcfg.btu_preset as f64) * 0.293
    } else {
        pcfg.nominal_w * 3.51
    };
    let design_eer = cooling_w / pcfg.nominal_w.max(100.0);
    let pct = ((pcfg.nominal_w / sample.watts.max(100.0)) * 100.0).clamp(0.0, 250.0);
    format!("{design_eer:.2} diseño · carga {pct:.0}% inv.")
}

fn filter_status(hist: &HistoryStore) -> (String, bool) {
    let total_h = (hist.learned.active_secs as f64) / 3600.0;
    let rem = (FILTER_INTERVAL_HOURS - (total_h % FILTER_INTERVAL_HOURS)).max(0.0);
    if total_h >= FILTER_INTERVAL_HOURS {
        (format!("Limpieza recomendada ({total_h:.1} h acum.)"), true)
    } else {
        (format!("{total_h:.1} h / {FILTER_INTERVAL_HOURS:.0} h (faltan {rem:.0} h)"), false)
    }
}

pub fn render_status_tab(
    ui: &mut Ui,
    p: Palette,
    st: &AcState,
    hist: &HistoryStore,
    pcfg: &PowerConfig,
    sample: PowerSample,
) {
    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new("DIAGNÓSTICO Y ESTADO").color(p.muted).size(11.0).strong());
        let comp_str = match (st.compressor_freq_hz, st.compressor_current_a, st.compressor_voltage_v) {
            (Some(hz), Some(a), Some(v)) => format!("{hz} Hz · {a} A · {v} V"),
            (Some(hz), _, _) => format!("{hz} Hz"),
            _ => "Sin telemetría".into(),
        };
        let coil_str = match (st.indoor_coil_temp, st.outdoor_coil_temp) {
            (Some(t2), Some(t3)) => format!("{t2:.1} °C / {t3:.1} °C"),
            _ => "--".into(),
        };
        let fan_rpm_str = match (st.indoor_fan_rpm, st.outdoor_fan_rpm) {
            (Some(i), Some(o)) => format!("{i} / {o} RPM"),
            (Some(i), None) => format!("{i} RPM int."),
            (None, Some(o)) => format!("{o} RPM ext."),
            _ => "--".into(),
        };
        let pwr_src = if sample.from_telemetry { "telemetría" } else { "modelo" };
        let (flt_txt, flt_warn) = filter_status(hist);
        let rows = [
            ("Modelo", pcfg.model_name.clone()),
            ("Estado", if st.demo_mode { "DEMO LOCAL".into() } else if st.online { "LAN ONLINE".into() } else { "OFFLINE".into() }),
            ("Dirección", format!("{}:{}", st.ip, st.port)),
            ("Latencia", st.sync_ms.map(|m| format!("{m} ms")).unwrap_or_else(|| "--".into())),
            ("Interior", st.indoor_temperature.map(|t| format!("{t:.1} °C")).unwrap_or_else(|| "--".into())),
            ("Exterior", st.outdoor_temperature.map(|t| format!("{t:.1} °C")).unwrap_or_else(|| "--".into())),
            ("Compresor", comp_str),
            ("Serpentín int./ext.", coil_str),
            ("Descarga (TP)", st.discharge_temp.map(|t| format!("{t} °C")).unwrap_or_else(|| "--".into())),
            ("Vent. int./ext.", fan_rpm_str),
            ("Potencia est.", format!("{:.0} W ({}, {pwr_src})", sample.watts, sample.phase.label())),
            ("Eficiencia (EER)", eer_label(st, pcfg, sample)),
            ("Filtro (120 h)", flt_txt),
            ("Tiempo encendido", hist.runtime_label()),
            ("Código de error", if st.error_code == 0 { "Ninguno (0)".into() } else { format!("E{}", st.error_code) }),
            ("Actualizado", st.updated_at.clone()),
        ];
        egui::Grid::new("status_grid").num_columns(2).spacing([14.0, 7.0]).show(ui, |ui| {
            for (k, v) in rows {
                ui.label(RichText::new(k).color(p.muted).size(12.5));
                let col = if k.starts_with("Filtro") && flt_warn { p.ochre } else { p.ink };
                ui.label(RichText::new(v).color(col).size(12.5).strong());
                ui.end_row();
            }
        });
        let alerts = electrical_alerts(st, pcfg);
        if !alerts.is_empty() {
            ui.add_space(6.0);
            for (msg, critical) in alerts {
                let col = if critical { p.brick } else { p.ochre };
                ui.label(RichText::new(format!("⚠ {msg}")).color(col).size(12.0).strong());
            }
        }
        if let Some(err) = &st.error {
            ui.add_space(6.0);
            ui.label(RichText::new(err).color(p.brick).size(12.0));
        }
    });
}
