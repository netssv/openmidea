use crate::config::{save_config, AppConfig};
use crate::power_profile::PowerConfig;
use crate::ui_controls::{make_section_label, set_active_style};
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

fn add_spin_row(
    grid: &gtk::Grid,
    row: i32,
    label: &str,
    min: f64,
    max: f64,
    step: f64,
    digits: u32,
    value: f64,
) -> gtk::SpinButton {
    let lbl = gtk::Label::new(Some(label));
    lbl.set_halign(gtk::Align::Start);
    lbl.style_context().add_class("midea-tech-k");

    let adj = gtk::Adjustment::new(value, min, max, step, step * 5.0, 0.0);
    let spin = gtk::SpinButton::new(Some(&adj), step, digits);
    spin.set_halign(gtk::Align::End);
    spin.set_width_chars(5);
    spin.set_numeric(true);
    spin.set_can_focus(true);

    grid.attach(&lbl, 0, row, 1, 1);
    grid.attach(&spin, 1, row, 1, 1);
    spin
}

pub fn build_power_tune_section(
    cfg_rc: &Rc<RefCell<AppConfig>>,
    sync_fn: &Rc<dyn Fn()>,
) -> gtk::Box {
    let wrap = gtk::Box::new(gtk::Orientation::Vertical, 6);
    wrap.pack_start(&make_section_label("CALIBRACIÓN DE CONSUMO"), false, false, 0);

    let btu_row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    btu_row.set_homogeneous(true);
    let mut btu_btns: Vec<(u32, gtk::Button)> = Vec::new();
    for (lbl, btu) in [("9k", 9000u32), ("11.5k", 11500), ("12k", 12000), ("18k", 18000), ("24k", 24000)] {
        let btn = gtk::Button::with_label(lbl);
        btn.set_can_focus(false);
        set_active_style(&btn, cfg_rc.borrow().power.btu_preset == btu, false);
        btu_row.pack_start(&btn, true, true, 0);
        btu_btns.push((btu, btn));
    }
    wrap.pack_start(&btu_row, false, false, 0);

    let grid = gtk::Grid::new();
    grid.set_column_spacing(8);
    grid.set_row_spacing(4);
    grid.set_hexpand(true);

    let c0 = cfg_rc.borrow().clone();
    let p0 = &c0.power;
    let sp_seer = add_spin_row(&grid, 0, "SEER", 10.0, 32.0, 0.5, 1, p0.seer);
    let sp_cal = add_spin_row(&grid, 1, "Factor ajuste (×)", 0.50, 1.50, 0.02, 2, p0.calibration);
    let sp_tariff = add_spin_row(&grid, 2, "Tarifa (/kWh)", 0.0, 5.0, 0.01, 2, c0.tariff_per_kwh);
    let sp_min = add_spin_row(&grid, 3, "Potencia mín. (W)", 50.0, 1000.0, 10.0, 0, p0.min_w);
    let sp_nom = add_spin_row(&grid, 4, "Potencia nom. (W)", 300.0, 4000.0, 10.0, 0, p0.nominal_w);
    let sp_max = add_spin_row(&grid, 5, "Potencia máx. (W)", 500.0, 5000.0, 10.0, 0, p0.max_w);
    let sp_stby = add_spin_row(&grid, 6, "Standby (W)", 0.0, 20.0, 0.5, 1, p0.standby_w);
    let sp_tau = add_spin_row(&grid, 7, "Inercia comp. (s)", 0.0, 600.0, 15.0, 0, p0.smoothing_secs as f64);
    for lbl_col in [&sp_seer, &sp_cal, &sp_tariff, &sp_min, &sp_nom, &sp_max, &sp_stby, &sp_tau] {
        lbl_col.set_hexpand(true);
    }
    wrap.pack_start(&grid, false, false, 0);

    let updating = Rc::new(RefCell::new(false));
    let wire = |sp: &gtk::SpinButton, f: Box<dyn Fn(&mut AppConfig, f64)>| {
        let cfg = Rc::clone(cfg_rc);
        let upd = Rc::clone(&updating);
        let sync = Rc::clone(sync_fn);
        sp.connect_value_changed(move |b| {
            if *upd.borrow() { return; }
            {
                let mut c = cfg.borrow_mut();
                f(&mut c, b.value());
                save_config(&c);
            }
            sync();
        });
    };

    wire(&sp_seer, Box::new(|c, v| c.power.seer = v));
    wire(&sp_cal, Box::new(|c, v| c.power.calibration = v));
    wire(&sp_tariff, Box::new(|c, v| c.tariff_per_kwh = v));
    wire(&sp_min, Box::new(|c, v| c.power.min_w = v));
    wire(&sp_nom, Box::new(|c, v| c.power.nominal_w = v));
    wire(&sp_max, Box::new(|c, v| c.power.max_w = v));
    wire(&sp_stby, Box::new(|c, v| c.power.standby_w = v));
    wire(&sp_tau, Box::new(|c, v| c.power.smoothing_secs = v.max(0.0) as u64));

    for (btu, btn) in &btu_btns {
        let cfg = Rc::clone(cfg_rc);
        let upd = Rc::clone(&updating);
        let sync = Rc::clone(sync_fn);
        let group = btu_btns.clone();
        let (smin, snom, smax) = (sp_min.clone(), sp_nom.clone(), sp_max.clone());
        let target = *btu;
        btn.connect_clicked(move |_| {
            let (min_w, nom_w, max_w) = {
                let mut c = cfg.borrow_mut();
                c.power.apply_btu_preset(target);
                save_config(&c);
                (c.power.min_w, c.power.nominal_w, c.power.max_w)
            };
            *upd.borrow_mut() = true;
            smin.set_value(min_w); snom.set_value(nom_w); smax.set_value(max_w);
            *upd.borrow_mut() = false;
            for (b, w) in &group { set_active_style(w, *b == target, false); }
            sync();
        });
    }

    let btn_reset = gtk::Button::with_label("Restaurar MSAG-12CFN1CA · SEER 22");
    btn_reset.style_context().add_class("midea-btn");
    btn_reset.set_can_focus(false);
    {
        let cfg = Rc::clone(cfg_rc);
        let upd = Rc::clone(&updating);
        let sync = Rc::clone(sync_fn);
        let group = btu_btns;
        btn_reset.connect_clicked(move |_| {
            let def = PowerConfig::default();
            {
                let mut c = cfg.borrow_mut();
                c.power = def.clone();
                save_config(&c);
            }
            *upd.borrow_mut() = true;
            sp_seer.set_value(def.seer);
            sp_cal.set_value(def.calibration);
            sp_min.set_value(def.min_w);
            sp_nom.set_value(def.nominal_w);
            sp_max.set_value(def.max_w);
            sp_stby.set_value(def.standby_w);
            sp_tau.set_value(def.smoothing_secs as f64);
            *upd.borrow_mut() = false;
            for (b, w) in &group { set_active_style(w, *b == def.btu_preset, false); }
            sync();
        });
    }
    wrap.pack_start(&btn_reset, false, false, 0);

    wrap
}
