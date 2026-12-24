use crate::config::config_path;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

pub const SCOPE: &str = "https://www.googleapis.com/auth/drive.appdata";
const DRIVE_FILE: &str = "openmidea-backup.json";
pub const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const FILES_URL: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD_URL: &str = "https://www.googleapis.com/upload/drive/v3/files";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GDriveConfig {
    #[serde(default)] pub client_id: String,
    #[serde(default)] pub client_secret: String,
    #[serde(default)] pub refresh_token: String,
    #[serde(default)] pub file_id: String,
    #[serde(default = "default_true")] pub auto_sync: bool,
    #[serde(default)] pub include_lan: bool,
    #[serde(default = "default_interval")] pub sync_interval_secs: u64,
    #[serde(default)] pub last_sync_ts: i64,
}

fn default_true() -> bool { true }
fn default_interval() -> u64 { 300 }

impl Default for GDriveConfig {
    fn default() -> Self {
        Self {
            client_id: String::new(), client_secret: String::new(), refresh_token: String::new(),
            file_id: String::new(), auto_sync: true, include_lan: false,
            sync_interval_secs: default_interval(), last_sync_ts: 0,
        }
    }
}

impl GDriveConfig {
    pub fn has_client(&self) -> bool { !self.client_id.trim().is_empty() }
    pub fn is_connected(&self) -> bool { self.has_client() && !self.refresh_token.trim().is_empty() }
}

pub fn gdrive_path() -> PathBuf {
    config_path().parent().map(|p| p.join("gdrive.json")).unwrap_or_else(|| PathBuf::from("gdrive.json"))
}

pub fn load_gdrive() -> GDriveConfig {
    fs::read_to_string(gdrive_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub fn save_gdrive(cfg: &GDriveConfig) {
    let path = gdrive_path();
    if let Some(parent) = path.parent() { let _ = fs::create_dir_all(parent); }
    if let Ok(raw) = serde_json::to_string_pretty(cfg) { let _ = fs::write(path, raw + "\n"); }
}

pub fn parse_err_response(err: ureq::Error) -> String {
    match err {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            if let Ok(v) = serde_json::from_str::<Value>(&body) {
                let msg = v.get("error_description")
                    .or_else(|| v.pointer("/error/message"))
                    .or_else(|| v.get("error"))
                    .and_then(|x| x.as_str()).unwrap_or(&body);
                return format!("HTTP {code}: {msg}");
            }
            format!("HTTP {code}: {body}")
        }
        ureq::Error::Transport(t) => format!("Error de red: {t}"),
    }
}

fn refresh_access_token(cfg: &GDriveConfig) -> Result<String, String> {
    let mut form = vec![
        ("client_id", cfg.client_id.trim()),
        ("refresh_token", cfg.refresh_token.trim()),
        ("grant_type", "refresh_token"),
    ];
    let sec = cfg.client_secret.trim();
    if !sec.is_empty() { form.push(("client_secret", sec)); }
    let v: Value = ureq::post(TOKEN_URL).send_form(&form)
        .map_err(parse_err_response)?.into_json().map_err(|e| format!("JSON inválido: {e}"))?;
    v["access_token"].as_str().map(str::to_string).ok_or_else(|| "Sin access_token.".into())
}

fn find_file_id(access_token: &str) -> Result<Option<String>, String> {
    let q = format!("name = '{DRIVE_FILE}' and trashed = false");
    let v: Value = ureq::get(FILES_URL)
        .set("Authorization", &format!("Bearer {access_token}"))
        .query("spaces", "appDataFolder")
        .query("fields", "files(id,name)")
        .query("q", &q)
        .call().map_err(parse_err_response)?.into_json().map_err(|e| format!("JSON inválido: {e}"))?;
    Ok(v["files"].as_array().and_then(|a| a.first()).and_then(|f| f["id"].as_str()).map(str::to_string))
}

pub fn upload_backup(cfg: &GDriveConfig, payload: &str) -> Result<String, String> {
    let token = refresh_access_token(cfg)?;
    let existing = if !cfg.file_id.is_empty() { Some(cfg.file_id.clone()) } else { find_file_id(&token)? };
    if let Some(id) = existing {
        let url = format!("{UPLOAD_URL}/{id}?uploadType=media&fields=id");
        if let Ok(r) = ureq::request("PATCH", &url)
            .set("Authorization", &format!("Bearer {token}"))
            .set("Content-Type", "application/json")
            .send_string(payload)
        {
            let v: Value = r.into_json().unwrap_or_default();
            return Ok(v["id"].as_str().unwrap_or(&id).to_string());
        }
    }
    let boundary = "openmidea_gdrive_boundary";
    let meta = json!({ "name": DRIVE_FILE, "parents": ["appDataFolder"] }).to_string();
    let body = format!(
        "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{meta}\r\n\
         --{boundary}\r\nContent-Type: application/json\r\n\r\n{payload}\r\n--{boundary}--\r\n"
    );
    let url = format!("{UPLOAD_URL}?uploadType=multipart&fields=id");
    let v: Value = ureq::post(&url)
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", &format!("multipart/related; boundary={boundary}"))
        .send_string(&body).map_err(parse_err_response)?
        .into_json().map_err(|e| format!("JSON inválido: {e}"))?;
    v["id"].as_str().map(str::to_string).ok_or_else(|| "Google Drive no devolvió file_id.".into())
}

pub fn download_backup(cfg: &GDriveConfig) -> Result<(String, String), String> {
    let token = refresh_access_token(cfg)?;
    let id = match find_file_id(&token)? {
        Some(found) => found,
        None if !cfg.file_id.is_empty() => cfg.file_id.clone(),
        None => return Err("No hay respaldo en Google Drive todavía.".into()),
    };
    let raw = ureq::get(&format!("{FILES_URL}/{id}?alt=media"))
        .set("Authorization", &format!("Bearer {token}"))
        .call().map_err(parse_err_response)?
        .into_string().map_err(|e| format!("Error al leer archivo: {e}"))?;
    Ok((id, raw))
}