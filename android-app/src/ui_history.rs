use crate::config::AppConfig;
use crate::history::HistoryStore;
use crate::theme::{card_frame, Palette};
use egui::{Align2, FontId, Pos2, Rect, RichText, Rounding, Sense, Ui, Vec2};

pub fn render_history_tab(ui: &mut Ui, p: Palette, cfg: &AppConfig, hist: &HistoryStore) {
    let cur = &cfg.currency;
    let tariff = cfg.tariff_per_kwh.max(0.0);
    let month_kwh = hist.month_kwh();
    let proj_kwh = hist.projected_month_kwh();
    let lp = &hist.learned;

    // Summary metrics card
    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new("RESUMEN DE ENERGÍA").color(p.muted).size(11.0).strong());
        egui::Grid::new("hist_summary").num_columns(2).spacing([20.0, 8.0]).show(ui, |ui| {
            ui.label(RichText::new("Hoy").color(p.muted).size(12.0));
            ui.label(
                RichText::new(format!("{:.3} kWh · {cur}{:.2}", hist.today_kwh, hist.today_kwh * tariff))
                    .color(p.ink)
                    .strong(),
            );
            ui.end_row();
            ui.label(RichText::new("Mes").color(p.muted).size(12.0));
            ui.label(
                RichText::new(format!("{month_kwh:.2} kWh · {cur}{:.2}", month_kwh * tariff))
                    .color(p.ink)
                    .strong(),
            );
            ui.end_row();
            ui.label(RichText::new("Pico hoy").color(p.muted).size(12.0));
            ui.label(RichText::new(format!("{:.0} W", hist.today_peak_w)).color(p.ochre).strong());
            ui.end_row();
            ui.label(RichText::new("Proy. 30d").color(p.muted).size(12.0));
            ui.label(
                RichText::new(format!("{proj_kwh:.1} kWh · {cur}{:.2}", proj_kwh * tariff))
                    .color(p.muted)
                    .strong(),
            );
            ui.end_row();
        });
    });

    ui.add_space(8.0);

    // Learned device profile card (grows more accurate with usage)
    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new("PERFIL APRENDIDO DEL EQUIPO").color(p.muted).size(11.0).strong());
        ui.add_space(4.0);
        egui::Grid::new("hist_learned").num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
            ui.label(RichText::new("Confianza").color(p.muted).size(12.0));
            ui.label(RichText::new(lp.confidence_label()).color(p.sage).size(12.0).strong());
            ui.end_row();
            ui.label(RichText::new("Muestras reales").color(p.muted).size(12.0));
            ui.label(RichText::new(format!("{} ({} min)", lp.sample_count, lp.telemetry_secs / 60)).color(p.ink).size(12.0).strong());
            ui.end_row();
            if let Some(avg_w) = lp.avg_watts() {
                ui.label(RichText::new("Promedio activo").color(p.muted).size(12.0));
                ui.label(RichText::new(format!("{avg_w:.0} W")).color(p.ink).size(12.0).strong());
                ui.end_row();
            }
            if let Some(avg_hz) = lp.avg_freq_hz() {
                ui.label(RichText::new("Frec. promedio").color(p.muted).size(12.0));
                ui.label(RichText::new(format!("{avg_hz:.1} Hz")).color(p.ink).size(12.0).strong());
                ui.end_row();
            }
            if lp.min_observed_w > 0.0 && lp.max_observed_w > 0.0 {
                ui.label(RichText::new("Rango observado").color(p.muted).size(12.0));
                ui.label(
                    RichText::new(format!("{:.0}–{:.0} W", lp.min_observed_w, lp.max_observed_w))
                        .color(p.ink)
                        .size(12.0)
                        .strong(),
                );
                ui.end_row();
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new("Basado en telemetría real del compresor (Hz, A, V) y uso local acumulado. Sin contador kWh nativo (Grupo 4 vacío).")
                .color(p.muted)
                .size(10.5),
        );
    });

    ui.add_space(8.0);

    // 7-day matte bar chart using egui Painter
    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new("ÚLTIMOS 7 DÍAS (kWh)").color(p.muted).size(11.0).strong());
        let mut bars: Vec<(String, f64, bool)> = hist
            .daily
            .iter()
            .rev()
            .take(6)
            .rev()
            .map(|d| {
                let lbl = d.date.get(5..10).unwrap_or(&d.date).to_string();
                (lbl, d.kwh, false)
            })
            .collect();
        bars.push(("Hoy".into(), hist.today_kwh, true));

        let max_kwh = bars.iter().map(|b| b.1).fold(0.5f64, f64::max);
        let desired = Vec2::new(ui.available_width(), 140.0);
        let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
        let painter = ui.painter_at(rect);

        let count = bars.len() as f32;
        let slot = rect.width() / count.max(1.0);
        let bar_w = (slot * 0.56).min(34.0);
        let top_pad = 18.0;
        let bot_pad = 22.0;
        let plot_h = (rect.height() - top_pad - bot_pad).max(10.0);

        for (i, (label, val, is_today)) in bars.iter().enumerate() {
            let cx = rect.left() + slot * (i as f32 + 0.5);
            let frac = (*val / max_kwh) as f32;
            let h = (plot_h * frac).max(4.0);
            let bar_rect = Rect::from_min_max(
                Pos2::new(cx - bar_w / 2.0, rect.top() + top_pad + (plot_h - h)),
                Pos2::new(cx + bar_w / 2.0, rect.top() + top_pad + plot_h),
            );
            let color = if *is_today { p.accent } else { p.sage };
            painter.rect_filled(bar_rect, Rounding::same(6.0), color);
            painter.text(
                Pos2::new(cx, bar_rect.top() - 3.0),
                Align2::CENTER_BOTTOM,
                format!("{val:.2}"),
                FontId::proportional(10.0),
                p.ink,
            );
            painter.text(
                Pos2::new(cx, rect.bottom() - 4.0),
                Align2::CENTER_BOTTOM,
                label,
                FontId::proportional(10.0),
                if *is_today { p.accent } else { p.muted },
            );
        }
    });

    ui.add_space(8.0);

    // Daily list
    card_frame(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new("DETALLE DIARIO").color(p.muted).size(11.0).strong());
        ui.horizontal(|ui| {
            ui.label(RichText::new("Hoy (en curso)").color(p.accent).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{:.3} kWh · {cur}{:.2}", hist.today_kwh, hist.today_kwh * tariff))
                        .color(p.ink),
                );
            });
        });
        if hist.daily.is_empty() {
            ui.add_space(4.0);
            ui.label(
                RichText::new("Aún no hay días anteriores guardados. El historial se irá llenando con el uso real.")
                    .color(p.muted)
                    .size(11.5),
            );
        }
        for d in hist.daily.iter().rev().take(6) {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new(&d.date).color(p.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{:.2} kWh · {cur}{:.2}", d.kwh, d.kwh * tariff))
                            .color(p.ink),
                    );
                });
            });
        }
    });
}
