use crate::models::{AcState, WorkerCmd};
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

pub fn make_section_label(text: &str) -> gtk::Label {
    let lbl = gtk::Label::new(Some(text));
    lbl.set_halign(gtk::Align::Start);
    lbl.style_context().add_class("midea-kicker");
    lbl
}

pub fn set_active_style(btn: &gtk::Button, active: bool, sage: bool) {
    let ctx = btn.style_context();
    ctx.remove_class("midea-btn");
    ctx.remove_class("midea-btn-active");
    ctx.remove_class("midea-btn-sage");
    if active {
        ctx.add_class(if sage { "midea-btn-sage" } else { "midea-btn-active" });
    } else {
        ctx.add_class("midea-btn");
    }
}

pub fn build_segmented_row(
    items: &[(&str, &str)],
    key: &'static str,
    cmd_tx: &Sender<WorkerCmd>,
    state_rc: &Rc<RefCell<AcState>>,
    grace_rc: &Rc<RefCell<Instant>>,
    sync_fn: &Rc<dyn Fn()>,
) -> (gtk::Box, Vec<(String, gtk::Button)>) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    row.set_homogeneous(true);
    let mut buttons = Vec::new();

    for &(value, label) in items {
        let btn = gtk::Button::with_label(label);
        btn.style_context().add_class("midea-btn");
        btn.set_can_focus(false);
        row.pack_start(&btn, true, true, 0);

        let val_s = value.to_string();
        let tx = cmd_tx.clone();
        let st = Rc::clone(state_rc);
        let gr = Rc::clone(grace_rc);
        let sync = Rc::clone(sync_fn);

        btn.connect_clicked(move |_| {
            {
                let mut s = st.borrow_mut();
                match key {
                    "mode" => s.mode = val_s.clone(),
                    "fan_speed" => s.fan_speed = val_s.clone(),
                    "swing_mode" => s.swing_mode = val_s.clone(),
                    "rate_select" => {
                        if let Ok(v) = val_s.parse::<u8>() {
                            s.rate_select = v;
                        }
                    }
                    _ => {}
                }
            }
            *gr.borrow_mut() = Instant::now() + Duration::from_millis(1800);
            sync();
            let _ = tx.send(WorkerCmd::Set(vec![(key.to_string(), val_s.clone())]));
        });

        buttons.push((value.to_string(), btn));
    }

    (row, buttons)
}

pub fn build_bool_grid(
    items: &[(&str, &str)],
    cmd_tx: &Sender<WorkerCmd>,
    state_rc: &Rc<RefCell<AcState>>,
    grace_rc: &Rc<RefCell<Instant>>,
    sync_fn: &Rc<dyn Fn()>,
) -> (gtk::Grid, Vec<(String, gtk::Button)>) {
    let grid = gtk::Grid::new();
    grid.set_column_spacing(6);
    grid.set_row_spacing(6);
    grid.set_column_homogeneous(true);
    let mut buttons = Vec::new();

    for (idx, &(key, label)) in items.iter().enumerate() {
        let btn = gtk::Button::with_label(label);
        btn.style_context().add_class("midea-btn");
        btn.set_can_focus(false);
        grid.attach(&btn, (idx % 3) as i32, (idx / 3) as i32, 1, 1);

        let key_s = key.to_string();
        let tx = cmd_tx.clone();
        let st = Rc::clone(state_rc);
        let gr = Rc::clone(grace_rc);
        let sync = Rc::clone(sync_fn);

        btn.connect_clicked(move |_| {
            let next_val = {
                let mut s = st.borrow_mut();
                let target = match key_s.as_str() {
                    "eco" => &mut s.eco,
                    "turbo" => &mut s.turbo,
                    "breeze_away" => &mut s.breeze_away,
                    "purifier" => &mut s.purifier,
                    "display_on" => &mut s.display_on,
                    "sound" => &mut s.sound,
                    _ => return,
                };
                *target = !*target;
                *target
            };
            *gr.borrow_mut() = Instant::now() + Duration::from_millis(1800);
            sync();
            let _ = tx.send(WorkerCmd::Set(vec![(key_s.clone(), next_val.to_string())]));
        });

        buttons.push((key.to_string(), btn));
    }

    (grid, buttons)
}
