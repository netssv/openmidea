use crate::midea_cloud::{CloudDevice, CloudSession};
use crate::theme::{card_frame, Palette};
use crate::ui_gdrive::GDriveState;
use crate::ui_login_google::{render_google_login_card, render_login_tabs, LoginTab};
use egui::{Align, Align2, FontId, Layout, Margin, RichText, Rounding, Sense, Stroke, TextEdit, Ui};
use std::path::Path;

#[derive(Default)]
pub struct LoginForm {
    pub tab: LoginTab,
    pub email: String,
    pub password: String,
    pub show_password: bool,
    pub manual_ip: String,
    pub status: String,
    pub status_ok: bool,
    pub busy: bool,
    pub session: Option<CloudSession>,
}

pub enum LoginAction {
    None,
    Submit,
    PickDevice { device: CloudDevice, ip: String },
    UseDemo,
    OpenManual,
    ResetSession,
}

fn primary_button(ui: &mut Ui, p: Palette, label: &str, enabled: bool) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 48.0), if enabled { Sense::click() } else { Sense::hover() });
    let fill = if !enabled {
        p.surface_hover
    } else if resp.is_pointer_button_down_on() {
        p.ochre
    } else {
        p.accent
    };
    ui.painter().rect_filled(rect, Rounding::same(12.0), fill);
    let text_col = if enabled { p.ink } else { p.muted };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(15.0), text_col);
    enabled && resp.clicked()
}

fn draw_brand_mark(ui: &mut Ui, p: Palette) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(56.0, 56.0), Sense::hover());
    ui.painter().rect(rect, Rounding::same(16.0), p.surface, Stroke::new(1.0_f32, p.border));
    let c = rect.center();
    let w = 26.0;
    for (i, dy) in [-8.0_f32, 0.0, 8.0].iter().enumerate() {
        let len = if i == 1 { w } else { w - 6.0 };
        let col = if i == 2 { p.accent } else { p.ink };
        let y = c.y + dy;
        ui.painter().line_segment([egui::pos2(c.x - len * 0.5, y), egui::pos2(c.x + len * 0.5, y)], Stroke::new(2.6_f32, col));
    }
}

pub fn render_login_screen(
    ui: &mut Ui, p: Palette, form: &mut LoginForm, dir: &Path, gdrive: &mut GDriveState,
) -> LoginAction {
    let mut act = LoginAction::None;
    let total_w = ui.available_width();
    let max_w = total_w.min(380.0);
    let side = ((total_w - max_w) * 0.5).max(8.0);
    let top_pad = (ui.available_height() * 0.08).clamp(24.0, 80.0);

    ui.add_space(top_pad);
    egui::Frame::none().inner_margin(Margin::symmetric(side, 0.0)).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            draw_brand_mark(ui, p);
            ui.add_space(14.0);
            ui.label(RichText::new("OPENMIDEA").color(p.ink).size(22.0).strong());
            ui.add_space(4.0);
            ui.label(RichText::new("Conecta tu aire con Midea o restaura con Google").color(p.muted).size(12.5));
        });

        ui.add_space(20.0);

        if let Some(session) = form.session.clone() {
            act = render_device_picker(ui, p, form, &session);
        } else {
            render_login_tabs(ui, p, &mut form.tab);
            ui.add_space(12.0);
            if form.tab == LoginTab::Google {
                render_google_login_card(ui, p, dir, gdrive);
            } else {
                card_frame(p).inner_margin(Margin::same(18.0)).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(RichText::new("CORREO ELECTRÓNICO").color(p.muted).size(11.0).strong());
                    ui.add_space(4.0);
                    ui.add(TextEdit::singleline(&mut form.email).hint_text("tu@correo.com").margin(Margin::symmetric(12.0, 12.0)).desired_width(ui.available_width()));

                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("CONTRASEÑA").color(p.muted).size(11.0).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.link(RichText::new(if form.show_password { "Ocultar" } else { "Mostrar" }).color(p.accent).size(11.5)).clicked() {
                                form.show_password = !form.show_password;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.add(TextEdit::singleline(&mut form.password).password(!form.show_password).hint_text("Contraseña de MSmartHome").margin(Margin::symmetric(12.0, 12.0)).desired_width(ui.available_width()));

                    ui.add_space(18.0);
                    if primary_button(ui, p, if form.busy { "Iniciando sesión..." } else { "Iniciar sesión" }, !form.busy) {
                        act = LoginAction::Submit;
                    }
                    if !form.status.is_empty() {
                        ui.add_space(10.0);
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new(&form.status).color(if form.status_ok { p.sage } else { p.brick }).size(12.0));
                        });
                    }
                });
            }

            ui.add_space(18.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("El Device ID y las claves LAN se obtienen automáticamente.").color(p.muted).size(11.5));
                ui.add_space(14.0);
                if ui.link(RichText::new("Continuar en modo demo").color(p.ink).size(13.0)).clicked() { act = LoginAction::UseDemo; }
                ui.add_space(6.0);
                if ui.link(RichText::new("Configuración manual").color(p.muted).size(12.0)).clicked() { act = LoginAction::OpenManual; }
            });
        }
    });
    act
}

fn render_device_picker(ui: &mut Ui, p: Palette, form: &mut LoginForm, session: &CloudSession) -> LoginAction {
    let mut act = LoginAction::None;
    card_frame(p).inner_margin(Margin::same(16.0)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new("SELECCIONA TU EQUIPO").color(p.muted).size(11.0).strong());
        ui.add_space(6.0);
        let any_missing_ip = session.devices.iter().any(|d| d.ip.is_none());
        if any_missing_ip {
            ui.label(RichText::new("No se detectó la IP en la red local. Escríbela abajo:").color(p.ochre).size(11.5));
            ui.add_space(4.0);
            ui.add(
                TextEdit::singleline(&mut form.manual_ip)
                    .hint_text("192.168.1.50")
                    .margin(Margin::symmetric(12.0, 10.0))
                    .desired_width(ui.available_width()),
            );
            ui.add_space(10.0);
        }
        for dev in &session.devices {
            let ip_to_use = dev.ip.clone().unwrap_or_else(|| form.manual_ip.trim().to_string());
            let sub = if let Some(ip) = &dev.ip {
                format!("LAN {ip}")
            } else if dev.online {
                "En línea · IP manual".to_string()
            } else {
                "Sin respuesta LAN".to_string()
            };
            card_frame(p).fill(p.bg).inner_margin(Margin::same(12.0)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    let dot_col = if dev.ip.is_some() || dev.online { p.sage } else { p.muted };
                    ui.label(RichText::new("●").color(dot_col).size(12.0));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&dev.name).color(p.ink).size(14.0).strong());
                        ui.label(RichText::new(sub).color(p.muted).size(11.5));
                    });
                });
                ui.add_space(8.0);
                let enabled = !form.busy && !ip_to_use.is_empty();
                if primary_button(ui, p, if form.busy { "Vinculando..." } else { "Vincular equipo" }, enabled) {
                    act = LoginAction::PickDevice { device: dev.clone(), ip: ip_to_use };
                }
            });
            ui.add_space(8.0);
        }
        if !form.status.is_empty() {
            let col = if form.status_ok { p.sage } else { p.brick };
            ui.label(RichText::new(&form.status).color(col).size(12.0));
        }
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            if ui.link(RichText::new("Usar otra cuenta").color(p.muted).size(12.0)).clicked() {
                act = LoginAction::ResetSession;
            }
        });
    });
    act
}
