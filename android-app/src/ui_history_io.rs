use crate::config::{save_config, AppConfig};
use crate::history::{save_history, HistoryStore};
use crate::theme::{card_frame, Palette};
use egui::{RichText, TextEdit, Ui};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const BACKUP_FILE: &str = "openmidea-history-backup.json";

#[derive(Debug, Serialize, Deserialize)]
struct FullBackup {
    backup_version: u32,
    history: HistoryStore,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    config: Option<AppConfig>,
}

#[derive(Debug, Default)]
pub struct HistoryIoState {
    pub open: bool,
    pub include_config: bool,
    pub json_buf: String,
    pub status: String,
    pub is_err: bool,
}

impl HistoryIoState {
    fn set_ok(&mut self, msg: impl Into<String>) { self.status = msg.into(); self.is_err = false; }
    fn set_err(&mut self, msg: impl Into<String>) { self.status = msg.into(); self.is_err = true; }
}

fn candidate_paths(dir: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    #[cfg(target_os = "android")]
    paths.push(PathBuf::from("/sdcard/Documents/OpenMidea").join(BACKUP_FILE));
    paths.push(dir.join(BACKUP_FILE));
    paths
}

fn write_backup_file(dir: &Path, payload: &str) -> Result<PathBuf, String> {
    let mut last_err = String::new();
    for path in candidate_paths(dir) {
        if let Some(parent) = path.parent() {
            if let Err(e) = fs::create_dir_all(parent) { last_err = e.to_string(); continue; }
        }
        match fs::write(&path, payload) {
            Ok(_) => return Ok(path),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

fn read_backup_file(dir: &Path) -> Result<(PathBuf, String), String> {
    for path in candidate_paths(dir) {
        if let Ok(raw) = fs::read_to_string(&path) { return Ok((path, raw)); }
    }
    Err(format!("No existe {BACKUP_FILE} en Documents/OpenMidea ni en carpeta local."))
}

pub(crate) fn build_export_json(cfg: &AppConfig, hist: &HistoryStore, include_cfg: bool) -> Result<String, String> {
    if !include_cfg { return hist.to_export_json(); }
    let bundle = FullBackup { backup_version: 1, history: hist.clone(), config: Some(cfg.clone()) };
    serde_json::to_string_pretty(&bundle).map_err(|e| format!("Error al serializar: {e}"))
}

pub(crate) fn apply_import_json(dir: &Path, cfg: &mut AppConfig, hist: &mut HistoryStore, raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if let Ok(bundle) = serde_json::from_str::<FullBackup>(trimmed) {
        let hist_raw = serde_json::to_string(&bundle.history).map_err(|e| format!("JSON inválido: {e}"))?;
        let mut msg = hist.import_from_json(&hist_raw)?;
        save_history(dir, hist);
        if let Some(new_cfg) = bundle.config {
            *cfg = new_cfg;
            save_config(dir, cfg);
            msg.push_str(" Ajustes (config.json) restaurados.");
        }
        return Ok(msg);
    }
    let msg = hist.import_from_json(trimmed)?;
    save_history(dir, hist);
    Ok(msg)
}

fn export_backup(dir: &Path, cfg: &AppConfig, hist: &HistoryStore, io: &mut HistoryIoState) {
    match build_export_json(cfg, hist, io.include_config) {
        Ok(json) => {
            io.json_buf = json.clone();
            match write_backup_file(dir, &(json + "\n")) {
                Ok(path) if path.starts_with(dir) => io.set_ok(format!(
                    "Guardado en carpeta privada ({}). Copia el texto abajo para respaldo externo.", path.display()
                )),
                Ok(path) => io.set_ok(format!("Exportado a {} y cargado abajo.", path.display())),
                Err(e) => io.set_err(format!("JSON cargado abajo, pero falló guardar archivo: {e}")),
            }
        }
        Err(e) => io.set_err(e),
    }
}

fn import_from_file(dir: &Path, cfg: &mut AppConfig, hist: &mut HistoryStore, io: &mut HistoryIoState) {
    match read_backup_file(dir) {
        Ok((path, raw)) => match apply_import_json(dir, cfg, hist, &raw) {
            Ok(msg) => { io.json_buf = raw; io.set_ok(format!("{msg} Cargado desde {}.", path.display())); }
            Err(e) => io.set_err(e),
        },
        Err(e) => io.set_err(e),
    }
}

fn import_from_text(dir: &Path, cfg: &mut AppConfig, hist: &mut HistoryStore, io: &mut HistoryIoState) {
    let raw = io.json_buf.clone();
    match apply_import_json(dir, cfg, hist, &raw) {
        Ok(msg) => io.set_ok(format!("{msg} Guardado.")),
        Err(e) => io.set_err(e),
    }
}

pub fn render_history_io_card(
    ui: &mut Ui, p: Palette, dir: &Path, cfg: &mut AppConfig, hist: &mut HistoryStore, io: &mut HistoryIoState,
) {
    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new("RESPALDO DEL HISTORIAL (JSON)").color(p.muted).size(11.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(if io.open { "Ocultar" } else { "Abrir" }).clicked() { io.open = !io.open; }
            });
        });
        if !io.open { return; }

        ui.add_space(6.0);
        ui.checkbox(&mut io.include_config, "Incluir ajustes y credenciales LAN (config.json)");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Exportar").clicked() { export_backup(dir, cfg, hist, io); }
            if ui.button("Guardar ahora").clicked() {
                save_history(dir, hist);
                io.set_ok("Historial guardado en history.json.");
            }
            if ui.button("Cargar archivo").clicked() { import_from_file(dir, cfg, hist, io); }
            if ui.button("Importar JSON").clicked() { import_from_text(dir, cfg, hist, io); }
        });
        if !io.status.is_empty() {
            ui.add_space(4.0);
            let col = if io.is_err { p.accent } else { p.sage };
            ui.label(RichText::new(&io.status).color(col).size(11.0));
        }
        ui.add_space(6.0);
        ui.add(
            TextEdit::multiline(&mut io.json_buf)
                .hint_text("Pulsa \"Exportar\" para generar el JSON o pega un respaldo aquí y pulsa \"Importar JSON\".")
                .desired_rows(5)
                .desired_width(f32::INFINITY)
                .code_editor(),
        );
    });
}
