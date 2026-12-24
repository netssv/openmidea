use crate::config::AppConfig;
use crate::models::{AcState, WorkerCmd};
use crate::scenes::{estimate_scene, load_scenes, save_scenes, CustomScene};
use crate::ui_controls::make_section_label;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

fn render_scene_list(
    list_box: &gtk::Box,
    scenes_rc: &Rc<RefCell<Vec<CustomScene>>>,
    cfg_rc: &Rc<RefCell<AppConfig>>,
    state_rc: &Rc<RefCell<AcState>>,
    grace_rc: &Rc<RefCell<Instant>>,
    cmd_tx: &Sender<WorkerCmd>,
    sync_fn: &Rc<dyn Fn()>,
) {
    for child in list_box.children() {
        list_box.remove(&child);
    }
    let pcfg = cfg_rc.borrow().power.clone();
    let t_out = state_rc.borrow().outdoor_temperature.unwrap_or(28.0);
    let snapshot = scenes_rc.borrow().clone();

    if snapshot.is_empty() {
        let empty = gtk::Label::new(Some("Sin escenas personalizadas guardadas."));
        empty.set_halign(gtk::Align::Start);
        empty.style_context().add_class("midea-tech-k");
        list_box.pack_start(&empty, false, false, 0);
        list_box.show_all();
        return;
    }

    for (idx, sc) in snapshot.into_iter().enumerate() {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let col = gtk::Box::new(gtk::Orientation::Vertical, 1);
        let metrics = estimate_scene(&sc, &pcfg, t_out);
        let title = gtk::Label::new(Some(&sc.name));
        title.set_halign(gtk::Align::Start);
        title.style_context().add_class("midea-tech-v");
        let detail = gtk::Label::new(Some(&format!(
            "~{:.0} W · {:.0} kJ/h · {:.2} kWh/8h · COP {:.1}",
            metrics.avg_w, metrics.kj_h, metrics.kwh_8h, metrics.cop
        )));
        detail.set_halign(gtk::Align::Start);
        detail.style_context().add_class("midea-tech-k");
        let note = gtk::Label::new(Some(metrics.note));
        note.set_halign(gtk::Align::Start);
        note.style_context().add_class(if metrics.saturated { "midea-tech-warn" } else { "midea-tech-k" });
        col.pack_start(&title, false, false, 0);
        col.pack_start(&detail, false, false, 0);
        col.pack_start(&note, false, false, 0);

        let btn_apply = gtk::Button::with_label("▶");
        btn_apply.style_context().add_class("midea-btn");
        btn_apply.set_can_focus(false);
        {
            let sc_c = sc.clone();
            let tx = cmd_tx.clone();
            let st = Rc::clone(state_rc);
            let gr = Rc::clone(grace_rc);
            let sync = Rc::clone(sync_fn);
            btn_apply.connect_clicked(move |_| {
                {
                    let mut s = st.borrow_mut();
                    s.power = sc_c.power;
                    if sc_c.power {
                        s.mode = sc_c.mode.clone();
                        s.target_temperature = sc_c.target_temp;
                        s.fan_speed = sc_c.fan_speed.clone();
                        s.rate_select = sc_c.rate_select;
                        s.eco = sc_c.eco;
                        s.turbo = sc_c.turbo;
                        s.breeze_away = sc_c.breeze_away;
                        s.purifier = sc_c.purifier;
                        s.display_on = sc_c.display_on;
                        s.sound = sc_c.sound;
                    }
                }
                *gr.borrow_mut() = Instant::now() + Duration::from_millis(2200);
                sync();
                let _ = tx.send(WorkerCmd::Set(sc_c.to_batch()));
            });
        }

        let btn_del = gtk::Button::with_label("×");
        btn_del.style_context().add_class("midea-icon-btn");
        btn_del.set_can_focus(false);
        {
            let lb = list_box.clone();
            let sr = Rc::clone(scenes_rc);
            let cr = Rc::clone(cfg_rc);
            let st = Rc::clone(state_rc);
            let gr = Rc::clone(grace_rc);
            let tx = cmd_tx.clone();
            let sy = Rc::clone(sync_fn);
            btn_del.connect_clicked(move |_| {
                {
                    let mut list = sr.borrow_mut();
                    if idx < list.len() {
                        list.remove(idx);
                        save_scenes(&list);
                    }
                }
                render_scene_list(&lb, &sr, &cr, &st, &gr, &tx, &sy);
            });
        }

        row.pack_start(&col, true, true, 0);
        row.pack_start(&btn_apply, false, false, 0);
        row.pack_start(&btn_del, false, false, 0);
        list_box.pack_start(&row, false, false, 0);
    }
    list_box.show_all();
}

pub fn build_custom_scenes_section(
    cfg_rc: &Rc<RefCell<AppConfig>>,
    cmd_tx: &Sender<WorkerCmd>,
    state_rc: &Rc<RefCell<AcState>>,
    grace_rc: &Rc<RefCell<Instant>>,
    sync_fn: &Rc<dyn Fn()>,
) -> gtk::Box {
    let wrap = gtk::Box::new(gtk::Orientation::Vertical, 6);
    wrap.pack_start(&make_section_label("ESCENAS PERSONALIZADAS"), false, false, 0);

    let scenes_rc = Rc::new(RefCell::new(load_scenes()));
    let list_box = gtk::Box::new(gtk::Orientation::Vertical, 4);
    render_scene_list(&list_box, &scenes_rc, cfg_rc, state_rc, grace_rc, cmd_tx, sync_fn);

    let add_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some("Nombre (ej. Siesta)"));
    let btn_save = gtk::Button::with_label("+ Guardar actual");
    btn_save.style_context().add_class("midea-btn");
    btn_save.set_can_focus(false);
    add_row.pack_start(&entry, true, true, 0);
    add_row.pack_start(&btn_save, false, false, 0);

    {
        let lb = list_box.clone();
        let sr = Rc::clone(&scenes_rc);
        let cr = Rc::clone(cfg_rc);
        let st = Rc::clone(state_rc);
        let gr = Rc::clone(grace_rc);
        let tx = cmd_tx.clone();
        let sy = Rc::clone(sync_fn);
        let ent = entry.clone();
        btn_save.connect_clicked(move |_| {
            let raw = ent.text().to_string();
            let name = raw.trim();
            if name.is_empty() {
                return;
            }
            let s = st.borrow().clone();
            let next = CustomScene {
                name: name.to_string(),
                power: s.power,
                mode: s.mode,
                target_temp: s.target_temperature,
                rate_select: s.rate_select,
                fan_speed: s.fan_speed,
                eco: s.eco,
                turbo: s.turbo,
                breeze_away: s.breeze_away,
                purifier: s.purifier,
                display_on: s.display_on,
                sound: s.sound,
            };
            {
                let mut list = sr.borrow_mut();
                list.push(next);
                save_scenes(&list);
            }
            ent.set_text("");
            render_scene_list(&lb, &sr, &cr, &st, &gr, &tx, &sy);
        });
    }

    wrap.pack_start(&list_box, false, false, 0);
    wrap.pack_start(&add_row, false, false, 0);
    wrap
}
