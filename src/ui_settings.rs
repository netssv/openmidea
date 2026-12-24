use crate::config::{save_config, AppConfig, ThemeMode};
use crate::history::HistoryStore;
use crate::i18n::theme_label;
use crate::theme::apply_css;
use crate::ui_controls::{make_section_label, set_active_style};
use crate::ui_gdrive::build_gdrive_section;
use crate::ui_position::{build_position_section, screen_workarea};
use crate::ui_power_tune::build_power_tune_section;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub fn set_settings_visible(box_: &gtk::Box, show: bool) {
    if show {
        box_.set_no_show_all(false);
        box_.show_all();
        box_.set_no_show_all(true);
    } else {
        box_.hide();
    }
}

pub fn apply_responsive_size(window: &gtk::Window, scroll: &gtk::ScrolledWindow) {
    let (wa_w, wa_h) = screen_workarea(window)
        .map(|wa| (wa.width(), wa.height()))
        .unwrap_or((1280, 720));
    let target_w = 340.min((wa_w - 16).max(260));
    let max_win_h = (wa_h - 24).max(320);
    // Reserve space for pinned header, bottom nav bar, footer, margins, and border.
    let max_body_h = (max_win_h - 162).max(180);
    window.set_default_size(target_w, -1);
    scroll.set_min_content_width((target_w - 28).max(220));
    scroll.set_max_content_height(max_body_h);
    scroll.set_propagate_natural_height(true);
    scroll.set_propagate_natural_width(false);
}

pub fn build_settings_panel(
    window: &gtk::Window,
    cfg_rc: &Rc<RefCell<AppConfig>>,
    hist_rc: &Rc<RefCell<HistoryStore>>,
    provider: &gtk::CssProvider,
    sync_visibility: &Rc<dyn Fn()>,
    sync_state: &Rc<dyn Fn()>,
) -> (gtk::Box, Rc<dyn Fn()>) {
    let box_ = gtk::Box::new(gtk::Orientation::Vertical, 8);
    box_.style_context().add_class("midea-card");
    box_.set_no_show_all(true);

    box_.pack_start(&make_section_label("AJUSTES DEL WIDGET"), false, false, 0);

    let theme_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    theme_row.set_homogeneous(true);
    let mut theme_btns: Vec<(ThemeMode, gtk::Button)> = Vec::new();
    let current_theme = cfg_rc.borrow().theme;
    let current_lang = cfg_rc.borrow().lang;
    for mode in [ThemeMode::Matte, ThemeMode::Light, ThemeMode::Dark] {
        let b = gtk::Button::with_label(theme_label(current_lang, mode));
        b.set_can_focus(false);
        set_active_style(&b, current_theme == mode, false);
        theme_row.pack_start(&b, true, true, 0);
        theme_btns.push((mode, b));
    }
    box_.pack_start(&theme_row, false, false, 0);

    for (mode, btn) in &theme_btns {
        let cfg = Rc::clone(cfg_rc);
        let prov = provider.clone();
        let group = theme_btns.clone();
        let sync = Rc::clone(sync_state);
        let target = *mode;
        btn.connect_clicked(move |_| {
            {
                let mut c = cfg.borrow_mut();
                c.theme = target;
                save_config(&c);
            }
            apply_css(&prov, target);
            for (m, b) in &group {
                set_active_style(b, *m == target, false);
            }
            sync();
        });
    }

    let chk_extras = gtk::CheckButton::with_label("Mostrar controles extra");
    chk_extras.set_active(cfg_rc.borrow().show_extras);
    {
        let cfg = Rc::clone(cfg_rc);
        let vis = Rc::clone(sync_visibility);
        chk_extras.connect_toggled(move |b| {
            cfg.borrow_mut().show_extras = b.is_active();
            save_config(&cfg.borrow());
            vis();
        });
    }
    box_.pack_start(&chk_extras, false, false, 0);

    let chk_outdoor = gtk::CheckButton::with_label("Mostrar temperatura exterior");
    chk_outdoor.set_active(cfg_rc.borrow().show_outdoor);
    {
        let cfg = Rc::clone(cfg_rc);
        let vis = Rc::clone(sync_visibility);
        chk_outdoor.connect_toggled(move |b| {
            cfg.borrow_mut().show_outdoor = b.is_active();
            save_config(&cfg.borrow());
            vis();
        });
    }
    box_.pack_start(&chk_outdoor, false, false, 0);

    let chk_scenes = gtk::CheckButton::with_label("Mostrar escenas y sleep timer");
    chk_scenes.set_active(cfg_rc.borrow().show_scenes);
    {
        let cfg = Rc::clone(cfg_rc);
        let vis = Rc::clone(sync_visibility);
        chk_scenes.connect_toggled(move |b| {
            cfg.borrow_mut().show_scenes = b.is_active();
            save_config(&cfg.borrow());
            vis();
        });
    }
    box_.pack_start(&chk_scenes, false, false, 0);

    box_.pack_start(&make_section_label("AUTO-APAGADO (SEGURIDAD)"), false, false, 0);
    let ao_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    ao_row.set_homogeneous(true);
    let mut ao_btns: Vec<(u64, gtk::Button)> = Vec::new();
    for (lbl, mins) in [("OFF", 0u64), ("2h", 120), ("4h", 240), ("8h", 480)] {
        let btn = gtk::Button::with_label(lbl);
        btn.set_can_focus(false);
        set_active_style(&btn, cfg_rc.borrow().auto_off_mins == mins, false);
        ao_row.pack_start(&btn, true, true, 0);
        ao_btns.push((mins, btn));
    }
    for (mins, btn) in &ao_btns {
        let cfg = Rc::clone(cfg_rc);
        let group = ao_btns.clone();
        let target = *mins;
        btn.connect_clicked(move |_| {
            cfg.borrow_mut().auto_off_mins = target;
            save_config(&cfg.borrow());
            for (m, b) in &group {
                set_active_style(b, *m == target, false);
            }
        });
    }
    box_.pack_start(&ao_row, false, false, 0);

    let chk_focus = gtk::CheckButton::with_label("Cerrar al perder foco");
    chk_focus.set_active(cfg_rc.borrow().close_on_focus_out);
    {
        let cfg = Rc::clone(cfg_rc);
        chk_focus.connect_toggled(move |b| {
            cfg.borrow_mut().close_on_focus_out = b.is_active();
            save_config(&cfg.borrow());
        });
    }
    box_.pack_start(&chk_focus, false, false, 0);
    let (pos_box, sync_pos) = build_position_section(window, cfg_rc);
    box_.pack_start(&pos_box, false, false, 0);
    box_.pack_start(&build_power_tune_section(cfg_rc, sync_state), false, false, 0);
    box_.pack_start(&build_gdrive_section(cfg_rc, hist_rc, sync_state), false, false, 0);

    (box_, sync_pos)
}
