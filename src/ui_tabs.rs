use crate::config::Lang;
use crate::i18n::tr;
use crate::models::{AcState, WorkerCmd};
use crate::ui_controls::{build_bool_grid, build_segmented_row, make_section_label};
use crate::ui_hero::{build_hero_card, HeroWidgets};
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::Instant;

pub struct ControlTab {
    pub wrap: gtk::Box,
    pub hero: HeroWidgets,
    pub mode_btns: Vec<(String, gtk::Button)>,
    pub fan_row: gtk::Box,
    pub fan_btns: Vec<(String, gtk::Button)>,
    pub lbl_fan_hint: gtk::Label,
    pub swing_btns: Vec<(String, gtk::Button)>,
    pub lbl_ctrl_pwr: gtk::Label,
}

pub struct OptionsTab {
    pub wrap: gtk::Box,
    pub extras_wrap: gtk::Box,
    pub gear_btns: Vec<(String, gtk::Button)>,
    pub lbl_live_hz: gtk::Label,
    pub extra_btns: Vec<(String, gtk::Button)>,
}

pub fn set_nav_active(btn: &gtk::Button, active: bool) {
    let ctx = btn.style_context();
    ctx.remove_class("midea-nav-btn");
    ctx.remove_class("midea-nav-active");
    ctx.add_class(if active { "midea-nav-active" } else { "midea-nav-btn" });
}

pub fn update_nav_labels(nav_btns: &[(&'static str, gtk::Button)], lang: Lang) {
    for (id, b) in nav_btns {
        let txt = match *id {
            "control" => tr(lang, "Control", "Control"),
            "options" => tr(lang, "Opciones", "Options"),
            "scenes" => tr(lang, "Escenas", "Scenes"),
            "status" => tr(lang, "Estado", "Status"),
            "history" => tr(lang, "Historial", "History"),
            _ => "",
        };
        b.set_label(txt);
    }
}

pub fn build_nav_bar(
    stack: &gtk::Stack,
    last_tab: &Rc<RefCell<&'static str>>,
) -> (gtk::Box, Vec<(&'static str, gtk::Button)>) {
    let nav_bar = gtk::Box::new(gtk::Orientation::Horizontal, 3);
    nav_bar.style_context().add_class("midea-nav-bar");
    nav_bar.set_homogeneous(true);
    let mut nav_btns: Vec<(&'static str, gtk::Button)> = Vec::new();
    for (id, lbl) in [
        ("control", "Control"),
        ("options", "Opciones"),
        ("scenes", "Escenas"),
        ("status", "Estado"),
        ("history", "Historial"),
    ] {
        let b = gtk::Button::with_label(lbl);
        b.set_can_focus(false);
        set_nav_active(&b, id == "control");
        nav_bar.pack_start(&b, true, true, 0);
        nav_btns.push((id, b));
    }
    for (id, btn) in &nav_btns {
        let sk = stack.clone();
        let group = nav_btns.clone();
        let lt = Rc::clone(last_tab);
        let target = *id;
        btn.connect_clicked(move |_| {
            *lt.borrow_mut() = target;
            sk.set_visible_child_name(target);
            for (gid, gb) in &group {
                set_nav_active(gb, *gid == target);
            }
        });
    }
    (nav_bar, nav_btns)
}

pub fn build_control_tab(
    cmd_tx: &Sender<WorkerCmd>,
    state: &Rc<RefCell<AcState>>,
    grace_until: &Rc<RefCell<Instant>>,
    updating_slider: &Rc<RefCell<bool>>,
    sync_dispatch: &Rc<dyn Fn()>,
) -> ControlTab {
    let wrap = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let hero = build_hero_card(cmd_tx, state, grace_until, updating_slider, sync_dispatch);
    wrap.pack_start(&hero.card, false, false, 0);

    let (mode_row, mode_btns) = build_segmented_row(
        &[("auto", "AUTO"), ("cool", "FRÍO"), ("dry", "SECO"), ("fan", "VENT.")],
        "mode", cmd_tx, state, grace_until, sync_dispatch,
    );
    let (fan_row, fan_btns) = build_segmented_row(
        &[("silent", "SIL."), ("low", "BAJO"), ("medium", "MED."), ("high", "ALTO"), ("auto", "AUTO"), ("max", "MAX")],
        "fan_speed", cmd_tx, state, grace_until, sync_dispatch,
    );
    let (swing_row, swing_btns) = build_segmented_row(
        &[("off", "NO"), ("horizontal", "HOR."), ("vertical", "VER."), ("both", "AMBOS")],
        "swing_mode", cmd_tx, state, grace_until, sync_dispatch,
    );
    let lbl_fan_hint = gtk::Label::new(Some("TURBO controla el ventilador"));
    lbl_fan_hint.set_halign(gtk::Align::Start);
    lbl_fan_hint.style_context().add_class("midea-hint");
    lbl_fan_hint.set_no_show_all(true);

    let lbl_ctrl_pwr = gtk::Label::new(Some("Consumo est. --"));
    lbl_ctrl_pwr.set_halign(gtk::Align::Start);
    lbl_ctrl_pwr.style_context().add_class("midea-tech-k");

    wrap.pack_start(&make_section_label("MODO"), false, false, 0);
    wrap.pack_start(&mode_row, false, false, 0);
    wrap.pack_start(&make_section_label("VENTILADOR"), false, false, 0);
    wrap.pack_start(&fan_row, false, false, 0);
    wrap.pack_start(&lbl_fan_hint, false, false, 0);
    wrap.pack_start(&make_section_label("OSCILACIÓN"), false, false, 0);
    wrap.pack_start(&swing_row, false, false, 0);
    wrap.pack_start(&lbl_ctrl_pwr, false, false, 0);

    ControlTab { wrap, hero, mode_btns, fan_row, fan_btns, lbl_fan_hint, swing_btns, lbl_ctrl_pwr }
}

pub fn live_compressor_label(lang: Lang, s: &AcState) -> String {
    match (s.compressor_freq_hz, s.compressor_current_a, s.compressor_voltage_v) {
        (Some(hz), Some(a), Some(v)) => format!("Compresor: {hz} Hz · {a} A · {v} V"),
        (Some(hz), Some(a), None) => format!("Compresor: {hz} Hz · {a} A"),
        (Some(hz), None, None) => format!("Compresor: {hz} Hz"),
        _ => tr(lang, "Compresor en vivo: sin telemetría", "Live compressor: no telemetry").into(),
    }
}

pub fn build_options_tab(
    cmd_tx: &Sender<WorkerCmd>,
    state: &Rc<RefCell<AcState>>,
    grace_until: &Rc<RefCell<Instant>>,
    sync_dispatch: &Rc<dyn Fn()>,
) -> OptionsTab {
    let wrap = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let (gear_row, gear_btns) = build_segmented_row(
        &[("100", "100%"), ("75", "75%"), ("50", "50%")],
        "rate_select", cmd_tx, state, grace_until, sync_dispatch,
    );
    let gear_card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    gear_card.style_context().add_class("midea-card");
    gear_card.pack_start(&make_section_label("GEAR (POTENCIA MÁXIMA)"), false, false, 0);
    gear_card.pack_start(&gear_row, false, false, 0);
    let lbl_live_hz = gtk::Label::new(Some("Compresor en vivo: sin telemetría"));
    lbl_live_hz.set_halign(gtk::Align::Start);
    lbl_live_hz.style_context().add_class("midea-tech-k");
    gear_card.pack_start(&lbl_live_hz, false, false, 0);

    let extras_wrap = gtk::Box::new(gtk::Orientation::Vertical, 6);
    extras_wrap.style_context().add_class("midea-card");
    let (extra_grid, extra_btns) = build_bool_grid(
        &[("eco", "ECO"), ("turbo", "TURBO"), ("breeze_away", "BRISA"), ("purifier", "PURIF."), ("display_on", "LED"), ("sound", "SONIDO")],
        cmd_tx, state, grace_until, sync_dispatch,
    );
    extras_wrap.pack_start(&make_section_label("FUNCIONES Y EXTRAS"), false, false, 0);
    extras_wrap.pack_start(&extra_grid, false, false, 0);

    wrap.pack_start(&gear_card, false, false, 0);
    wrap.pack_start(&extras_wrap, false, false, 0);

    OptionsTab { wrap, extras_wrap, gear_btns, lbl_live_hz, extra_btns }
}
