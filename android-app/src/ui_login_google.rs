use crate::theme::{card_frame, Palette};
use crate::ui_gdrive::GDriveState;
use egui::{Align2, FontId, Margin, RichText, Rounding, Sense, Stroke, Ui};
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
        for (val, label) in [(LoginTab::Midea, "Por Midea"), (LoginTab::Google, "Con Google")] {
            let active = *tab == val;
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 40.0), Sense::click());
            let fill = if active { p.accent } else { p.surface };
            let stroke = Stroke::new(1.0_f32, if active { p.accent } else { p.border });
            ui.painter().rect(rect, Rounding::same(10.0), fill, stroke);
            let col = if active { p.ink } else { p.muted };
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.5), col);
            if resp.clicked() { *tab = val; }
        }
    });
}

fn google_primary_button(ui: &mut Ui, p: Palette, label: &str, enabled: bool) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 46.0), if enabled { Sense::click() } else { Sense::hover() });
    let fill = if !enabled { p.surface_hover } else if resp.is_pointer_button_down_on() { p.ochre } else { p.accent };
    ui.painter().rect_filled(rect, Rounding::same(12.0), fill);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(14.5), if enabled { p.ink } else { p.muted });
    enabled && resp.clicked()
}

pub fn render_google_login_card(ui: &mut Ui, p: Palette, dir: &Path, gd: &mut GDriveState) {
    card_frame(p).inner_margin(Margin::same(18.0)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new("RESTAURAR CON GOOGLE DRIVE").color(p.muted).size(11.0).strong());
        ui.add_space(4.0);
        ui.label(
            RichText::new("Recupera tu token de Midea y tu historial desde tu carpeta privada de Google Drive.")
                .color(p.muted)
                .size(12.0),
        );
        ui.add_space(12.0);
        if gd.cfg.is_connected() {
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
