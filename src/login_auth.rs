use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Deserialize)]
pub struct DiscoveredDevice {
    pub name: String,
    pub ip: String,
    pub port: u16,
    pub device_id: String,
    pub token: String,
    pub key: String,
}

#[derive(Deserialize)]
struct AuthResponse {
    ok: bool,
    #[serde(default)]
    devices: Vec<DiscoveredDevice>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Serialize)]
struct DeviceFile<'a> {
    ip: &'a str,
    port: u16,
    id: &'a str,
    token: &'a str,
    key: &'a str,
    udpid_endian: &'static str,
}

pub fn device_json_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("midea").join("device.json")
}

pub fn has_device_config() -> bool {
    let Ok(raw) = fs::read_to_string(device_json_path()) else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return false;
    };
    let non_empty = |k: &str| {
        v.get(k)
            .and_then(|x| {
                x.as_str()
                    .map(|s| !s.trim().is_empty())
                    .or_else(|| x.as_u64().map(|n| n > 0))
            })
            .unwrap_or(false)
    };
    non_empty("ip") && non_empty("id") && non_empty("token") && non_empty("key")
}

pub fn save_device_config(ip: &str, port: u16, id: &str, token: &str, key: &str) -> Result<(), String> {
    let path = device_json_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("No se pudo crear carpeta: {e}"))?;
    }
    let data = DeviceFile { ip: ip.trim(), port, id: id.trim(), token: token.trim(), key: key.trim(), udpid_endian: "big" };
    let json = serde_json::to_string_pretty(&data).map_err(|e| format!("JSON error: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json + "\n").map_err(|e| format!("Error guardando: {e}"))?;
    let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    fs::rename(&tmp, &path).map_err(|e| format!("Error renombrando: {e}"))?;
    let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    Ok(())
}

fn python_bin() -> PathBuf {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let venv_py = PathBuf::from(home).join(".venvs/midea/bin/python3");
    if venv_py.is_file() { venv_py } else { PathBuf::from("python3") }
}

fn auth_script() -> PathBuf {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let installed = PathBuf::from(&home).join(".local/share/openmidea/midea_auth.py");
    if installed.is_file() {
        return installed;
    }
    PathBuf::from("/home/rodrigo/projects/openmidea/scripts/midea_auth.py")
}

pub fn run_midea_login(email: &str, password: &str) -> Result<Vec<DiscoveredDevice>, String> {
    let payload = serde_json::json!({ "email": email, "password": password, "region": "US" }).to_string();
    let mut child = Command::new(python_bin())
        .arg(auth_script())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("No se pudo ejecutar auth: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(payload.as_bytes()).map_err(|e| format!("Error enviando datos: {e}"))?;
    }
    let out = child.wait_with_output().map_err(|e| format!("Error esperando auth: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let parsed: AuthResponse = serde_json::from_str(stdout.trim()).map_err(|_| {
        let stderr = String::from_utf8_lossy(&out.stderr);
        if stderr.trim().is_empty() { "Respuesta inválida de Midea Cloud.".to_string() } else { stderr.trim().to_string() }
    })?;
    if !parsed.ok {
        return Err(parsed.error.unwrap_or_else(|| "Error iniciando sesión en Midea.".into()));
    }
    Ok(parsed.devices)
}
