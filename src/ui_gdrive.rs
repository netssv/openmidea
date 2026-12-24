use crate::config::AppConfig;
use crate::gdrive::{download_backup, load_gdrive, save_gdrive, upload_backup, GDriveConfig};
use crate::gdrive_oauth::run_browser_oauth;
use crate::history::HistoryStore;
use crate::history_io::{apply_import_json, build_export_json};
use crate::ui_controls::make_section_label;
use chrono::Local;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

enum GDriveEvent {
    Authorized(Result<String, String>),
    Uploaded(Result<String, String>),
    Downloaded(Result<(String, String), String>),
}

struct Rt {
    cfg: GDriveConfig,
    busy: bool,
    last_sync: Option<Instant>,
    rx: Option<Receiver<GDriveEvent>>,
}

pub fn build_gdrive_section(
    cfg_rc: &Rc<RefCell<AppConfig>>,
    hist_rc: &Rc<RefCell<HistoryStore>>,
    sync_state: &Rc<dyn Fn()>,
) -> gtk::Box {
    let box_ = gtk::Box::new(gtk::Orientation::Vertical, 6);
    box_.pack_start(&make_section_label("SINCRONIZACIÓN GOOGLE DRIVE"), false, false, 0);

    let rt = Rc::new(RefCell::new(Rt { cfg: load_gdrive(), busy: false, last_sync: None, rx: None }));
    let lbl_state = gtk::Label::new(None);
    lbl_state.set_halign(gtk::Align::Start);
    lbl_state.set_line_wrap(true);
    lbl_state.style_context().add_class("midea-tech-k");

    let e_cid = gtk::Entry::new();
    e_cid.set_placeholder_text(Some("Client ID (Desktop app, mismo proyecto)"));
    e_cid.set_text(&rt.borrow().cfg.client_id);

    let e_sec = gtk::Entry::new();
    e_sec.set_placeholder_text(Some("Client Secret (opcional)"));
    e_sec.set_visibility(false);
    e_sec.set_text(&rt.borrow().cfg.client_secret);

    let btn_connect = gtk::Button::with_label("Conectar con Google (navegador)");
    btn_connect.set_can_focus(false);
    btn_connect.style_context().add_class("midea-btn");

    let act_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    act_row.set_homogeneous(true);
    let btn_up = gtk::Button::with_label("Subir");
    let btn_dn = gtk::Button::with_label("Restaurar");
    let btn_dc = gtk::Button::with_label("Salir");
    for b in [&btn_up, &btn_dn, &btn_dc] {
        b.set_can_focus(false);
        b.style_context().add_class("midea-btn");
        act_row.pack_start(b, true, true, 0);
    }

    let chk_auto = gtk::CheckButton::with_label("Auto-sincronizar respaldo");
    chk_auto.set_active(rt.borrow().cfg.auto_sync);
    let chk_cfg = gtk::CheckButton::with_label("Incluir ajustes (config.json)");
    chk_cfg.set_active(rt.borrow().cfg.include_lan);

    let lbl_msg = gtk::Label::new(None);
    lbl_msg.set_halign(gtk::Align::Start);
    lbl_msg.set_line_wrap(true);
    lbl_msg.style_context().add_class("midea-sub");

    for w in [
        lbl_state.upcast_ref::<gtk::Widget>(), e_cid.upcast_ref(), e_sec.upcast_ref(),
        btn_connect.upcast_ref(), act_row.upcast_ref(), chk_auto.upcast_ref(),
        chk_cfg.upcast_ref(), lbl_msg.upcast_ref(),
    ] {
        box_.pack_start(w, false, false, 0);
    }

    let refresh_ui: Rc<dyn Fn()> = {
        let rt = Rc::clone(&rt);
        let (ls, ec, es, bc, ar) = (lbl_state.clone(), e_cid.clone(), e_sec.clone(), btn_connect.clone(), act_row.clone());
        Rc::new(move || {
            let r = rt.borrow();
            let conn = r.cfg.is_connected();
            ls.set_text(if conn {
                if r.busy { "Conectado · sincronizando..." }
                else if r.cfg.last_sync_ts > 0 { "Conectado · respaldo listo" }
                else { "Conectado a Google Drive" }
            } else if r.busy {
                "Esperando autorización en el navegador..."
            } else {
                "Desconectado"
            });
            ec.set_visible(!conn);
            es.set_visible(!conn);
            bc.set_visible(!conn);
            bc.set_sensitive(!r.busy);
            ar.set_visible(conn);
        })
    };

    { let rt = Rc::clone(&rt); e_cid.connect_changed(move |e| { let mut r = rt.borrow_mut(); r.cfg.client_id = e.text().to_string(); save_gdrive(&r.cfg); }); }
    { let rt = Rc::clone(&rt); e_sec.connect_changed(move |e| { let mut r = rt.borrow_mut(); r.cfg.client_secret = e.text().to_string(); save_gdrive(&r.cfg); }); }
    { let rt = Rc::clone(&rt); chk_auto.connect_toggled(move |b| { let mut r = rt.borrow_mut(); r.cfg.auto_sync = b.is_active(); save_gdrive(&r.cfg); }); }
    { let rt = Rc::clone(&rt); chk_cfg.connect_toggled(move |b| { let mut r = rt.borrow_mut(); r.cfg.include_lan = b.is_active(); save_gdrive(&r.cfg); }); }

    {
        let (rt, lm, ru) = (Rc::clone(&rt), lbl_msg.clone(), Rc::clone(&refresh_ui));
        btn_connect.connect_clicked(move |_| {
            let (cid, sec) = {
                let r = rt.borrow();
                if r.busy { return; }
                save_gdrive(&r.cfg);
                (r.cfg.client_id.clone(), r.cfg.client_secret.clone())
            };
            let (tx, rx) = mpsc::channel();
            { let mut r = rt.borrow_mut(); r.busy = true; r.rx = Some(rx); }
            lm.set_text("Abriendo navegador para autorizar...");
            ru();
            std::thread::spawn(move || { let _ = tx.send(GDriveEvent::Authorized(run_browser_oauth(&cid, &sec))); });
        });
    }

    let spawn_upload: Rc<dyn Fn(bool)> = {
        let (rt, cfg, hist, lm, ru) = (Rc::clone(&rt), Rc::clone(cfg_rc), Rc::clone(hist_rc), lbl_msg.clone(), Rc::clone(&refresh_ui));
        Rc::new(move |manual: bool| {
            let (gd, payload) = {
                let r = rt.borrow();
                if r.busy || !r.cfg.is_connected() { return; }
                match build_export_json(&cfg.borrow(), &hist.borrow(), r.cfg.include_lan) {
                    Ok(j) => (r.cfg.clone(), j + "\n"),
                    Err(e) => { if manual { lm.set_text(&e); } return; }
                }
            };
            let (tx, rx) = mpsc::channel();
            { let mut r = rt.borrow_mut(); r.busy = true; r.rx = Some(rx); r.last_sync = Some(Instant::now()); }
            if manual { lm.set_text("Subiendo respaldo..."); }
            ru();
            std::thread::spawn(move || { let _ = tx.send(GDriveEvent::Uploaded(upload_backup(&gd, &payload))); });
        })
    };

    { let up = Rc::clone(&spawn_upload); btn_up.connect_clicked(move |_| up(true)); }
    {
        let (rt, lm, ru) = (Rc::clone(&rt), lbl_msg.clone(), Rc::clone(&refresh_ui));
        btn_dn.connect_clicked(move |_| {
            let gd = { let r = rt.borrow(); if r.busy || !r.cfg.is_connected() { return; } r.cfg.clone() };
            let (tx, rx) = mpsc::channel();
            { let mut r = rt.borrow_mut(); r.busy = true; r.rx = Some(rx); }
            lm.set_text("Descargando respaldo...");
            ru();
            std::thread::spawn(move || { let _ = tx.send(GDriveEvent::Downloaded(download_backup(&gd))); });
        });
    }
    {
        let (rt, lm, ru) = (Rc::clone(&rt), lbl_msg.clone(), Rc::clone(&refresh_ui));
        btn_dc.connect_clicked(move |_| {
            { let mut r = rt.borrow_mut(); r.cfg.refresh_token.clear(); r.cfg.file_id.clear(); r.busy = false; r.rx = None; save_gdrive(&r.cfg); }
            lm.set_text("Google Drive desconectado.");
            ru();
        });
    }

    {
        let (rt, cfg, hist, lm, ru, sync, up) = (Rc::clone(&rt), Rc::clone(cfg_rc), Rc::clone(hist_rc), lbl_msg.clone(), Rc::clone(&refresh_ui), Rc::clone(sync_state), Rc::clone(&spawn_upload));
        gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
            let ev_opt = { let r = rt.borrow(); r.rx.as_ref().and_then(|rx| rx.try_recv().ok()) };
            if let Some(ev) = ev_opt {
                { let mut r = rt.borrow_mut(); r.busy = false; r.rx = None; }
                match ev {
                    GDriveEvent::Authorized(Ok(t)) => { let mut r = rt.borrow_mut(); r.cfg.refresh_token = t; save_gdrive(&r.cfg); lm.set_text("Google Drive conectado."); }
                    GDriveEvent::Authorized(Err(e)) | GDriveEvent::Uploaded(Err(e)) | GDriveEvent::Downloaded(Err(e)) => lm.set_text(&e),
                    GDriveEvent::Uploaded(Ok(id)) => {
                        let mut r = rt.borrow_mut(); r.cfg.file_id = id; r.cfg.last_sync_ts = Local::now().timestamp(); save_gdrive(&r.cfg); r.last_sync = Some(Instant::now());
                        lm.set_text(&format!("Respaldo guardado ({}).", Local::now().format("%H:%M")));
                    }
                    GDriveEvent::Downloaded(Ok((id, raw))) => {
                        { let mut r = rt.borrow_mut(); r.cfg.file_id = id; r.cfg.last_sync_ts = Local::now().timestamp(); save_gdrive(&r.cfg); }
                        match apply_import_json(&mut cfg.borrow_mut(), &mut hist.borrow_mut(), &raw) {
                            Ok(m) => { lm.set_text(&format!("{m} (Drive)")); sync(); }
                            Err(e) => lm.set_text(&e),
                        }
                    }
                }
                ru();
            }
            let should_auto = { let r = rt.borrow(); r.cfg.is_connected() && r.cfg.auto_sync && !r.busy && r.last_sync.map(|t| t.elapsed() >= Duration::from_secs(r.cfg.sync_interval_secs.max(60))).unwrap_or(false) };
            if should_auto { up(false); }
            gtk::glib::ControlFlow::Continue
        });
    }

    refresh_ui();
    box_
}
