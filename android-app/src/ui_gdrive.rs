use crate::config::AppConfig;
use crate::gdrive::{
    download_backup, load_gdrive, poll_device_token, save_gdrive, start_device_auth,
    upload_backup, DeviceCode, GDriveConfig,
};
use crate::history::HistoryStore;
use crate::theme::{card_frame, Palette};
use crate::ui_history_io::{apply_import_json, build_export_json};
use crate::ui_splash::draw_google_logo;
use chrono::Local;
use egui::{RichText, TextEdit, Ui};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

enum GDriveEvent {
    Code(Result<DeviceCode, String>),
    Token(Result<Option<String>, String>),
    Uploaded(Result<String, String>),
    Downloaded(Result<(String, String), String>),
}

pub struct GDriveState {
    pub cfg: GDriveConfig,
    pub open: bool,
    pending: Option<DeviceCode>,
    status: String,
    is_err: bool,
    busy: bool,
    auto_restore: bool,
    last_sync: Option<Instant>,
    last_poll: Option<Instant>,
    rx: Option<Receiver<GDriveEvent>>,
}

impl GDriveState {
    pub fn load(dir: &Path) -> Self {
        Self {
            cfg: load_gdrive(dir), open: false, pending: None, status: String::new(),
            is_err: false, busy: false, auto_restore: false, last_sync: None, last_poll: None, rx: None,
        }
    }
    pub(crate) fn is_busy(&self) -> bool { self.busy }
    pub(crate) fn status_info(&self) -> (&str, bool) { (&self.status, self.is_err) }
    fn set_ok(&mut self, msg: impl Into<String>) { self.status = msg.into(); self.is_err = false; }
    fn set_err(&mut self, msg: impl Into<String>) { self.status = msg.into(); self.is_err = true; }

    pub(crate) fn disconnect(&mut self, dir: &Path) {
        self.cfg.refresh_token.clear(); self.cfg.file_id.clear();
        self.pending = None; self.auto_restore = false;
        save_gdrive(dir, &self.cfg);
        self.set_ok("Google Drive desconectado.");
    }

    pub(crate) fn start_auth(&mut self, dir: &Path, auto_restore: bool) {
        if self.busy { return; }
        save_gdrive(dir, &self.cfg);
        let cid = self.cfg.client_id.clone();
        let (tx, rx) = mpsc::channel();
        self.busy = true; self.auto_restore = auto_restore;
        self.set_ok("Solicitando código..."); self.rx = Some(rx);
        std::thread::spawn(move || { let _ = tx.send(GDriveEvent::Code(start_device_auth(&cid))); });
    }

    fn spawn_upload(&mut self, cfg: &AppConfig, hist: &HistoryStore, manual: bool) {
        if self.busy || !self.cfg.is_connected() { return; }
        let payload = match build_export_json(cfg, hist, self.cfg.include_lan) {
            Ok(j) => j + "\n",
            Err(e) => { if manual { self.set_err(e); } return; }
        };
        let gd = self.cfg.clone();
        let (tx, rx) = mpsc::channel();
        self.busy = true;
        if manual { self.set_ok("Subiendo respaldo a Google Drive..."); }
        self.rx = Some(rx);
        self.last_sync = Some(Instant::now());
        std::thread::spawn(move || { let _ = tx.send(GDriveEvent::Uploaded(upload_backup(&gd, &payload))); });
    }

    pub(crate) fn spawn_download(&mut self) {
        if self.busy || !self.cfg.is_connected() { return; }
        let gd = self.cfg.clone();
        let (tx, rx) = mpsc::channel();
        self.busy = true;
        self.set_ok("Descargando respaldo de Google Drive...");
        self.rx = Some(rx);
        std::thread::spawn(move || { let _ = tx.send(GDriveEvent::Downloaded(download_backup(&gd))); });
    }

    fn handle_event(&mut self, ev: GDriveEvent, dir: &Path, cfg: &mut AppConfig, hist: &mut HistoryStore) -> bool {
        let mut restored_cfg = false;
        match ev {
            GDriveEvent::Code(Ok(dc)) => {
                self.last_poll = Some(Instant::now());
                self.set_ok("Abre el enlace en tu navegador e ingresa el código.");
                self.pending = Some(dc);
            }
            GDriveEvent::Code(Err(e)) | GDriveEvent::Uploaded(Err(e)) | GDriveEvent::Downloaded(Err(e)) => self.set_err(e),
            GDriveEvent::Token(Ok(Some(rt))) => {
                self.cfg.refresh_token = rt;
                self.pending = None;
                save_gdrive(dir, &self.cfg);
                if self.auto_restore { self.auto_restore = false; self.spawn_download(); }
                else { self.set_ok("Google Drive conectado. Ya puedes subir o restaurar."); }
            }
            GDriveEvent::Token(Ok(None)) => { self.last_poll = Some(Instant::now()); }
            GDriveEvent::Token(Err(e)) => { self.pending = None; self.auto_restore = false; self.set_err(e); }
            GDriveEvent::Uploaded(Ok(id)) => {
                self.cfg.file_id = id; self.cfg.last_sync_ts = Local::now().timestamp();
                save_gdrive(dir, &self.cfg); self.last_sync = Some(Instant::now());
                self.set_ok(format!("Respaldo guardado en Google Drive ({}).", Local::now().format("%H:%M")));
            }
            GDriveEvent::Downloaded(Ok((id, raw))) => {
                self.cfg.file_id = id; self.cfg.last_sync_ts = Local::now().timestamp();
                save_gdrive(dir, &self.cfg);
                match apply_import_json(dir, cfg, hist, &raw) {
                    Ok(msg) => { restored_cfg = msg.contains("config.json"); self.set_ok(format!("{msg} (Google Drive)")); }
                    Err(e) => self.set_err(e),
                }
            }
        }
        restored_cfg
    }

    pub fn tick(&mut self, dir: &Path, cfg: &mut AppConfig, hist: &mut HistoryStore) -> bool {
        let mut restored_cfg = false;
        if let Some(Ok(ev)) = self.rx.as_ref().map(|rx| rx.try_recv()) {
            self.busy = false;
            self.rx = None;
            restored_cfg = self.handle_event(ev, dir, cfg, hist);
        }
        if let Some(dc) = self.pending.clone() {
            let ready = self.last_poll.map(|t| t.elapsed() >= Duration::from_secs(dc.interval_secs)).unwrap_or(true);
            if !self.busy && ready {
                let (cid, sec) = (self.cfg.client_id.clone(), self.cfg.client_secret.clone());
                let (tx, rx) = mpsc::channel();
                self.busy = true; self.rx = Some(rx); self.last_poll = Some(Instant::now());
                std::thread::spawn(move || { let _ = tx.send(GDriveEvent::Token(poll_device_token(&cid, &sec, &dc.device_code))); });
            }
        }
        if self.cfg.is_connected() && self.cfg.auto_sync && !self.busy {
            let interval = Duration::from_secs(self.cfg.sync_interval_secs.max(60));
            if self.last_sync.map(|t| t.elapsed() >= interval).unwrap_or(true) { self.spawn_upload(cfg, hist, false); }
        }
        restored_cfg
    }

    pub(crate) fn render_oauth_form(&mut self, ui: &mut Ui, p: Palette, dir: &Path, auto_restore: bool) {
        let fw = (ui.available_width() - 96.0).max(140.0);
        egui::Grid::new("gdrive_oauth").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
            ui.label("Client ID");
            if ui.add(TextEdit::singleline(&mut self.cfg.client_id).desired_width(fw)).changed() { save_gdrive(dir, &self.cfg); }
            ui.end_row();
            ui.label("Secret (opc.)");
            if ui.add(TextEdit::singleline(&mut self.cfg.client_secret).password(true).desired_width(fw)).changed() { save_gdrive(dir, &self.cfg); }
            ui.end_row();
        });
        ui.add_space(6.0);
        if ui.button("Conectar Google").clicked() && !self.busy { self.start_auth(dir, auto_restore); }
        if let Some(dc) = &self.pending {
            ui.add_space(6.0);
            ui.label(RichText::new(format!("1. Abre: {}", dc.verification_url)).color(p.ink).size(11.5));
            ui.label(RichText::new(format!("2. Código: {}", dc.user_code)).color(p.accent).size(16.0).strong());
        }
    }
}

pub fn render_gdrive_card(
    ui: &mut Ui, p: Palette, dir: &Path, cfg: &AppConfig, hist: &HistoryStore, gd: &mut GDriveState,
) {
    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let (g_rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            draw_google_logo(ui.painter(), g_rect.center(), 6.8);
            ui.label(RichText::new("SINCRONIZAR CON GOOGLE DRIVE").color(p.muted).size(11.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(if gd.open { "Ocultar" } else { "Abrir" }).clicked() { gd.open = !gd.open; }
            });
        });
        if !gd.open { return; }
        ui.add_space(6.0);
        if gd.cfg.is_connected() {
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
        if !gd.status.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(&gd.status).color(if gd.is_err { p.accent } else { p.sage }).size(11.0));
        }
    });
}
