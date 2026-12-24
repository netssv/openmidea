use crate::config::{save_config, AppConfig};
use crate::history::HistoryStore;
use crate::i18n::tr;
use crate::login_auth::has_device_config;
use crate::models::{AcState, WorkerCmd};
use crate::theme::apply_css;
use crate::ui_controls::set_active_style;
use crate::ui_history::{build_history_tab, update_history_tab};
use crate::ui_login::build_login_screen;
use crate::ui_position::{attach_header_drag, position_window};
use crate::ui_scenes::build_scenes_card;
use crate::ui_settings::{apply_responsive_size, build_settings_panel, set_settings_visible};
use crate::ui_tabs::{build_control_tab, build_nav_bar, build_options_tab, live_compressor_label, set_nav_active, update_nav_labels};
use crate::ui_telemetry::{build_telemetry_card, update_telemetry};
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

pub struct HudWindow {
    pub window: gtk::Window, pub settings_box: gtk::Box, pub scroll: gtk::ScrolledWindow, pub stack: gtk::Stack,
    pub state: Rc<RefCell<AcState>>, pub grace_until: Rc<RefCell<Instant>>,
    pub sleep_deadline: Rc<RefCell<Option<Instant>>>, pub lbl_timer: gtk::Label,
    pub sync: Rc<dyn Fn()>, pub sync_pill: Rc<dyn Fn(bool)>,
}

pub fn build_hud(cfg_rc: Rc<RefCell<AppConfig>>, hist_rc: Rc<RefCell<HistoryStore>>, cmd_tx: Sender<WorkerCmd>) -> HudWindow {
    let provider = gtk::CssProvider::new();
    apply_css(&provider, cfg_rc.borrow().theme);
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Midea Control"); window.set_role("openmidea");
    window.set_decorated(false); window.set_skip_taskbar_hint(true);
    window.set_skip_pager_hint(true); window.set_keep_above(true);
    window.set_type_hint(gtk::gdk::WindowTypeHint::Dock); window.set_resizable(false);

    let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
    root.style_context().add_class("midea-root");
    root.set_margin_top(10); root.set_margin_bottom(10);
    root.set_margin_start(12); root.set_margin_end(12);
    window.add(&root);

    let scroll = gtk::ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.style_context().add_class("midea-scroll");
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroll.set_overlay_scrolling(true);
    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.set_transition_duration(120); stack.set_vhomogeneous(false); stack.set_margin_end(2);
    scroll.add(&stack); apply_responsive_size(&window, &scroll);

    let state = Rc::new(RefCell::new(AcState::default()));
    let grace_until = Rc::new(RefCell::new(Instant::now()));
    let updating_slider = Rc::new(RefCell::new(false));
    let sync_holder: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    let sync_dispatch: Rc<dyn Fn()> = { let h = Rc::clone(&sync_holder); Rc::new(move || { if let Some(f) = h.borrow().as_ref() { f(); } }) };

    let header = gtk::Box::new(gtk::Orientation::Horizontal, 6); let title_col = gtk::Box::new(gtk::Orientation::Vertical, 1);
    let (title, sub) = (gtk::Label::new(Some("OPENMIDEA")), gtk::Label::new(Some(&cfg_rc.borrow().device_name)));
    title.set_halign(gtk::Align::Start); title.style_context().add_class("midea-title");
    sub.set_halign(gtk::Align::Start); sub.style_context().add_class("midea-sub");
    title_col.pack_start(&title, false, false, 0); title_col.pack_start(&sub, false, false, 0);
    let status_pill = gtk::Label::new(Some("SYNC"));
    status_pill.style_context().add_class("midea-pill-sync");
    let btn_lang = gtk::Button::with_label(cfg_rc.borrow().lang.code()); btn_lang.style_context().add_class("midea-btn"); btn_lang.set_can_focus(false);
    let btn_gear = gtk::Button::with_label("⚙"); btn_gear.style_context().add_class("midea-icon-btn"); btn_gear.set_can_focus(false);
    let btn_power = gtk::Button::with_label("OFF"); btn_power.set_can_focus(false); set_active_style(&btn_power, false, false);
    let btn_close = gtk::Button::with_label("×"); btn_close.style_context().add_class("midea-icon-btn"); btn_close.set_can_focus(false);
    let drag_box = gtk::EventBox::new(); drag_box.add(&title_col);
    header.pack_start(&drag_box, true, true, 0); header.pack_start(&status_pill, false, false, 0);
    header.pack_start(&btn_lang, false, false, 0); header.pack_start(&btn_gear, false, false, 0);
    header.pack_start(&btn_power, false, false, 0); header.pack_start(&btn_close, false, false, 0);
    root.pack_start(&header, false, false, 0); root.pack_start(&scroll, true, true, 0);

    let ctrl = build_control_tab(&cmd_tx, &state, &grace_until, &updating_slider, &sync_dispatch);
    let opts = build_options_tab(&cmd_tx, &state, &grace_until, &sync_dispatch);
    let scenes = build_scenes_card(&cfg_rc, &cfg_rc.borrow().scenes, &cmd_tx, &state, &grace_until, &sync_dispatch);
    let tech = build_telemetry_card();
    let hist_ui = build_history_tab();
    stack.add_named(&ctrl.wrap, "control"); stack.add_named(&opts.wrap, "options");
    stack.add_named(&scenes.wrap, "scenes"); stack.add_named(&tech.card, "status");
    stack.add_named(&hist_ui.wrap, "history");

    let sync_vis: Rc<dyn Fn()> = {
        let cfg = Rc::clone(&cfg_rc); let ew = opts.extras_wrap.clone(); let lo = ctrl.hero.lbl_out.clone();
        Rc::new(move || { let c = cfg.borrow(); ew.set_visible(c.show_extras); lo.set_visible(c.show_outdoor); })
    };
    let (settings_box, sync_pos) = build_settings_panel(&window, &cfg_rc, &hist_rc, &provider, &sync_vis, &sync_dispatch);
    attach_header_drag(&window, &drag_box, &cfg_rc, sync_pos);
    settings_box.set_no_show_all(false);
    stack.add_named(&settings_box, "settings"); stack.set_visible_child_name("control");

    let last_tab = Rc::new(RefCell::new("control"));
    let (nav_bar, nav_btns) = build_nav_bar(&stack, &last_tab);
    let nav_sync = nav_btns.clone(); root.pack_start(&nav_bar, false, false, 0);
    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let lbl_foot = gtk::Label::new(Some("LAN 192.168.68.54:6444 · --:--:--"));
    lbl_foot.set_halign(gtk::Align::Start); lbl_foot.style_context().add_class("midea-sub");
    let btn_refresh = gtk::Button::with_label("↻");
    btn_refresh.style_context().add_class("midea-icon-btn"); btn_refresh.set_can_focus(false);
    footer.pack_start(&lbl_foot, true, true, 0); footer.pack_start(&btn_refresh, false, false, 0);
    root.pack_start(&footer, false, false, 0);
    let (nb_w, ft_w, sp_w, bg_w, bp_w, sk_w, tx_d) = (nav_bar, footer, status_pill.clone(), btn_gear.clone(), btn_power.clone(), stack.clone(), cmd_tx.clone());
    let set_gate = { let (nb, ft, sp, bg, bp) = (nb_w.clone(), ft_w.clone(), sp_w.clone(), bg_w.clone(), bp_w.clone()); move |on: bool| { for w in [nb.upcast_ref::<gtk::Widget>(), ft.upcast_ref(), sp.upcast_ref(), bg.upcast_ref(), bp.upcast_ref()] { w.set_no_show_all(on); w.set_visible(!on); } } };
    let on_done: Rc<dyn Fn()> = { let sg = set_gate.clone(); Rc::new(move || { sg(false); sk_w.set_visible_child_name("control"); let _ = tx_d.send(WorkerCmd::Refresh); }) };
    let login_box = build_login_screen(&cfg_rc, &hist_rc, &sync_dispatch, &on_done);
    stack.add_named(&login_box, "login");
    if !has_device_config() { set_gate(true); stack.set_visible_child_name("login"); }

    let sync_pill: Rc<dyn Fn(bool)> = {
        let sp = status_pill.clone(); let st = Rc::clone(&state); let cfg_p = Rc::clone(&cfg_rc);
        Rc::new(move |syncing: bool| {
            let lang = cfg_p.borrow().lang;
            let ctx = sp.style_context();
            ctx.remove_class("midea-pill-online"); ctx.remove_class("midea-pill-sync"); ctx.remove_class("midea-pill-off");
            let (txt, cls) = if syncing { (tr(lang, "SINCRONIZANDO", "SYNCING"), "midea-pill-sync") }
                else if st.borrow().online { (tr(lang, "EN LÍNEA", "ONLINE"), "midea-pill-online") }
                else { ("OFFLINE", "midea-pill-off") };
            sp.set_text(txt); ctx.add_class(cls);
        })
    };

    let sync_fn: Rc<dyn Fn()> = {
        let st = Rc::clone(&state); let upd = Rc::clone(&updating_slider); let cfg_s = Rc::clone(&cfg_rc); let hs = Rc::clone(&hist_rc);
        let bp = btn_power.clone(); let bl = btn_lang.clone(); let lf = lbl_foot.clone(); let sp = Rc::clone(&sync_pill);
        let lt = ctrl.hero.lbl_target; let li = ctrl.hero.lbl_in; let lo = ctrl.hero.lbl_out; let sl = ctrl.hero.slider;
        let fr = ctrl.fan_row; let fh = ctrl.lbl_fan_hint; let cp = ctrl.lbl_ctrl_pwr; let lhz = opts.lbl_live_hz;
        Rc::new(move || {
            let s = st.borrow().clone(); let cfg_snap = cfg_s.borrow().clone(); let hist_snap = hs.borrow();
            let lang = cfg_snap.lang; bl.set_label(lang.code()); update_nav_labels(&nav_sync, lang);
            bp.set_label(if s.power { "ON" } else { "OFF" }); set_active_style(&bp, s.power, false);
            lt.set_text(&format!("{:.1}°", s.target_temperature));
            li.set_text(&s.indoor_temperature.map_or("INT --.-°".into(), |v| format!("INT {v:.1}°")));
            lo.set_text(&s.outdoor_temperature.map_or("EXT --.-°".into(), |v| format!("EXT {v:.1}°")));
            *upd.borrow_mut() = true; sl.set_value(s.target_temperature); *upd.borrow_mut() = false;
            for (v, b) in &ctrl.mode_btns { set_active_style(b, s.mode == *v, false); }
            for (v, b) in &ctrl.fan_btns { set_active_style(b, s.fan_speed == *v, false); }
            fr.set_sensitive(!s.turbo); fh.set_visible(s.turbo);
            for (v, b) in &ctrl.swing_btns { set_active_style(b, s.swing_mode == *v, false); }
            for (v, b) in &opts.gear_btns { set_active_style(b, s.rate_select.to_string() == *v, v != "100"); }
            for (k, b) in &opts.extra_btns {
                let on = match k.as_str() { "eco" => s.eco, "turbo" => s.turbo, "breeze_away" => s.breeze_away, "purifier" => s.purifier, "display_on" => s.display_on, "sound" => s.sound, _ => false };
                set_active_style(b, on, k == "eco" || k == "purifier");
            }
            lhz.set_text(&live_compressor_label(lang, &s));
            let sample = hist_snap.live_sample(&s, &cfg_snap.power);
            let src = if sample.from_telemetry { " · real" } else { "" };
            cp.set_text(&format!("Consumo est. ~{:.0} W · {}{src}", sample.watts, sample.phase.label()));
            update_telemetry(&tech, &s, &cfg_snap, &hist_snap);
            update_history_tab(&hist_ui, &hist_snap, &cfg_snap);
            let ms_tag = s.sync_ms.map_or(String::new(), |ms| format!(" ({ms}ms)"));
            lf.set_text(&format!("LAN {}:{} · {}{}", s.ip, s.port, s.updated_at, ms_tag));
            sp(false);
        })
    };
    *sync_holder.borrow_mut() = Some(Rc::clone(&sync_fn));

    { let w = window.clone(); btn_close.connect_clicked(move |_| w.hide()); }
    {
        let cfg = Rc::clone(&cfg_rc); let sf = Rc::clone(&sync_fn);
        btn_lang.connect_clicked(move |_| {
            { let mut c = cfg.borrow_mut(); c.lang = c.lang.toggle(); save_config(&c); }
            sf();
        });
    }
    {
        let sk = stack.clone(); let lt = Rc::clone(&last_tab); let w = window.clone(); let sc = scroll.clone(); let sb = settings_box.clone(); let nb = nav_btns; let cp = Rc::clone(&cfg_rc);
        btn_gear.connect_clicked(move |_| {
            let cur = sk.visible_child_name().map(|s| s.to_string()).unwrap_or_default();
            if cur == "settings" {
                let prev = *lt.borrow(); sk.set_visible_child_name(prev);
                for (gid, gb) in &nb { set_nav_active(gb, *gid == prev); }
            } else {
                set_settings_visible(&sb, true); sk.set_visible_child_name("settings");
                for (_, gb) in &nb { set_nav_active(gb, false); }
            }
            apply_responsive_size(&w, &sc); position_window(&w, &cp.borrow());
        });
    }
    { let tx = cmd_tx.clone(); let sp = Rc::clone(&sync_pill); btn_refresh.connect_clicked(move |_| { sp(true); let _ = tx.send(WorkerCmd::Refresh); }); }
    {
        let tx = cmd_tx; let st = Rc::clone(&state); let gr = Rc::clone(&grace_until); let sf = Rc::clone(&sync_fn);
        btn_power.connect_clicked(move |_| {
            let next = { let mut s = st.borrow_mut(); s.power = !s.power; s.power };
            *gr.borrow_mut() = Instant::now() + Duration::from_millis(1800);
            sf(); let _ = tx.send(WorkerCmd::Set(vec![("power".into(), next.to_string())]));
        });
    }
    let w = window.clone();
    window.connect_key_press_event(move |_, e| {
        if e.keyval() == gtk::gdk::keys::constants::Escape { w.hide(); return gtk::glib::Propagation::Stop; }
        gtk::glib::Propagation::Proceed
    });
    let cfg = Rc::clone(&cfg_rc);
    window.connect_focus_out_event(move |win, _| { if cfg.borrow().close_on_focus_out { win.hide(); } gtk::glib::Propagation::Proceed });

    sync_vis(); sync_fn();
    HudWindow { window, settings_box, scroll, stack, state, grace_until, sleep_deadline: scenes.sleep_deadline, lbl_timer: scenes.lbl_timer, sync: sync_fn, sync_pill }
}
