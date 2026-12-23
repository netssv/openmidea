use crate::config::AppConfig;
use crate::gdrive::save_gdrive;
use crate::history::HistoryStore;
use crate::theme::{card_frame, Palette};
use crate::ui_gdrive::GDriveState;
use crate::ui_splash::draw_google_logo;
use egui::{Align2, FontId, Margin, Pos2, RichText, Rounding, Sense, Stroke, Ui};
use std::path::Path;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum LoginTab {
    #[default]
    Midea,
    Google,
}

pub fn render_login_tabs(ui: &mut Ui, p: Palette, tab: &mut LoginTab) {
    let gap = 8.0;
    let w = ((ui.available_width() - gap) * 0.5).max(100.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (val, label, with_g) in [(LoginTab::Midea, "Por Midea", false), (LoginTab::Google, "Con Google", true)] {
            let active = *tab == val;
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 42.0), Sense::click());
            let fill = if active { p.accent } else { p.surface };
            let stroke = Stroke::new(1.0_f32, if active { p.accent } else { p.border });
            ui.painter().rect(rect, Rounding::same(10.0), fill, stroke);
            let col = if active { p.ink } else { p.muted };
            if with_g {
                let badge_c = Pos2::new(rect.center().x - 42.0, rect.center().y);
                ui.painter().circle_filled(badge_c, 10.5, egui::Color32::WHITE);
                draw_google_logo(ui.painter(), badge_c, 7.2);
                ui.painter().text(Pos2::new(rect.center().x + 10.0, rect.center().y), Align2::CENTER_CENTER, label, FontId::proportional(13.5), col);
            } else {
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.5), col);
            }
            if resp.clicked() { *tab = val; }
        }
    });
}

pub(crate) fn google_primary_button(ui: &mut Ui, p: Palette, label: &str, enabled: bool) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 46.0), if enabled { Sense::click() } else { Sense::hover() });
    let fill = if !enabled { p.surface_hover } else if resp.is_pointer_button_down_on() { p.ochre } else { p.accent };
    ui.painter().rect_filled(rect, Rounding::same(12.0), fill);
    let badge_c = Pos2::new(rect.left() + 26.0, rect.center().y);
    ui.painter().circle_filled(badge_c, 11.5, egui::Color32::WHITE);
    draw_google_logo(ui.painter(), badge_c, 7.8);
    ui.painter().text(Pos2::new(rect.center().x + 8.0, rect.center().y), Align2::CENTER_CENTER, label, FontId::proportional(14.0), if enabled { p.ink } else { p.muted });
    enabled && resp.clicked()
}

pub fn render_google_login_card(ui: &mut Ui, p: Palette, dir: &Path, gd: &mut GDriveState) {
    card_frame(p).inner_margin(Margin::same(18.0)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let (g_rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::hover());
            draw_google_logo(ui.painter(), g_rect.center(), 7.0);
            ui.label(RichText::new("RESTAURAR CON GOOGLE DRIVE").color(p.muted).size(11.0).strong());
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new("Recupera tu token de Midea y tu historial desde tu carpeta privada de Google Drive.")
                .color(p.muted)
                .size(12.0),
        );
        ui.add_space(12.0);
        if gd.is_connected() {
            ui.label(RichText::new("Cuenta Google conectada").color(p.sage).size(12.5).strong());
            ui.add_space(10.0);
            let lbl = if gd.is_busy() { "Restaurando..." } else { "Restaurar cuenta e historial" };
            if google_primary_button(ui, p, lbl, !gd.is_busy()) {
                gd.spawn_download();
            }
            ui.add_space(8.0);
            ui.vertical_centered(|ui| {
                if ui.link(RichText::new("Desconectar Google").color(p.muted).size(12.0)).clicked() {
                    gd.disconnect(dir);
                }
            });
        } else {
            gd.render_oauth_form(ui, p, dir, true);
        }
        let (msg, is_err) = gd.status_info();
        if !msg.is_empty() {
            ui.add_space(10.0);
            let col = if is_err { p.brick } else { p.sage };
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(msg).color(col).size(12.0));
            });
        }
    });
}

pub fn render_gdrive_card(
    ui: &mut Ui, p: Palette, dir: &Path, cfg: &AppConfig, hist: &HistoryStore, gd: &mut GDriveState,
) {
    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let (g_rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::hover());
            draw_google_logo(ui.painter(), g_rect.center(), 6.8);
            ui.label(RichText::new("SINCRONIZAR CON GOOGLE DRIVE").color(p.muted).size(11.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(if gd.open { "Ocultar" } else { "Abrir" }).clicked() { gd.open = !gd.open; }
            });
        });
        if !gd.open { return; }
        ui.add_space(6.0);
        if gd.is_connected() {
            ui.label(RichText::new("Estado: Conectado (appDataFolder privado)").color(p.sage).size(11.5));
            let mut ch = ui.checkbox(&mut gd.cfg.auto_sync, "Auto-guardar en la nube cada 5 min").changed();
            ch |= ui.checkbox(&mut gd.cfg.include_lan, "Incluir token/clave LAN (config.json)").changed();
            if ch { save_gdrive(dir, &gd.cfg); }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Subir ahora").clicked() { gd.spawn_upload(cfg, hist, true); }
                if ui.button("Restaurar").clicked() { gd.spawn_download(); }
                if ui.button("Desconectar").clicked() { gd.disconnect(dir); }
            });
        } else { gd.render_oauth_form(ui, p, dir, false); }
        let (msg, is_err) = gd.status_info();
        if !msg.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(msg).color(if is_err { p.accent } else { p.sage }).size(11.0));
        }
    });
}
