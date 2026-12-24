use crate::config::{AppConfig, ThemeMode};
use crate::history::HistoryStore;
use crate::theme::palette;
use crate::ui_controls::make_section_label;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
struct ChartBar {
    label: String,
    kwh: f64,
    is_today: bool,
}

pub struct HistoryWidgets {
    pub wrap: gtk::Box,
    pub lbl_summary: gtk::Label,
    pub lbl_peak: gtk::Label,
    pub lbl_learned: gtk::Label,
    pub list_box: gtk::Box,
    bars: Rc<RefCell<Vec<ChartBar>>>,
    theme: Rc<RefCell<ThemeMode>>,
    chart: gtk::DrawingArea,
}

fn hex_rgb(hex: &str) -> (f64, f64, f64) {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return (0.85, 0.42, 0.22);
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(217) as f64 / 255.0;
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(107) as f64 / 255.0;
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(56) as f64 / 255.0;
    (r, g, b)
}

pub fn build_history_tab() -> HistoryWidgets {
    let wrap = gtk::Box::new(gtk::Orientation::Vertical, 8);

    let sum_card = gtk::Box::new(gtk::Orientation::Vertical, 4);
    sum_card.style_context().add_class("midea-card");
    sum_card.pack_start(&make_section_label("CONSUMO ACUMULADO"), false, false, 0);
    let lbl_summary = gtk::Label::new(Some("Hoy: 0.00 kWh · Mes: 0.0 kWh"));
    lbl_summary.set_halign(gtk::Align::Start);
    lbl_summary.style_context().add_class("midea-metric");
    let lbl_peak = gtk::Label::new(Some("Pico hoy: 0 W · Proy. mes: 0 kWh"));
    lbl_peak.set_halign(gtk::Align::Start);
    lbl_peak.style_context().add_class("midea-tech-k");
    let lbl_learned = gtk::Label::new(Some("Perfil aprendido: Sin datos reales aún"));
    lbl_learned.set_halign(gtk::Align::Start);
    lbl_learned.style_context().add_class("midea-tech-k");
    sum_card.pack_start(&lbl_summary, false, false, 0);
    sum_card.pack_start(&lbl_peak, false, false, 0);
    sum_card.pack_start(&lbl_learned, false, false, 0);
    wrap.pack_start(&sum_card, false, false, 0);

    let chart_card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    chart_card.style_context().add_class("midea-card");
    chart_card.pack_start(&make_section_label("ÚLTIMOS 7 DÍAS (kWh)"), false, false, 0);
    let chart = gtk::DrawingArea::new();
    chart.set_size_request(-1, 110);
    let bars: Rc<RefCell<Vec<ChartBar>>> = Rc::new(RefCell::new(Vec::new()));
    let theme: Rc<RefCell<ThemeMode>> = Rc::new(RefCell::new(ThemeMode::Matte));

    {
        let bars_c = Rc::clone(&bars);
        let theme_c = Rc::clone(&theme);
        chart.connect_draw(move |area, cr| {
            let w = area.allocated_width() as f64;
            let h = area.allocated_height() as f64;
            let p = palette(*theme_c.borrow());
            let (ink_r, ink_g, ink_b) = hex_rgb(p.ink);
            let (mut_r, mut_g, mut_b) = hex_rgb(p.muted);
            let (acc_r, acc_g, acc_b) = hex_rgb(p.accent);
            let (sag_r, sag_g, sag_b) = hex_rgb(p.sage);

            let items = bars_c.borrow();
            if items.is_empty() {
                return gtk::glib::Propagation::Proceed;
            }
            let max_kwh = items.iter().map(|b| b.kwh).fold(0.5_f64, f64::max);
            let top_pad = 16.0;
            let bot_pad = 20.0;
            let plot_h = (h - top_pad - bot_pad).max(16.0);
            let slot_w = w / items.len() as f64;
            let bar_w = (slot_w * 0.54).clamp(10.0, 34.0);

            // Baseline
            cr.set_source_rgba(mut_r, mut_g, mut_b, 0.35);
            cr.set_line_width(1.0);
            cr.move_to(2.0, top_pad + plot_h + 0.5);
            cr.line_to(w - 2.0, top_pad + plot_h + 0.5);
            let _ = cr.stroke();

            cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
            cr.set_font_size(9.5);
            for (i, b) in items.iter().enumerate() {
                let cx = slot_w * (i as f64 + 0.5);
                let bh = ((b.kwh / max_kwh) * plot_h).max(if b.kwh > 0.0 { 3.0 } else { 1.0 });
                let x = cx - bar_w / 2.0;
                let y = top_pad + plot_h - bh;
                if b.is_today {
                    cr.set_source_rgb(acc_r, acc_g, acc_b);
                } else {
                    cr.set_source_rgb(sag_r, sag_g, sag_b);
                }
                cr.rectangle(x, y, bar_w, bh);
                let _ = cr.fill();

                let v_txt = format!("{:.1}", b.kwh);
                if let Ok(ext) = cr.text_extents(&v_txt) {
                    cr.set_source_rgb(ink_r, ink_g, ink_b);
                    cr.move_to(cx - ext.width() / 2.0, (y - 3.0).max(10.0));
                    let _ = cr.show_text(&v_txt);
                }
                if let Ok(ext) = cr.text_extents(&b.label) {
                    cr.set_source_rgb(mut_r, mut_g, mut_b);
                    cr.move_to(cx - ext.width() / 2.0, h - 5.0);
                    let _ = cr.show_text(&b.label);
                }
            }
            gtk::glib::Propagation::Proceed
        });
    }
    chart_card.pack_start(&chart, false, false, 0);
    wrap.pack_start(&chart_card, false, false, 0);

    let list_card = gtk::Box::new(gtk::Orientation::Vertical, 4);
    list_card.style_context().add_class("midea-card");
    list_card.pack_start(&make_section_label("REGISTRO DIARIO"), false, false, 0);
    let list_box = gtk::Box::new(gtk::Orientation::Vertical, 3);
    list_card.pack_start(&list_box, false, false, 0);
    wrap.pack_start(&list_card, false, false, 0);

    HistoryWidgets { wrap, lbl_summary, lbl_peak, lbl_learned, list_box, bars, theme, chart }
}

pub fn update_history_tab(hw: &HistoryWidgets, hist: &HistoryStore, cfg: &AppConfig) {
    *hw.theme.borrow_mut() = cfg.theme;
    let m_kwh = hist.month_kwh();
    let proj_kwh = hist.projected_month_kwh();
    let tariff = cfg.tariff_per_kwh.max(0.0);
    hw.lbl_summary.set_text(&format!(
        "Hoy {:.2} kWh · Mes {m_kwh:.1} kWh",
        hist.today_kwh
    ));
    hw.lbl_peak.set_text(&format!(
        "Pico hoy: {:.0} W · Proy.: ~{proj_kwh:.0} kWh ({}{:.2})",
        hist.today_peak_w,
        cfg.currency_symbol,
        proj_kwh * tariff
    ));
    let lp = &hist.learned;
    let avg_w = lp.avg_watts().map_or("--".into(), |w| format!("{w:.0} W"));
    let avg_hz = lp.avg_freq_hz().map_or("--".into(), |f| format!("{f:.0} Hz"));
    hw.lbl_learned.set_text(&format!(
        "Aprendido: {} · prom {avg_w} · {avg_hz}",
        lp.confidence_label()
    ));

    let mut bars: Vec<ChartBar> = Vec::new();
    let past_take = hist.daily.len().saturating_sub(6);
    for d in &hist.daily[past_take..] {
        let lbl = d.date.get(5..10).unwrap_or(&d.date).to_string();
        bars.push(ChartBar { label: lbl, kwh: d.kwh, is_today: false });
    }
    bars.push(ChartBar { label: "Hoy".into(), kwh: hist.today_kwh, is_today: true });
    *hw.bars.borrow_mut() = bars;
    hw.chart.queue_draw();

    for child in hw.list_box.children() {
        hw.list_box.remove(&child);
    }
    let add_entry = |date: &str, kwh: f64, peak_w: f64| {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let k = gtk::Label::new(Some(date));
        k.set_halign(gtk::Align::Start);
        k.style_context().add_class("midea-tech-k");
        let v = gtk::Label::new(Some(&format!(
            "{kwh:.2} kWh · {}{:.2} · p{peak_w:.0}W",
            cfg.currency_symbol,
            kwh * tariff
        )));
        v.set_halign(gtk::Align::End);
        v.style_context().add_class("midea-tech-v");
        row.pack_start(&k, true, true, 0);
        row.pack_start(&v, false, false, 0);
        hw.list_box.pack_start(&row, false, false, 0);
    };
    add_entry("Hoy (en curso)", hist.today_kwh, hist.today_peak_w);
    for d in hist.daily.iter().rev().take(6) {
        add_entry(&d.date, d.kwh, d.peak_w);
    }
    hw.list_box.show_all();
}
