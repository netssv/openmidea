use crate::config::{AppConfig, ScenePreset};
use crate::models::{AcState, WorkerCmd};
use crate::ui_controls::{make_section_label, set_active_style};
use crate::ui_scene_editor::build_custom_scenes_section;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

pub struct ScenesWidgets {
    pub wrap: gtk::Box,
    pub lbl_timer: gtk::Label,
    pub sleep_deadline: Rc<RefCell<Option<Instant>>>,
}

fn apply_scene_cmd(scene: &ScenePreset) -> Vec<(String, String)> {
    vec![
        ("power".into(), "true".into()),
        ("mode".into(), scene.mode.clone()),
        ("target_temperature".into(), format!("{:.1}", scene.target_temperature)),
        ("fan_speed".into(), scene.fan_speed.clone()),
        ("swing_mode".into(), scene.swing_mode.clone()),
        ("eco".into(), scene.eco.to_string()),
        ("rate_select".into(), scene.rate_select.to_string()),
        ("turbo".into(), scene.turbo.to_string()),
    ]
}

pub fn format_countdown(deadline: Option<Instant>) -> String {
    let Some(dl) = deadline else {
        return "Inactivo".to_string();
    };
    let now = Instant::now();
    if dl <= now {
        return "Apagando…".to_string();
    }
    let secs = (dl - now).as_secs();
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("Apagar en {h}h {m:02}m")
    } else {
        format!("Apagar en {m:02}:{s:02}")
    }
}

pub fn build_scenes_card(
    cfg_rc: &Rc<RefCell<AppConfig>>,
    scenes: &[ScenePreset],
    cmd_tx: &Sender<WorkerCmd>,
    state_rc: &Rc<RefCell<AcState>>,
    grace_rc: &Rc<RefCell<Instant>>,
    sync_fn: &Rc<dyn Fn()>,
) -> ScenesWidgets {
    let wrap = gtk::Box::new(gtk::Orientation::Vertical, 6);
    wrap.style_context().add_class("midea-card");

    wrap.pack_start(&make_section_label("ESCENAS RÁPIDAS"), false, false, 0);
    let scene_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    scene_row.set_homogeneous(true);
    for scene in scenes.iter().take(4) {
        let btn = gtk::Button::with_label(&scene.label);
        btn.style_context().add_class("midea-btn");
        btn.set_can_focus(false);
        scene_row.pack_start(&btn, true, true, 0);

        let preset = scene.clone();
        let tx = cmd_tx.clone();
        let st = Rc::clone(state_rc);
        let gr = Rc::clone(grace_rc);
        let sync = Rc::clone(sync_fn);
        btn.connect_clicked(move |_| {
            {
                let mut s = st.borrow_mut();
                s.power = true;
                s.mode = preset.mode.clone();
                s.target_temperature = preset.target_temperature;
                s.fan_speed = preset.fan_speed.clone();
                s.swing_mode = preset.swing_mode.clone();
                s.eco = preset.eco;
                s.rate_select = preset.rate_select;
                s.turbo = preset.turbo;
            }
            *gr.borrow_mut() = Instant::now() + Duration::from_millis(2200);
            sync();
            let _ = tx.send(WorkerCmd::Set(apply_scene_cmd(&preset)));
        });
    }
    wrap.pack_start(&scene_row, false, false, 0);

    let timer_hdr = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let lbl_k = make_section_label("SLEEP TIMER");
    let lbl_timer = gtk::Label::new(Some("Inactivo"));
    lbl_timer.set_halign(gtk::Align::End);
    lbl_timer.style_context().add_class("midea-tech-v");
    timer_hdr.pack_start(&lbl_k, true, true, 0);
    timer_hdr.pack_start(&lbl_timer, false, false, 0);
    wrap.pack_start(&timer_hdr, false, false, 0);

    let sleep_deadline: Rc<RefCell<Option<Instant>>> = Rc::new(RefCell::new(None));
    let timer_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    timer_row.set_homogeneous(true);

    for (label, mins) in [("+30m", 30u64), ("+1h", 60u64), ("+2h", 120u64)] {
        let btn = gtk::Button::with_label(label);
        btn.style_context().add_class("midea-btn");
        btn.set_can_focus(false);
        timer_row.pack_start(&btn, true, true, 0);

        let dl_rc = Rc::clone(&sleep_deadline);
        let lt = lbl_timer.clone();
        btn.connect_clicked(move |_| {
            let base = dl_rc
                .borrow()
                .filter(|d| *d > Instant::now())
                .unwrap_or_else(Instant::now);
            let next = base + Duration::from_secs(mins * 60);
            *dl_rc.borrow_mut() = Some(next);
            lt.set_text(&format_countdown(Some(next)));
        });
    }

    let btn_cancel = gtk::Button::with_label("×");
    set_active_style(&btn_cancel, false, false);
    btn_cancel.set_can_focus(false);
    timer_row.pack_start(&btn_cancel, true, true, 0);
    {
        let dl_rc = Rc::clone(&sleep_deadline);
        let lt = lbl_timer.clone();
        btn_cancel.connect_clicked(move |_| {
            *dl_rc.borrow_mut() = None;
            lt.set_text("Inactivo");
        });
    }

    wrap.pack_start(&timer_row, false, false, 0);
    wrap.pack_start(&build_custom_scenes_section(cfg_rc, cmd_tx, state_rc, grace_rc, sync_fn), false, false, 0);
    ScenesWidgets { wrap, lbl_timer, sleep_deadline }
}

pub fn attach_timer_tick(
    cmd_tx: Sender<WorkerCmd>,
    state: Rc<RefCell<AcState>>,
    sleep_deadline: Rc<RefCell<Option<Instant>>>,
    lbl_timer: gtk::Label,
    hist: Rc<RefCell<crate::history::HistoryStore>>,
    cfg: Rc<RefCell<crate::config::AppConfig>>,
    sync: Rc<dyn Fn()>,
) {
    gtk::glib::timeout_add_seconds_local(1, move || {
        let s_snap = state.borrow().clone();
        let p_cfg = cfg.borrow().power.clone();
        hist.borrow_mut().tick(&s_snap, &p_cfg);
        let auto_off = cfg.borrow().auto_off_mins;
        let hit_auto = auto_off > 0 && s_snap.power && hist.borrow().runtime_secs >= auto_off * 60;
        let dl_now = *sleep_deadline.borrow();
        let hit_sleep = dl_now.is_some_and(|d| Instant::now() >= d);
        if hit_sleep || hit_auto {
            *sleep_deadline.borrow_mut() = None;
            hist.borrow_mut().runtime_secs = 0;
            state.borrow_mut().power = false;
            lbl_timer.set_text("Inactivo");
            let _ = cmd_tx.send(WorkerCmd::Set(vec![("power".into(), "false".into())]));
            sync();
        } else if dl_now.is_some() {
            lbl_timer.set_text(&format_countdown(dl_now));
        }
        gtk::glib::ControlFlow::Continue
    });
}
