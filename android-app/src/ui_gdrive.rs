use crate::config::AppConfig;
use crate::gdrive::{
    download_backup, download_backup_with_token, load_gdrive, poll_device_token, save_gdrive,
    start_device_auth, upload_backup, upload_backup_with_token, DeviceCode, GDriveConfig,
};
use crate::gdrive_native::{poll_native_auth, send_native_cmd, NativeAuthEvent};
use crate::history::HistoryStore;
use crate::theme::Palette;
use crate::ui_history_io::{apply_import_json, build_export_json};
use crate::ui_login_google::google_primary_button;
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
    native_token: String,
    last_native_seq: u64,
    last_sync: Option<Instant>,
    last_poll: Option<Instant>,
    rx: Option<Receiver<GDriveEvent>>,
}

impl GDriveState {
    pub fn load(dir: &Path) -> Self {
        Self {
            cfg: load_gdrive(dir), open: false, pending: None, status: String::new(),
            is_err: false, busy: false, auto_restore: false, native_token: String::new(),
            last_native_seq: 0, last_sync: None, last_poll: None, rx: None,
        }
    }
    pub(crate) fn is_busy(&self) -> bool { self.busy }
    pub(crate) fn is_connected(&self) -> bool { !self.native_token.is_empty() || self.cfg.is_connected() }
    pub(crate) fn status_info(&self) -> (&str, bool) { (&self.status, self.is_err) }
    fn set_ok(&mut self, msg: impl Into<String>) { self.status = msg.into(); self.is_err = false; }
    fn set_err(&mut self, msg: impl Into<String>) { self.status = msg.into(); self.is_err = true; }

    pub(crate) fn disconnect(&mut self, dir: &Path) {
        self.cfg.refresh_token.clear(); self.cfg.file_id.clear(); self.native_token.clear();
        self.pending = None; self.auto_restore = false; save_gdrive(dir, &self.cfg);
        if cfg!(target_os = "android") { let _ = send_native_cmd(dir, "signout"); }
        self.set_ok("Google Drive desconectado.");
    }

    pub(crate) fn start_auth(&mut self, dir: &Path, auto_restore: bool) {
        if self.busy { return; }
        self.auto_restore = auto_restore;
        if cfg!(target_os = "android") {
            match send_native_cmd(dir, "auth") {
                Ok(_) => { self.busy = true; self.set_ok("Abriendo ventana de Google..."); }
                Err(e) => self.set_err(e),
            }
            return;
        }
        save_gdrive(dir, &self.cfg);
        let (cid, (tx, rx)) = (self.cfg.client_id.clone(), mpsc::channel());
        self.busy = true; self.set_ok("Solicitando código..."); self.rx = Some(rx);
        std::thread::spawn(move || { let _ = tx.send(GDriveEvent::Code(start_device_auth(&cid))); });
    }

    pub(crate) fn spawn_upload(&mut self, cfg: &AppConfig, hist: &HistoryStore, manual: bool) {
        if self.busy || !self.is_connected() { return; }
        let payload = match build_export_json(cfg, hist, self.cfg.include_lan) {
            Ok(j) => j + "\n", Err(e) => { if manual { self.set_err(e); } return; }
        };
        let (gd, tok, fid) = (self.cfg.clone(), self.native_token.clone(), self.cfg.file_id.clone());
        let (tx, rx) = mpsc::channel();
        self.busy = true; self.rx = Some(rx); self.last_sync = Some(Instant::now());
        if manual { self.set_ok("Subiendo respaldo a Google Drive..."); }
        std::thread::spawn(move || {
            let res = if !tok.is_empty() { upload_backup_with_token(&tok, &fid, &payload) } else { upload_backup(&gd, &payload) };
            let _ = tx.send(GDriveEvent::Uploaded(res));
        });
    }

    pub(crate) fn spawn_download(&mut self) {
        if self.busy || !self.is_connected() { return; }
        let (gd, tok, fid) = (self.cfg.clone(), self.native_token.clone(), self.cfg.file_id.clone());
        let (tx, rx) = mpsc::channel();
        self.busy = true; self.rx = Some(rx); self.set_ok("Descargando respaldo de Google Drive...");
        std::thread::spawn(move || {
            let res = if !tok.is_empty() { download_backup_with_token(&tok, &fid) } else { download_backup(&gd) };
            let _ = tx.send(GDriveEvent::Downloaded(res));
        });
    }

    fn handle_event(&mut self, ev: GDriveEvent, dir: &Path, cfg: &mut AppConfig, hist: &mut HistoryStore) -> bool {
        let mut restored_cfg = false;
        match ev {
            GDriveEvent::Code(Ok(dc)) => { self.last_poll = Some(Instant::now()); self.set_ok("Abre el enlace e ingresa el código."); self.pending = Some(dc); }
            GDriveEvent::Code(Err(e)) | GDriveEvent::Uploaded(Err(e)) | GDriveEvent::Downloaded(Err(e)) => self.set_err(e),
            GDriveEvent::Token(Ok(Some(rt))) => {
                self.cfg.refresh_token = rt; self.pending = None; save_gdrive(dir, &self.cfg);
                if self.auto_restore { self.auto_restore = false; self.spawn_download(); }
                else { self.set_ok("Google Drive conectado. Ya puedes subir o restaurar."); }
            }
            GDriveEvent::Token(Ok(None)) => { self.last_poll = Some(Instant::now()); }
            GDriveEvent::Token(Err(e)) => { self.pending = None; self.auto_restore = false; self.set_err(e); }
            GDriveEvent::Uploaded(Ok(id)) => {
                self.cfg.file_id = id; self.cfg.last_sync_ts = Local::now().timestamp(); save_gdrive(dir, &self.cfg);
                self.last_sync = Some(Instant::now());
                self.set_ok(format!("Respaldo guardado en Google Drive ({}).", Local::now().format("%H:%M")));
            }
            GDriveEvent::Downloaded(Ok((id, raw))) => {
                self.cfg.file_id = id; self.cfg.last_sync_ts = Local::now().timestamp(); save_gdrive(dir, &self.cfg);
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
        if let Some(nev) = poll_native_auth(dir, self.last_native_seq) {
            self.busy = false;
            match nev {
                NativeAuthEvent::Authorized(seq, tok) => {
                    self.last_native_seq = seq; self.native_token = tok;
                    if self.auto_restore { self.auto_restore = false; self.spawn_download(); }
                    else { self.set_ok("Cuenta Google conectada."); }
                }
                NativeAuthEvent::Error(seq, msg) => { self.last_native_seq = seq; self.auto_restore = false; self.set_err(msg); }
                NativeAuthEvent::SignedOut(seq) => { self.last_native_seq = seq; self.native_token.clear(); }
            }
        }
        if let Some(Ok(ev)) = self.rx.as_ref().map(|rx| rx.try_recv()) {
            self.busy = false; self.rx = None; restored_cfg = self.handle_event(ev, dir, cfg, hist);
        }
        if let Some(dc) = self.pending.clone() {
            if !self.busy && self.last_poll.map(|t| t.elapsed() >= Duration::from_secs(dc.interval_secs)).unwrap_or(true) {
                let (cid, sec, (tx, rx)) = (self.cfg.client_id.clone(), self.cfg.client_secret.clone(), mpsc::channel());
                self.busy = true; self.rx = Some(rx); self.last_poll = Some(Instant::now());
                std::thread::spawn(move || { let _ = tx.send(GDriveEvent::Token(poll_device_token(&cid, &sec, &dc.device_code))); });
            }
        }
        if self.is_connected() && self.cfg.auto_sync && !self.busy {
            if self.last_sync.map(|t| t.elapsed() >= Duration::from_secs(self.cfg.sync_interval_secs.max(60))).unwrap_or(true) {
                self.spawn_upload(cfg, hist, false);
            }
        }
        restored_cfg
    }

    pub(crate) fn render_oauth_form(&mut self, ui: &mut Ui, p: Palette, dir: &Path, auto_restore: bool) {
        if !cfg!(target_os = "android") {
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
        }
        let lbl = if self.busy { "Conectando con Google..." } else { "Continuar con Google" };
        if google_primary_button(ui, p, lbl, !self.busy) { self.start_auth(dir, auto_restore); }
        if let Some(dc) = &self.pending {
            ui.add_space(6.0);
            ui.label(RichText::new(format!("1. Abre: {}", dc.verification_url)).color(p.ink).size(11.5));
            ui.label(RichText::new(format!("2. Código: {}", dc.user_code)).color(p.accent).size(16.0).strong());
        }
    }
}
