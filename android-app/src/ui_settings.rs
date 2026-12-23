use crate::config::{AppConfig, ThemeMode};
use crate::i18n::{theme_label, tr};
use crate::theme::{card_frame, Palette};
use egui::{Align2, DragValue, FontId, RichText, Rounding, Sense, TextEdit, Ui};

pub struct SettingsAction {
    pub save: bool,
    pub reconnect: bool,
    pub theme_changed: bool,
    pub open_login: bool,
}

fn centered_button(ui: &mut Ui, label: &str, fill: egui::Color32, txt: egui::Color32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), Sense::click());
    ui.painter().rect_filled(rect, Rounding::same(10.0), fill);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(14.0), txt);
    resp.clicked()
}

pub fn render_settings_view(ui: &mut Ui, p: Palette, cfg: &mut AppConfig) -> SettingsAction {
    let mut act = SettingsAction {
        save: false,
        reconnect: false,
        theme_changed: false,
        open_login: false,
    };

    card_frame(p).show(ui, |ui| {
        let lang = cfg.lang;
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new(tr(lang, "CUENTA MIDEA", "MIDEA ACCOUNT")).color(p.muted).size(11.0).strong());
        ui.add_space(4.0);
        let status = if cfg.lan.is_complete() && !cfg.demo_mode {
            format!("{} · {}", tr(lang, "Vinculado", "Linked"), cfg.lan.ip)
        } else {
            tr(lang, "Sin vincular (modo demo)", "Unlinked (demo mode)").into()
        };
        let status_col = if cfg.lan.is_complete() && !cfg.demo_mode { p.sage } else { p.ochre };
        ui.label(RichText::new(status).color(status_col).size(13.0));
        ui.add_space(8.0);
        let btn_lbl = if cfg.lan.is_complete() && !cfg.demo_mode {
            tr(lang, "Cambiar cuenta Midea", "Switch Midea account")
        } else {
            tr(lang, "Iniciar sesión con Midea", "Sign in with Midea")
        };
        if centered_button(ui, btn_lbl, p.accent, p.accent_ink) {
            act.open_login = true;
        }
    });

    ui.add_space(8.0);

    card_frame(p).show(ui, |ui| {
        let lang = cfg.lang;
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new(tr(lang, "APARIENCIA Y TARIFA", "APPEARANCE & RATE")).color(p.muted).size(11.0).strong());
        ui.add_space(4.0);
        let modes = [
            (ThemeMode::Matte, egui::Color32::from_rgb(0x5d, 0x9c, 0x92)),
            (ThemeMode::Light, egui::Color32::from_rgb(0xf2, 0xf0, 0xe8)),
            (ThemeMode::Dark, egui::Color32::from_rgb(0xd9, 0x6b, 0x38)),
        ];
        let gap = 6.0;
        let w = ((ui.available_width() - gap * 2.0) / 3.0).max(68.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (mode, swatch) in modes {
                let active = cfg.theme == mode;
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 40.0), Sense::click());
                let fill = if active { p.accent } else { p.bg };
                let txt_col = if active { p.accent_ink } else { p.ink };
                ui.painter().rect_filled(rect, Rounding::same(10.0), fill);
                let dot = egui::pos2(rect.left() + 14.0, rect.center().y);
                ui.painter().circle_filled(dot, 6.0, swatch);
                ui.painter().circle_stroke(dot, 6.0, egui::Stroke::new(1.0_f32, txt_col.gamma_multiply(0.55)));
                ui.painter().text(
                    egui::pos2(rect.left() + 26.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    theme_label(lang, mode),
                    FontId::proportional(12.5),
                    txt_col,
                );
                if resp.clicked() && !active {
                    cfg.theme = mode;
                    act.theme_changed = true;
                    act.save = true;
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tr(lang, "Moneda:", "Currency:"));
            ui.add(TextEdit::singleline(&mut cfg.currency).desired_width(48.0));
            ui.label(tr(lang, "Tarifa/kWh:", "Rate/kWh:"));
            ui.add(DragValue::new(&mut cfg.tariff_per_kwh).speed(0.01).range(0.0..=5.0));
        });
    });

    ui.add_space(8.0);

    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new("PERFIL DEL EQUIPO Y CONSUMO MANUAL").color(p.muted).size(11.0).strong());
        ui.add_space(2.0);
        ui.label(RichText::new("Presets rápidos (o ajusta cada valor manualmente):").color(p.muted).size(11.5));
        ui.horizontal_wrapped(|ui| {
            for (btu, lbl) in [
                (11500u32, "MSAG-12 (placa)"),
                (9000, "9k BTU"),
                (12000, "12k BTU"),
                (18000, "18k BTU"),
                (24000, "24k BTU"),
            ] {
                if ui.selectable_label(cfg.power.btu_preset == btu, lbl).clicked() {
                    cfg.power.apply_btu_preset(btu);
                    act.save = true;
                }
            }
        });
        ui.add_space(4.0);
        let mut changed = false;
        egui::Grid::new("power_tune").num_columns(2).spacing([14.0, 6.0]).show(ui, |ui| {
            ui.label("Modelo");
            changed |= ui.add(TextEdit::singleline(&mut cfg.power.model_name).desired_width(140.0)).changed();
            ui.end_row();
            ui.label("SEER");
            changed |= ui.add(DragValue::new(&mut cfg.power.seer).speed(0.5).range(10.0..=32.0)).changed();
            ui.end_row();
            ui.label("Mín. (W)");
            changed |= ui.add(DragValue::new(&mut cfg.power.min_w).speed(5.0).range(40.0..=1000.0)).changed();
            ui.end_row();
            ui.label("Nominal (W)");
            changed |= ui.add(DragValue::new(&mut cfg.power.nominal_w).speed(10.0).range(200.0..=4000.0)).changed();
            ui.end_row();
            ui.label("Máx. / Turbo (W)");
            changed |= ui.add(DragValue::new(&mut cfg.power.max_w).speed(10.0).range(400.0..=5000.0)).changed();
            ui.end_row();
            ui.label("Corriente nom. (A)");
            changed |= ui.add(DragValue::new(&mut cfg.power.nominal_a).speed(0.1).range(1.0..=30.0)).changed();
            ui.end_row();
            ui.label("Corriente máx. (A)");
            changed |= ui.add(DragValue::new(&mut cfg.power.max_a).speed(0.1).range(1.0..=40.0)).changed();
            ui.end_row();
            ui.label("Voltaje red (V)");
            changed |= ui.add(DragValue::new(&mut cfg.power.voltage_v).speed(1.0).range(100.0..=260.0)).changed();
            ui.end_row();
            ui.label("Standby (W)");
            changed |= ui.add(DragValue::new(&mut cfg.power.standby_w).speed(0.1).range(0.0..=20.0)).changed();
            ui.end_row();
            ui.label("Factor ajuste");
            changed |= ui.add(DragValue::new(&mut cfg.power.calibration).speed(0.01).range(0.5..=1.5)).changed();
            ui.end_row();
            ui.label("Suavizado (s)");
            changed |= ui.add(DragValue::new(&mut cfg.power.smoothing_secs).speed(5).range(0..=600)).changed();
            ui.end_row();
        });
        if changed {
            cfg.power.btu_preset = 0; // Mark as manual override.
            act.save = true;
        }
        ui.add_space(6.0);
        if centered_button(ui, "Restablecer a placa MSAG-12CFN1CA", p.surface_hover, p.ink) {
            cfg.power.apply_btu_preset(11500);
            act.save = true;
        }
    });

    ui.add_space(8.0);

    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new(tr(cfg.lang, "CONEXIÓN LAN MANUAL", "MANUAL LAN CONNECTION")).color(p.muted).size(11.0).strong());
        if ui.checkbox(&mut cfg.demo_mode, tr(cfg.lang, "Usar modo demo (sin conexión LAN)", "Use demo mode (no LAN)")).changed() {
            act.save = true;
            act.reconnect = true;
        }
        let field_w = (ui.available_width() - 96.0).max(140.0);
        egui::Grid::new("lan_creds").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("IP AC"); ui.add(TextEdit::singleline(&mut cfg.lan.ip).desired_width(field_w)); ui.end_row();
            ui.label("Puerto"); ui.add(DragValue::new(&mut cfg.lan.port).range(1..=65535)); ui.end_row();
            ui.label("Device ID"); ui.add(TextEdit::singleline(&mut cfg.lan.device_id).desired_width(field_w)); ui.end_row();
            ui.label("Token"); ui.add(TextEdit::singleline(&mut cfg.lan.token_hex).password(true).desired_width(field_w)); ui.end_row();
            ui.label("Key"); ui.add(TextEdit::singleline(&mut cfg.lan.key_hex).password(true).desired_width(field_w)); ui.end_row();
        });
        ui.add_space(8.0);
        if centered_button(ui, tr(cfg.lang, "Guardar y conectar", "Save & connect"), p.surface_hover, p.ink) {
            act.save = true;
            act.reconnect = true;
        }
    });

    act
}
