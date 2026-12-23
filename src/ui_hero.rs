use crate::models::{AcState, WorkerCmd};
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

pub struct HeroWidgets {
    pub card: gtk::Box,
    pub lbl_target: gtk::Label,
    pub lbl_in: gtk::Label,
    pub lbl_out: gtk::Label,
    pub slider: gtk::Scale,
}

pub fn build_hero_card(
    cmd_tx: &Sender<WorkerCmd>,
    state: &Rc<RefCell<AcState>>,
    grace_until: &Rc<RefCell<Instant>>,
    updating_slider: &Rc<RefCell<bool>>,
    sync_dispatch: &Rc<dyn Fn()>,
) -> HeroWidgets {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    card.style_context().add_class("midea-card");

    let temp_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let btn_minus = gtk::Button::with_label("−");
    btn_minus.style_context().add_class("midea-icon-btn");
    btn_minus.set_can_focus(false);
    let lbl_target = gtk::Label::new(Some("--.-°"));
    lbl_target.style_context().add_class("midea-temp-big");
    let btn_plus = gtk::Button::with_label("+");
    btn_plus.style_context().add_class("midea-icon-btn");
    btn_plus.set_can_focus(false);

    temp_row.pack_start(&btn_minus, false, false, 0);
    temp_row.pack_start(&lbl_target, true, true, 0);
    temp_row.pack_start(&btn_plus, false, false, 0);
    card.pack_start(&temp_row, false, false, 0);

    let slider = gtk::Scale::with_range(gtk::Orientation::Horizontal, 16.0, 30.0, 0.5);
    slider.set_draw_value(false);
    slider.set_can_focus(false);
    slider.set_value(23.0);
    card.pack_start(&slider, false, false, 0);

    let metrics = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    metrics.set_homogeneous(true);
    let lbl_in = gtk::Label::new(Some("INT --.-°"));
    lbl_in.style_context().add_class("midea-metric");
    let lbl_out = gtk::Label::new(Some("EXT --.-°"));
    lbl_out.style_context().add_class("midea-metric");
    metrics.pack_start(&lbl_in, true, true, 0);
    metrics.pack_start(&lbl_out, true, true, 0);
    card.pack_start(&metrics, false, false, 0);

    let step_temp = |delta: f64| {
        let tx = cmd_tx.clone();
        let st = Rc::clone(state);
        let gr = Rc::clone(grace_until);
        let sync = Rc::clone(sync_dispatch);
        move |_: &gtk::Button| {
            let next = {
                let mut s = st.borrow_mut();
                s.target_temperature = (s.target_temperature + delta).clamp(16.0, 30.0);
                s.target_temperature
            };
            *gr.borrow_mut() = Instant::now() + Duration::from_millis(1800);
            sync();
            let _ = tx.send(WorkerCmd::Set(vec![(
                "target_temperature".into(),
                format!("{next:.1}"),
            )]));
        }
    };
    btn_minus.connect_clicked(step_temp(-0.5));
    btn_plus.connect_clicked(step_temp(0.5));

    {
        let st = Rc::clone(state);
        let lt = lbl_target.clone();
        let upd = Rc::clone(updating_slider);
        slider.connect_value_changed(move |sl| {
            if *upd.borrow() {
                return;
            }
            let val = (sl.value() * 2.0).round() / 2.0;
            st.borrow_mut().target_temperature = val;
            lt.set_text(&format!("{val:.1}°"));
        });
        let tx = cmd_tx.clone();
        let st2 = Rc::clone(state);
        let gr = Rc::clone(grace_until);
        slider.connect_button_release_event(move |_, _| {
            let val = st2.borrow().target_temperature;
            *gr.borrow_mut() = Instant::now() + Duration::from_millis(1800);
            let _ = tx.send(WorkerCmd::Set(vec![(
                "target_temperature".into(),
                format!("{val:.1}"),
            )]));
            gtk::glib::Propagation::Proceed
        });
    }

    HeroWidgets {
        card,
        lbl_target,
        lbl_in,
        lbl_out,
        slider,
    }
}
