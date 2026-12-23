use crate::ipc::write_state_atomic;
use crate::models::{AcState, WorkerCmd};
use chrono::Local;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

fn python_bin() -> PathBuf {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let venv_py = PathBuf::from(home).join(".venvs/midea/bin/python3");
    if venv_py.is_file() {
        venv_py
    } else {
        PathBuf::from("python3")
    }
}

fn bridge_script() -> PathBuf {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let installed = PathBuf::from(&home).join(".local/share/openmidea/midea_bridge.py");
    if installed.is_file() {
        return installed;
    }
    PathBuf::from("/home/rodrigo/projects/openmidea/scripts/midea_bridge.py")
}

fn run_bridge(cmd: &WorkerCmd) -> AcState {
    let mut proc = Command::new(python_bin());
    proc.arg(bridge_script());
    match cmd {
        WorkerCmd::Refresh => {
            proc.arg("status");
        }
        WorkerCmd::Set(pairs) => {
            proc.arg("set");
            for (k, v) in pairs {
                proc.arg(format!("{k}={v}"));
            }
        }
    }

    let now = Local::now().format("%H:%M:%S").to_string();
    match proc.output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let mut state = serde_json::from_str::<AcState>(stdout.trim()).unwrap_or_else(|e| {
                let stderr = String::from_utf8_lossy(&out.stderr);
                let msg = if stderr.trim().is_empty() {
                    format!("Respuesta invalida: {e}")
                } else {
                    stderr.trim().to_string()
                };
                AcState {
                    online: false,
                    error: Some(msg),
                    ..AcState::default()
                }
            });
            state.updated_at = now;
            state
        }
        Err(err) => AcState {
            online: false,
            error: Some(format!("Bridge error: {err}")),
            updated_at: now,
            ..AcState::default()
        },
    }
}

pub fn spawn_worker() -> (Sender<WorkerCmd>, Receiver<AcState>) {
    let (cmd_tx, cmd_rx) = mpsc::channel::<WorkerCmd>();
    let (res_tx, res_rx) = mpsc::channel::<AcState>();

    thread::spawn(move || {
        while let Ok(first) = cmd_rx.recv() {
            // Coalesce queued commands: keep Refresh only if no Set is pending,
            // and merge consecutive Set pairs so slider drags feel instant.
            let mut merged_sets: Vec<(String, String)> = Vec::new();
            let mut saw_set = false;

            let absorb = |c: WorkerCmd, sets: &mut Vec<(String, String)>, has_set: &mut bool| {
                if let WorkerCmd::Set(pairs) = c {
                    *has_set = true;
                    for (k, v) in pairs {
                        if let Some(pos) = sets.iter().position(|(ek, _)| ek == &k) {
                            sets[pos].1 = v;
                        } else {
                            sets.push((k, v));
                        }
                    }
                }
            };

            absorb(first, &mut merged_sets, &mut saw_set);
            while let Ok(next) = cmd_rx.try_recv() {
                absorb(next, &mut merged_sets, &mut saw_set);
            }

            let effective = if saw_set {
                WorkerCmd::Set(merged_sets)
            } else {
                WorkerCmd::Refresh
            };
            let state = run_bridge(&effective);
            write_state_atomic(&state);
            let _ = res_tx.send(state);
        }
    });

    (cmd_tx, res_rx)
}
