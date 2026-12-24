use crate::config::{save_config, AppConfig};
use crate::history::HistoryStore;
use crate::login_auth::{run_midea_login, save_device_config, DiscoveredDevice};
use crate::ui_controls::{make_section_label, set_active_style};
use crate::ui_gdrive::build_gdrive_section;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

fn build_manual_box(cfg_rc: &Rc<RefCell<AppConfig>>, on_done: &Rc<dyn Fn()>) -> gtk::Box {
    let box_ = gtk::Box::new(gtk::Orientation::Vertical, 6);
    box_.style_context().add_class("midea-card");
    box_.set_no_show_all(true);
    box_.pack_start(&make_section_label("CONFIGURACIÓN MANUAL LAN"), false, false, 0);
    let e_ip = gtk::Entry::new(); e_ip.set_placeholder_text(Some("IP (ej. 192.168.1.50)"));
    let e_id = gtk::Entry::new(); e_id.set_placeholder_text(Some("Device ID"));
    let e_tok = gtk::Entry::new(); e_tok.set_placeholder_text(Some("Token (hex)")); e_tok.set_visibility(false);
    let e_key = gtk::Entry::new(); e_key.set_placeholder_text(Some("Key (hex)")); e_key.set_visibility(false);
    let lbl = gtk::Label::new(None); lbl.set_halign(gtk::Align::Start); lbl.set_line_wrap(true); lbl.style_context().add_class("midea-hint");
    let btn = gtk::Button::with_label("Guardar y conectar"); btn.set_can_focus(false); set_active_style(&btn, true, false);
    for w in [e_ip.upcast_ref::<gtk::Widget>(), e_id.upcast_ref(), e_tok.upcast_ref(), e_key.upcast_ref(), btn.upcast_ref(), lbl.upcast_ref()] { box_.pack_start(w, false, false, 0); }
    let (cfg, done) = (Rc::clone(cfg_rc), Rc::clone(on_done));
    btn.connect_clicked(move |_| {
        let (ip, id, tok, key) = (e_ip.text().to_string(), e_id.text().to_string(), e_tok.text().to_string(), e_key.text().to_string());
        if ip.trim().is_empty() || id.trim().is_empty() || tok.trim().is_empty() || key.trim().is_empty() {
            lbl.set_text("Completa IP, Device ID, Token y Key."); return;
        }
        match save_device_config(&ip, 6444, &id, &tok, &key) {
            Ok(()) => { save_config(&cfg.borrow()); done(); }
            Err(e) => lbl.set_text(&e),
        }
    });
    box_
}

fn fill_picker(picker: &gtk::Box, devs: Vec<DiscoveredDevice>, cfg_rc: &Rc<RefCell<AppConfig>>, on_done: &Rc<dyn Fn()>) {
    for child in picker.children() { picker.remove(&child); }
    picker.pack_start(&make_section_label("SELECCIONA TU EQUIPO"), false, false, 0);
    if devs.is_empty() {
        let lbl = gtk::Label::new(Some("Sesión válida, pero no se detectaron equipos en la LAN. Usa Configuración manual."));
        lbl.set_line_wrap(true); lbl.style_context().add_class("midea-sub");
        picker.pack_start(&lbl, false, false, 0);
    }
    for dev in devs {
        let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
        card.style_context().add_class("midea-card");
        let name = gtk::Label::new(Some(&format!("● {} · {}", dev.name, if dev.ip.is_empty() { "Sin IP LAN" } else { &dev.ip })));
        name.set_halign(gtk::Align::Start); name.style_context().add_class("midea-tech-v");
        let btn = gtk::Button::with_label("Vincular equipo");
        btn.set_can_focus(false); set_active_style(&btn, true, false);
        let hint = gtk::Label::new(None); hint.set_halign(gtk::Align::Start); hint.style_context().add_class("midea-hint");
        let (cfg, done, d, h) = (Rc::clone(cfg_rc), Rc::clone(on_done), dev.clone(), hint.clone());
        btn.connect_clicked(move |_| {
            if d.ip.trim().is_empty() || d.device_id.trim().is_empty() || d.token.trim().is_empty() || d.key.trim().is_empty() {
                h.set_text("Faltan ID/token/key V3. Usa Configuración manual."); return;
            }
            if save_device_config(&d.ip, d.port, &d.device_id, &d.token, &d.key).is_ok() {
                { let mut c = cfg.borrow_mut(); c.device_name = d.name.clone(); save_config(&c); }
                done();
            }
        });
        card.pack_start(&name, false, false, 0);
        card.pack_start(&btn, false, false, 0);
        card.pack_start(&hint, false, false, 0);
        picker.pack_start(&card, false, false, 0);
    }
    picker.set_no_show_all(false);
    picker.show_all();
}

pub fn build_login_screen(
    cfg_rc: &Rc<RefCell<AppConfig>>,
    hist_rc: &Rc<RefCell<HistoryStore>>,
    sync_state: &Rc<dyn Fn()>,
    on_done: &Rc<dyn Fn()>,
) -> gtk::Box {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
    root.set_margin_top(12); root.set_margin_bottom(8);

    let brand = gtk::Box::new(gtk::Orientation::Vertical, 3);
    let logo = gtk::Label::new(Some("OPENMIDEA")); logo.style_context().add_class("midea-title");
    let sub = gtk::Label::new(Some("Conecta tu aire con Midea o restaura con Google"));
    sub.set_line_wrap(true); sub.set_justify(gtk::Justification::Center); sub.style_context().add_class("midea-sub");
    brand.pack_start(&logo, false, false, 0); brand.pack_start(&sub, false, false, 0); root.pack_start(&brand, false, false, 0);
    let tabs = gtk::Box::new(gtk::Orientation::Horizontal, 6); tabs.set_homogeneous(true);
    let (btn_tab_midea, btn_tab_google) = (gtk::Button::with_label("Por Midea"), gtk::Button::with_label("Con Google"));
    for b in [&btn_tab_midea, &btn_tab_google] { b.set_can_focus(false); tabs.pack_start(b, true, true, 0); }
    set_active_style(&btn_tab_midea, true, false); set_active_style(&btn_tab_google, false, false); root.pack_start(&tabs, false, false, 0);

    // Midea Cloud login card
    let midea_card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    midea_card.style_context().add_class("midea-card");
    midea_card.pack_start(&make_section_label("CORREO ELECTRÓNICO"), false, false, 0);
    let e_email = gtk::Entry::new(); e_email.set_placeholder_text(Some("tu@correo.com"));
    midea_card.pack_start(&e_email, false, false, 0);

    let pw_hdr = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    pw_hdr.pack_start(&make_section_label("CONTRASEÑA"), true, true, 0);
    let btn_show = gtk::Button::with_label("Mostrar");
    btn_show.set_can_focus(false); btn_show.style_context().add_class("midea-link-btn");
    pw_hdr.pack_start(&btn_show, false, false, 0);
    midea_card.pack_start(&pw_hdr, false, false, 0);

    let e_pass = gtk::Entry::new();
    e_pass.set_placeholder_text(Some("Contraseña de MSmartHome"));
    e_pass.set_visibility(false);
    midea_card.pack_start(&e_pass, false, false, 0);

    let btn_login = gtk::Button::with_label("Iniciar sesión");
    btn_login.set_can_focus(false); set_active_style(&btn_login, true, false);
    midea_card.pack_start(&btn_login, false, false, 4);
    let lbl_status = gtk::Label::new(None);
    lbl_status.set_halign(gtk::Align::Center); lbl_status.set_line_wrap(true);
    lbl_status.style_context().add_class("midea-hint");
    midea_card.pack_start(&lbl_status, false, false, 0);

    let picker = gtk::Box::new(gtk::Orientation::Vertical, 6);
    picker.set_no_show_all(true);
    midea_card.pack_start(&picker, false, false, 0);
    root.pack_start(&midea_card, false, false, 0);

    // Google Drive restore card
    let google_card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    google_card.style_context().add_class("midea-card");
    let g_hint = gtk::Label::new(Some("Recupera tu token de Midea y tu historial desde tu carpeta privada de Google Drive."));
    g_hint.set_halign(gtk::Align::Start); g_hint.set_line_wrap(true);
    g_hint.style_context().add_class("midea-sub");
    google_card.pack_start(&g_hint, false, false, 0);
    google_card.pack_start(&build_gdrive_section(cfg_rc, hist_rc, sync_state), false, false, 0);
    google_card.set_no_show_all(true);
    root.pack_start(&google_card, false, false, 0);

    let hint_auto = gtk::Label::new(Some("El Device ID y las claves LAN se obtienen automáticamente."));
    hint_auto.set_line_wrap(true); hint_auto.set_justify(gtk::Justification::Center);
    hint_auto.style_context().add_class("midea-sub");
    root.pack_start(&hint_auto, false, false, 2);

    let btn_demo = gtk::Button::with_label("Continuar en modo demo");
    btn_demo.set_can_focus(false); btn_demo.style_context().add_class("midea-link-btn");
    let btn_manual = gtk::Button::with_label("Configuración manual");
    btn_manual.set_can_focus(false); btn_manual.style_context().add_class("midea-link-btn");
    let manual_box = build_manual_box(cfg_rc, on_done);
    root.pack_start(&btn_demo, false, false, 0);
    root.pack_start(&btn_manual, false, false, 0);
    root.pack_start(&manual_box, false, false, 0);

    // Wire tab switching
    {
        let (tm, tg, mc, gc) = (btn_tab_midea.clone(), btn_tab_google.clone(), midea_card.clone(), google_card.clone());
        btn_tab_midea.connect_clicked(move |_| {
            set_active_style(&tm, true, false); set_active_style(&tg, false, false);
            gc.hide(); mc.show();
        });
    }
    {
        let (tm, tg, mc, gc) = (btn_tab_midea.clone(), btn_tab_google.clone(), midea_card.clone(), google_card.clone());
        btn_tab_google.connect_clicked(move |_| {
            set_active_style(&tm, false, false); set_active_style(&tg, true, false);
            mc.hide(); gc.set_no_show_all(false); gc.show_all(); gc.set_no_show_all(true);
        });
    }
    { let ep = e_pass.clone(); let bs = btn_show.clone(); btn_show.connect_clicked(move |_| { let vis = !gtk::prelude::EntryExt::is_visible(&ep); ep.set_visibility(vis); bs.set_label(if vis { "Ocultar" } else { "Mostrar" }); }); }
    { let done = Rc::clone(on_done); btn_demo.connect_clicked(move |_| done()); }
    {
        let mb = manual_box.clone();
        btn_manual.connect_clicked(move |_| {
            if mb.is_visible() { mb.hide(); } else { mb.set_no_show_all(false); mb.show_all(); mb.set_no_show_all(true); }
        });
    }

    // Async Midea login
    let rx_slot: Rc<RefCell<Option<Receiver<Result<Vec<DiscoveredDevice>, String>>>>> = Rc::new(RefCell::new(None));
    {
        let (ee, ep, bl, ls, rx_s) = (e_email.clone(), e_pass.clone(), btn_login.clone(), lbl_status.clone(), Rc::clone(&rx_slot));
        btn_login.connect_clicked(move |_| {
            let (email, pass) = (ee.text().to_string(), ep.text().to_string());
            if email.trim().is_empty() || pass.is_empty() { ls.set_text("Ingresa correo y contraseña."); return; }
            bl.set_sensitive(false); bl.set_label("Iniciando sesión..."); ls.set_text("Conectando con Midea Cloud...");
            let (tx, rx) = mpsc::channel(); *rx_s.borrow_mut() = Some(rx);
            std::thread::spawn(move || { let _ = tx.send(run_midea_login(&email, &pass)); });
        });
    }
    {
        let (rx_s, bl, ls, pk, cfg, done) = (Rc::clone(&rx_slot), btn_login.clone(), lbl_status.clone(), picker.clone(), Rc::clone(cfg_rc), Rc::clone(on_done));
        gtk::glib::timeout_add_local(Duration::from_millis(150), move || {
            let res = rx_s.borrow().as_ref().and_then(|rx| rx.try_recv().ok());
            if let Some(r) = res {
                *rx_s.borrow_mut() = None; bl.set_sensitive(true); bl.set_label("Iniciar sesión");
                match r {
                    Ok(devs) => { ls.set_text(""); fill_picker(&pk, devs, &cfg, &done); }
                    Err(e) => ls.set_text(&e),
                }
            }
            gtk::glib::ControlFlow::Continue
        });
    }
    root
}
