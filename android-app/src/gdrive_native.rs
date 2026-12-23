use serde::Deserialize;
use std::fs;
use std::path::Path;

const CMD_FILE: &str = "gdrive_cmd.txt";
const STATE_FILE: &str = "gdrive_auth.json";

#[derive(Debug, Deserialize)]
struct NativeAuthFile {
    #[serde(default)] status: String,
    #[serde(default)] access_token: String,
    #[serde(default)] error: String,
    #[serde(default)] seq: u64,
}

#[derive(Debug)]
pub enum NativeAuthEvent {
    Authorized(u64, String),
    Error(u64, String),
    SignedOut(u64),
}

pub fn send_native_cmd(dir: &Path, cmd: &str) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("Error de directorio: {e}"))?;
    fs::write(dir.join(CMD_FILE), cmd).map_err(|e| format!("No se pudo enviar comando a Android: {e}"))
}

pub fn poll_native_auth(dir: &Path, last_seq: u64) -> Option<NativeAuthEvent> {
    let raw = fs::read_to_string(dir.join(STATE_FILE)).ok()?;
    let st: NativeAuthFile = serde_json::from_str(&raw).ok()?;
    if st.seq <= last_seq { return None; }
    match st.status.as_str() {
        "ok" if !st.access_token.is_empty() => Some(NativeAuthEvent::Authorized(st.seq, st.access_token)),
        "signed_out" => Some(NativeAuthEvent::SignedOut(st.seq)),
        "error" => Some(NativeAuthEvent::Error(st.seq, st.error)),
        _ => None,
    }
}
