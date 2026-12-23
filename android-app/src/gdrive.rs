use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

const SCOPE: &str = "https://www.googleapis.com/auth/drive.appdata";
const DRIVE_FILE: &str = "openmidea-backup.json";
const DEVICE_CODE_URL: &str = "https://oauth2.googleapis.com/device/code";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const FILES_URL: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD_URL: &str = "https://www.googleapis.com/upload/drive/v3/files";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GDriveConfig {
    #[serde(default)] pub client_id: String,
    #[serde(default)] pub client_secret: String,
    #[serde(default)] pub refresh_token: String,
    #[serde(default)] pub file_id: String,
    #[serde(default = "default_true")] pub auto_sync: bool,
    #[serde(default = "default_true")] pub include_lan: bool,
    #[serde(default = "default_interval")] pub sync_interval_secs: u64,
    #[serde(default)] pub last_sync_ts: i64,
}

fn default_true() -> bool { true }
fn default_interval() -> u64 { 300 }

impl Default for GDriveConfig {
    fn default() -> Self {
        Self {
            client_id: String::new(), client_secret: String::new(), refresh_token: String::new(),
            file_id: String::new(), auto_sync: true, include_lan: true,
            sync_interval_secs: default_interval(), last_sync_ts: 0,
        }
    }
}

impl GDriveConfig {
    pub fn has_client(&self) -> bool { !self.client_id.trim().is_empty() }
    pub fn is_connected(&self) -> bool { self.has_client() && !self.refresh_token.trim().is_empty() }
}

pub fn load_gdrive(dir: &Path) -> GDriveConfig {
    fs::read_to_string(dir.join("gdrive.json"))
        .ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub fn save_gdrive(dir: &Path, cfg: &GDriveConfig) {
    let _ = fs::create_dir_all(dir);
    if let Ok(raw) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(dir.join("gdrive.json"), raw + "\n");
    }
}

#[derive(Debug, Clone)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_url: String,
    pub interval_secs: u64,
}

fn parse_err_response(err: ureq::Error) -> String {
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

pub fn start_device_auth(client_id: &str) -> Result<DeviceCode, String> {
    let cid = client_id.trim();
    if cid.is_empty() { return Err("Falta Client ID de Google OAuth.".into()); }
    let v: Value = ureq::post(DEVICE_CODE_URL)
        .send_form(&[("client_id", cid), ("scope", SCOPE)])
        .map_err(parse_err_response)?
        .into_json().map_err(|e| format!("Respuesta inválida: {e}"))?;
    Ok(DeviceCode {
        device_code: v["device_code"].as_str().ok_or("Sin device_code")?.to_string(),
        user_code: v["user_code"].as_str().ok_or("Sin user_code")?.to_string(),
        verification_url: v["verification_url"].as_str()
            .or_else(|| v["verification_uri"].as_str())
            .unwrap_or("https://www.google.com/device").to_string(),
        interval_secs: v["interval"].as_u64().unwrap_or(5).max(5),
    })
}

pub fn poll_device_token(
    client_id: &str, client_secret: &str, device_code: &str,
) -> Result<Option<String>, String> {
    let mut form = vec![
        ("client_id", client_id.trim()),
        ("device_code", device_code),
        ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
    ];
    let sec = client_secret.trim();
    if !sec.is_empty() { form.push(("client_secret", sec)); }
    match ureq::post(TOKEN_URL).send_form(&form) {
        Ok(resp) => {
            let v: Value = resp.into_json().map_err(|e| format!("JSON inválido: {e}"))?;
            let rt = v["refresh_token"].as_str().ok_or("Google no devolvió refresh_token.")?;
            Ok(Some(rt.to_string()))
        }
        Err(ureq::Error::Status(_, resp)) => {
            let body = resp.into_string().unwrap_or_default();
            if let Ok(v) = serde_json::from_str::<Value>(&body) {
                return match v["error"].as_str().unwrap_or("") {
                    "authorization_pending" | "slow_down" => Ok(None),
                    "access_denied" => Err("Acceso denegado en Google.".into()),
                    "expired_token" => Err("Código expirado. Inicia de nuevo.".into()),
                    other => Err(format!("OAuth error: {other}")),
                };
            }
            Err(format!("Error OAuth: {body}"))
        }
        Err(ureq::Error::Transport(t)) => Err(format!("Error de red: {t}")),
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

pub fn upload_backup_with_token(token: &str, file_id: &str, payload: &str) -> Result<String, String> {
    let existing = if !file_id.is_empty() { Some(file_id.to_string()) } else { find_file_id(token)? };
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

pub fn upload_backup(cfg: &GDriveConfig, payload: &str) -> Result<String, String> {
    upload_backup_with_token(&refresh_access_token(cfg)?, &cfg.file_id, payload)
}

pub fn download_backup_with_token(token: &str, file_id: &str) -> Result<(String, String), String> {
    let id = match find_file_id(token)? {
        Some(found) => found,
        None if !file_id.is_empty() => file_id.to_string(),
        None => return Err("No hay respaldo en Google Drive todavía.".into()),
    };
    let raw = ureq::get(&format!("{FILES_URL}/{id}?alt=media"))
        .set("Authorization", &format!("Bearer {token}"))
        .call().map_err(parse_err_response)?
        .into_string().map_err(|e| format!("Error al leer archivo: {e}"))?;
    Ok((id, raw))
}

pub fn download_backup(cfg: &GDriveConfig) -> Result<(String, String), String> {
    download_backup_with_token(&refresh_access_token(cfg)?, &cfg.file_id)
}
