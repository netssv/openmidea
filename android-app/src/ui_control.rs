use crate::config::Lang;
use crate::i18n::tr;
use crate::models::AcState;
use crate::power_est::PowerSample;
use crate::theme::{card_frame, Palette};
use crate::ui_fan::render_fan_speed_grid;
use crate::ui_gauge::render_temp_gauge;
use crate::ui_mode::render_mode_row;
use crate::ui_swing::render_vertical_angle_row;
use egui::{Button, RichText, Ui};

fn seg_btn(ui: &mut Ui, p: Palette, label: &str, active: bool, enabled: bool) -> bool {
    let fill = if active { p.accent } else { p.bg };
    let txt = if active {
        p.accent_ink
    } else if enabled {
        p.muted
    } else {
        p.muted.gamma_multiply(0.45)
    };
    let btn = Button::new(RichText::new(label).color(txt).size(13.0).strong())
        .fill(fill)
        .min_size(egui::vec2(64.0, 36.0));
    ui.add_enabled(enabled, btn).clicked()
}

pub fn render_control_tab(
    ui: &mut Ui,
    p: Palette,
    st: &AcState,
    sample: PowerSample,
    lang: Lang,
    send: &mut dyn FnMut(&str, &str),
) {
    // Hero temperature readout + tactile horizontal slider card
    card_frame(p).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            if let Some(next_temp) = render_temp_gauge(ui, p, st, lang) {
                send("target_temperature", &format!("{next_temp:.1}"));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 8.0) / 2.0;
                let minus = Button::new(RichText::new("− 0.5°").size(15.0).strong().color(p.ink))
                    .fill(p.bg)
                    .stroke(egui::Stroke::new(1.0_f32, p.border))
                    .rounding(egui::Rounding::same(10.0))
                    .min_size(egui::vec2(w, 40.0));
                if ui.add_enabled(st.power, minus).clicked() {
                    let next = (st.target_temperature - 0.5).max(st.min_temp);
                    send("target_temperature", &format!("{next:.1}"));
                }
                let plus = Button::new(RichText::new("+ 0.5°").size(15.0).strong().color(p.ink))
                    .fill(p.bg)
                    .stroke(egui::Stroke::new(1.0_f32, p.border))
                    .rounding(egui::Rounding::same(10.0))
                    .min_size(egui::vec2(w, 40.0));
                if ui.add_enabled(st.power, plus).clicked() {
                    let next = (st.target_temperature + 0.5).min(st.max_temp);
                    send("target_temperature", &format!("{next:.1}"));
                }
            });
            ui.add_space(6.0);
            let pwr_txt = format!(
                "{} ~{:.0} W · {}",
                tr(lang, "Consumo est.", "Est. power"),
                sample.watts,
                sample.phase.label()
            );
            let pwr_color = if st.power { p.ochre } else { p.muted };
            ui.label(RichText::new(pwr_txt).color(pwr_color).size(12.5).strong());
        });
    });

    ui.add_space(8.0);

    // Mode card
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new(tr(lang, "MODO", "MODE")).color(p.muted).size(11.0).strong());
        ui.add_space(4.0);
        render_mode_row(ui, p, &st.mode, st.power, lang, send);
    });

    ui.add_space(8.0);

    // Fan speed card with smart grey-out when TURBO is active
    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr(lang, "VENTILADOR", "FAN")).color(p.muted).size(11.0).strong());
            if st.turbo {
                ui.label(
                    RichText::new(tr(lang, "TURBO controla el ventilador", "TURBO overrides fan speed"))
                        .color(p.ochre)
                        .size(11.0),
                );
            }
        });
        let fan_enabled = st.power && !st.turbo;
        ui.add_space(4.0);
        render_fan_speed_grid(ui, p, &st.fan_speed, fan_enabled, lang, send);
    });

    ui.add_space(8.0);

    // Swing card (vertical only — unit lacks motorized horizontal louvers)
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new(tr(lang, "OSCILACIÓN", "SWING")).color(p.muted).size(11.0).strong());
        ui.horizontal_wrapped(|ui| {
            for (k, lbl) in [
                ("off", tr(lang, "Fijo", "Fixed")),
                ("vertical", "Vert."),
            ] {
                if seg_btn(ui, p, lbl, st.swing_mode == k, st.power) {
                    send("swing_mode", k);
                }
            }
        });
        ui.add_space(6.0);
        render_vertical_angle_row(ui, p, st.vertical_swing_angle, &st.swing_mode, st.power, send);
    });
}
