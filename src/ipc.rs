use crate::models::AcState;
use std::fs;
use std::path::PathBuf;

pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn pid_path() -> PathBuf {
    runtime_dir().join("openmidea.pid")
}

pub fn state_path() -> PathBuf {
    runtime_dir().join("openmidea-state.json")
}

pub fn write_pid() {
    let pid = std::process::id();
    let _ = fs::write(pid_path(), format!("{pid}\n"));
}

pub fn remove_pid() {
    let _ = fs::remove_file(pid_path());
}

pub fn read_running_pid() -> Option<i32> {
    let raw = fs::read_to_string(pid_path()).ok()?;
    let pid: i32 = raw.trim().parse().ok()?;
    if pid <= 0 {
        return None;
    }
    let alive = unsafe { libc::kill(pid, 0) } == 0;
    if alive {
        Some(pid)
    } else {
        None
    }
}

pub fn send_signal(pid: i32, sig: i32) -> bool {
    unsafe { libc::kill(pid, sig) == 0 }
}

pub fn write_state_atomic(state: &AcState, watts: Option<f64>) {
    let payload = serde_json::json!({
        "online": state.online,
        "power": state.power,
        "target_temperature": state.target_temperature,
        "indoor_temperature": state.indoor_temperature,
        "outdoor_temperature": state.outdoor_temperature,
        "mode": state.mode,
        "watts": watts.map(|w| w.max(0.0).round() as u32),
        "tray_label": state.tray_label(),
        "updated_at": state.updated_at,
    });
    let Ok(bytes) = serde_json::to_vec(&payload) else {
        return;
    };
    let tmp = runtime_dir().join("openmidea-state.json.tmp");
    if fs::write(&tmp, bytes).is_ok() {
        let _ = fs::rename(&tmp, state_path());
    }
}
