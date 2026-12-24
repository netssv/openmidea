use crate::config::AppConfig;
use crate::history::HistoryStore;
use crate::models::AcState;
use crate::power_est::PowerPhase;
use gtk::prelude::*;

pub struct TelemetryWidgets {
    pub card: gtk::Box,
    pub v_led_sound: gtk::Label,
    pub v_delta: gtk::Label,
    pub v_profile: gtk::Label,
    pub v_range: gtk::Label,
    pub v_eff: gtk::Label,
    pub v_power: gtk::Label,
    pub v_today: gtk::Label,
    pub v_month: gtk::Label,
    pub v_net: gtk::Label,
    pub v_id: gtk::Label,
    pub v_sync: gtk::Label,
    pub v_comp: gtk::Label,
    pub v_coils: gtk::Label,
    pub v_diag: gtk::Label,
}

fn add_row(grid: &gtk::Grid, row: i32, key: &str) -> gtk::Label {
    let k = gtk::Label::new(Some(key));
    k.set_halign(gtk::Align::Start);
    k.style_context().add_class("midea-tech-k");
    let v = gtk::Label::new(Some("--"));
    v.set_halign(gtk::Align::End);
    v.style_context().add_class("midea-tech-v");
    v.set_hexpand(true);
    grid.attach(&k, 0, row, 1, 1);
    grid.attach(&v, 1, row, 1, 1);
    v
}

pub fn build_telemetry_card() -> TelemetryWidgets {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
    card.style_context().add_class("midea-card");
    let header = gtk::Label::new(Some("DATOS TÉCNICOS"));
    header.set_halign(gtk::Align::Start);
    header.style_context().add_class("midea-kicker");
    card.pack_start(&header, false, false, 0);

    let grid = gtk::Grid::new();
    grid.set_column_spacing(8);
    grid.set_row_spacing(3);
    grid.set_hexpand(true);

    let v_led_sound = add_row(&grid, 0, "LED / Sonido");
    let v_delta = add_row(&grid, 1, "Δ INT − SET");
    let v_profile = add_row(&grid, 2, "Perfil activo");
    let v_range = add_row(&grid, 3, "Rango / Antihielo");
    let v_eff = add_row(&grid, 4, "Impacto GEAR/ECO");
    let v_power = add_row(&grid, 5, "Consumo est.");
    let v_today = add_row(&grid, 6, "Hoy (est. / pico)");
    let v_month = add_row(&grid, 7, "Mes (acum. / proy.)");
    let v_net = add_row(&grid, 8, "Red LAN");
    let v_id = add_row(&grid, 9, "ID · Protocolo");
    let v_sync = add_row(&grid, 10, "Sincronización");
    let v_comp = add_row(&grid, 11, "Compresor");
    let v_coils = add_row(&grid, 12, "Bobinas / RPM");
    let v_diag = add_row(&grid, 13, "Diagnóstico");
    card.pack_start(&grid, false, false, 0);

    TelemetryWidgets {
        card, v_led_sound, v_delta, v_profile, v_range, v_eff,
        v_power, v_today, v_month, v_net, v_id, v_sync, v_comp, v_coils, v_diag,
    }
}

pub fn update_telemetry(tw: &TelemetryWidgets, s: &AcState, cfg: &AppConfig, hist: &HistoryStore) {
    let led = if s.display_on { "ON" } else { "OFF" };
    let snd = if s.sound { "ON" } else { "OFF" };
    tw.v_led_sound.set_text(&format!("LED {led} · SND {snd}"));
    let led_ctx = tw.v_led_sound.style_context();
    led_ctx.remove_class("midea-tech-ok");
    if s.display_on { led_ctx.add_class("midea-tech-ok"); }

    let delta_txt = s.indoor_temperature.map_or("--".to_string(), |i| format!("{:+.1}°C", i - s.target_temperature));
    tw.v_delta.set_text(&delta_txt);

    let mode_s = match s.mode.as_str() { "auto" => "AUTO", "cool" => "FRÍO", "dry" => "SECO", "fan" => "VENT.", o => o };
    let fan_s = match s.fan_speed.as_str() { "silent" => "SIL.", "low" => "BAJO", "medium" => "MED.", "high" => "ALTO", "max" => "MAX", _ => "AUTO" };
    let swing_s = match s.swing_mode.as_str() { "horizontal" => "HOR.", "vertical" => "VER.", "both" => "AMBOS", _ => "NO" };
    let gear_s = match s.rate_select { 50 => "G50%", 75 => "G75%", _ => "G100%" };
    let eco_s = if s.eco { " · ECO" } else { "" };
    tw.v_profile.set_text(&format!("{mode_s} · {fan_s} · {swing_s} · {gear_s}{eco_s}"));

    let freeze = if s.freeze_protection { "ON" } else { "OFF" };
    let r_txt = format!("{:.0}–{:.0}°C", s.min_temp, s.max_temp);
    tw.v_range.set_text(&format!("{r_txt} · {freeze}"));

    let eff_ctx = tw.v_eff.style_context();
    eff_ctx.remove_class("midea-tech-ok");
    let eff_txt = if s.eco && s.rate_select < 100 {
        eff_ctx.add_class("midea-tech-ok");
        format!("ECO + comp. máx. {}%", s.rate_select)
    } else if s.eco {
        eff_ctx.add_class("midea-tech-ok");
        "ECO · modula ≥24°C".to_string()
    } else if s.rate_select < 100 {
        eff_ctx.add_class("midea-tech-ok");
        format!("GEAR · comp. máx. {}%", s.rate_select)
    } else {
        format!("{r_txt} · potencia 100%")
    };
    tw.v_eff.set_text(&eff_txt);

    let p_ctx = tw.v_power.style_context();
    p_ctx.remove_class("midea-tech-ok");
    p_ctx.remove_class("midea-tech-warn");
    let sample = hist.live_sample(s, &cfg.power);
    match sample.phase {
        PowerPhase::Offline => tw.v_power.set_text("--"),
        PowerPhase::Standby => tw.v_power.set_text(&format!("Standby · ~{:.1} W", sample.watts)),
        _ => {
            if sample.watts <= 280.0 || s.eco || s.rate_select < 100 {
                p_ctx.add_class("midea-tech-ok");
            } else if sample.watts >= 950.0 {
                p_ctx.add_class("midea-tech-warn");
            }
            tw.v_power.set_text(&format!(
                "~{:.0} W · {:.2} kWh/h · {}",
                sample.watts, sample.kwh_per_hour(), sample.phase.label()
            ));
        }
    }

    let cost = hist.estimated_cost(cfg.tariff_per_kwh);
    tw.v_today.set_text(&format!(
        "{:.2} kWh · {}{cost:.2} · {} · p{:.0}W",
        hist.today_kwh, cfg.currency_symbol, hist.runtime_label(), hist.today_peak_w
    ));
    let m_kwh = hist.month_kwh();
    let proj_kwh = hist.projected_month_kwh();
    let proj_cost = proj_kwh * cfg.tariff_per_kwh.max(0.0);
    tw.v_month.set_text(&format!(
        "{m_kwh:.1} kWh · ~{proj_kwh:.0} kWh ({}{proj_cost:.2})",
        cfg.currency_symbol
    ));

    tw.v_net.set_text(&format!("{}:{}", s.ip, s.port));
    let short_id = if s.device_id.is_empty() { "--" } else { s.device_id.as_str() };
    tw.v_id.set_text(&format!("{short_id} · V3 {}", s.udpid_endian));
    let lat = s.sync_ms.map_or("-- ms".to_string(), |ms| format!("{ms} ms"));
    tw.v_sync.set_text(&format!("{} · {lat} · c/{}s", s.updated_at, cfg.poll_interval_secs));

    let comp_txt = match (s.compressor_freq_hz, s.compressor_current_a, s.compressor_voltage_v) {
        (Some(hz), Some(a), Some(v)) => format!("{hz} Hz · {a} A · {v} V"),
        (Some(hz), Some(a), None) => format!("{hz} Hz · {a} A"),
        (Some(hz), None, None) => format!("{hz} Hz"),
        _ => "Sin telemetría".into(),
    };
    tw.v_comp.set_text(&comp_txt);
    let in_c = s.indoor_coil_temp.map_or("--".into(), |v| format!("{v:.1}°"));
    let out_c = s.outdoor_coil_temp.map_or("--".into(), |v| format!("{v:.1}°"));
    let rpm = s.indoor_fan_rpm.map_or("--".into(), |r| format!("{r} RPM"));
    tw.v_coils.set_text(&format!("INT {in_c} · EXT {out_c} · {rpm}"));

    let d_ctx = tw.v_diag.style_context();
    d_ctx.remove_class("midea-tech-ok");
    d_ctx.remove_class("midea-tech-warn");
    if !s.online {
        tw.v_diag.set_text("SIN CONEXIÓN");
        d_ctx.add_class("midea-tech-warn");
    } else if s.error_code > 0 {
        tw.v_diag.set_text(&format!("Código {}", s.error_code));
        d_ctx.add_class("midea-tech-warn");
    } else {
        tw.v_diag.set_text("OK");
        d_ctx.add_class("midea-tech-ok");
    }
}
