mod config;
mod history;
mod ipc;
mod models;
mod power_est;
mod power_profile;
mod preview;
mod theme;
mod theme_css;
mod ui;
mod ui_controls;
mod ui_hero;
mod ui_history;
mod ui_power_tune;
mod ui_scenes;
mod ui_settings;
mod ui_tabs;
mod ui_telemetry;
mod worker;

use crate::config::{load_config, ThemeMode};
use crate::history::load_history;
use crate::ipc::{read_running_pid, remove_pid, send_signal, write_pid};
use crate::models::WorkerCmd;
use crate::preview::render_preview;
use crate::ui::build_hud;
use crate::ui_scenes::attach_timer_tick;
use crate::ui_settings::{apply_responsive_size, position_top_right, set_settings_visible};
use crate::worker::spawn_worker;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

static TOGGLE_REQ: AtomicBool = AtomicBool::new(false);
static SETTINGS_REQ: AtomicBool = AtomicBool::new(false);

extern "C" fn on_sigusr1(_sig: libc::c_int) {
    TOGGLE_REQ.store(true, Ordering::SeqCst);
}

extern "C" fn on_sigusr2(_sig: libc::c_int) {
    SETTINGS_REQ.store(true, Ordering::SeqCst);
}

fn handle_cli_args() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--render-preview") {
        let mode_s = args.get(pos + 1).map(String::as_str).unwrap_or("dark");
        let out = args.get(pos + 2).map(String::as_str).unwrap_or("artifacts/preview.png");
        let mode = if mode_s == "light" { ThemeMode::Light } else { ThemeMode::Dark };
        return match render_preview(mode, out) {
            Ok(()) => Some(0),
            Err(e) => { eprintln!("Preview error: {e}"); Some(1) }
        };
    }

    if args.iter().any(|a| a == "--toggle") {
        if let Some(pid) = read_running_pid() {
            send_signal(pid, libc::SIGUSR1);
            return Some(0);
        }
    }
    if args.iter().any(|a| a == "--settings") {
        if let Some(pid) = read_running_pid() {
            send_signal(pid, libc::SIGUSR2);
            return Some(0);
        }
    }
    None
}

fn main() {
    if let Some(code) = handle_cli_args() {
        std::process::exit(code);
    }

    let daemon = std::env::args().any(|a| a == "--daemon");
    let start_settings = std::env::args().any(|a| a == "--settings");

    // If another instance is already running, simply toggle it.
    if let Some(pid) = read_running_pid() {
        let sig = if start_settings { libc::SIGUSR2 } else { libc::SIGUSR1 };
        send_signal(pid, sig);
        return;
    }

    if let Err(err) = gtk::init() {
        eprintln!("GTK init failed: {err}");
        std::process::exit(1);
    }

    write_pid();
    unsafe {
        libc::signal(libc::SIGUSR1, on_sigusr1 as *const () as libc::sighandler_t);
        libc::signal(libc::SIGUSR2, on_sigusr2 as *const () as libc::sighandler_t);
    }

    let cfg_rc = Rc::new(RefCell::new(load_config()));
    let hist_rc = Rc::new(RefCell::new(load_history()));
    let poll_secs = cfg_rc.borrow().poll_interval_secs.max(10);
    let (cmd_tx, res_rx) = spawn_worker();
    let hud = build_hud(Rc::clone(&cfg_rc), Rc::clone(&hist_rc), cmd_tx.clone());

    if start_settings {
        set_settings_visible(&hud.settings_box, true);
        hud.stack.set_visible_child_name("settings");
    }
    if !daemon {
        apply_responsive_size(&hud.window, &hud.scroll);
        hud.window.show_all();
        position_top_right(&hud.window);
        hud.window.present();
    }

    let _ = cmd_tx.send(WorkerCmd::Refresh);

    // Poll signal flags and worker responses on GTK main thread.
    let win = hud.window.clone();
    let sb = hud.settings_box.clone();
    let sc = hud.scroll.clone();
    let sk = hud.stack.clone();
    let st = Rc::clone(&hud.state);
    let gr = Rc::clone(&hud.grace_until);
    let sync = Rc::clone(&hud.sync);
    gtk::glib::timeout_add_local(Duration::from_millis(80), move || {
        if TOGGLE_REQ.swap(false, Ordering::SeqCst) {
            if win.is_visible() {
                win.hide();
            } else {
                apply_responsive_size(&win, &sc);
                win.show_all();
                position_top_right(&win);
                win.present();
            }
        }
        if SETTINGS_REQ.swap(false, Ordering::SeqCst) {
            set_settings_visible(&sb, true);
            sk.set_visible_child_name("settings");
            apply_responsive_size(&win, &sc);
            win.show_all();
            position_top_right(&win);
            win.present();
        }
        while let Ok(next) = res_rx.try_recv() {
            let in_grace = Instant::now() < *gr.borrow();
            if in_grace {
                let mut cur = st.borrow_mut();
                cur.online = next.online;
                cur.ip = next.ip;
                cur.port = next.port;
                cur.device_id = next.device_id;
                cur.udpid_endian = next.udpid_endian;
                cur.sync_ms = next.sync_ms;
                cur.min_temp = next.min_temp;
                cur.max_temp = next.max_temp;
                cur.freeze_protection = next.freeze_protection;
                cur.indoor_temperature = next.indoor_temperature;
                cur.outdoor_temperature = next.outdoor_temperature;
                cur.updated_at = next.updated_at;
                cur.error_code = next.error_code;
            } else {
                *st.borrow_mut() = next;
            }
            sync();
        }
        gtk::glib::ControlFlow::Continue
    });

    // 1-second tick for sleep timer countdown, safety auto-off, and energy history.
    attach_timer_tick(
        cmd_tx.clone(),
        Rc::clone(&hud.state),
        Rc::clone(&hud.sleep_deadline),
        hud.lbl_timer.clone(),
        Rc::clone(&hist_rc),
        Rc::clone(&cfg_rc),
        Rc::clone(&hud.sync),
    );

    // Background periodic LAN refresh to keep the taskbar readout live.
    let tx_poll = cmd_tx;
    let sp = Rc::clone(&hud.sync_pill);
    gtk::glib::timeout_add_seconds_local(poll_secs as u32, move || {
        sp(true);
        let _ = tx_poll.send(WorkerCmd::Refresh);
        gtk::glib::ControlFlow::Continue
    });

    gtk::main();
    remove_pid();
}
