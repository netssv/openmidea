use crate::models::AcState;
use crate::theme::{card_frame, Palette};
use egui::{Button, RichText, Ui};

fn toggle_row(ui: &mut Ui, p: Palette, title: &str, subtitle: &str, on: bool) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).color(p.ink).size(14.0).strong());
            ui.label(RichText::new(subtitle).color(p.muted).size(11.5));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let lbl = if on { "ON" } else { "OFF" };
            let fill = if on { p.sage } else { p.bg };
            let btn = Button::new(RichText::new(lbl).color(p.ink).strong())
                .fill(fill)
                .min_size(egui::vec2(58.0, 32.0));
            clicked = ui.add(btn).clicked();
        });
    });
    clicked
}

pub fn render_options_tab(
    ui: &mut Ui,
    p: Palette,
    st: &AcState,
    send: &mut dyn FnMut(&str, &str),
) {
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("POTENCIA (GEAR)").color(p.muted).size(11.0).strong());
        ui.label(
            RichText::new("Limita el techo de consumo del compresor inverter.")
                .color(p.muted)
                .size(11.5),
        );
        ui.horizontal(|ui| {
            for (val, lbl) in [(50u8, "50%"), (75, "75%"), (100, "100%")] {
                let active = st.rate_select == val;
                let txt = if active { p.accent_ink } else { p.ink };
                let btn = Button::new(RichText::new(lbl).color(txt).strong())
                    .fill(if active { p.accent } else { p.bg })
                    .min_size(egui::vec2(72.0, 38.0));
                if ui.add_enabled(st.power && !st.turbo, btn).clicked() {
                    send("rate_select", &val.to_string());
                }
            }
        });
        ui.add_space(4.0);
        let live_hz = match (st.compressor_freq_hz, st.compressor_current_a, st.compressor_voltage_v) {
            (Some(hz), Some(a), Some(v)) => {
                let tag = if hz <= 20 && st.power { " · mín." } else { "" };
                format!("Compresor en vivo: {hz} Hz{tag} · {a} A · {v} V")
            }
            (Some(hz), Some(a), None) => format!("Compresor en vivo: {hz} Hz · {a} A"),
            (Some(hz), None, None) => format!("Compresor en vivo: {hz} Hz"),
            _ => "Compresor en vivo: sin telemetría".into(),
        };
        let hz_col = if st.compressor_freq_hz.is_some() { p.sage } else { p.muted };
        ui.label(RichText::new(live_hz).color(hz_col).size(12.0).strong());
        ui.label(
            RichText::new("Nota: 0xB1 no devuelve Gear; verificá el efecto de 50/75/100% con los Hz y A en vivo.")
                .color(p.muted)
                .size(10.5),
        );
    });

    ui.add_space(8.0);

    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("FUNCIONES Y EXTRAS").color(p.muted).size(11.0).strong());
        if toggle_row(ui, p, "ECO", "Ahorro de energía automático", st.eco) {
            send("eco", if st.eco { "false" } else { "true" });
        }
        ui.separator();
        if toggle_row(ui, p, "Turbo", "Máxima potencia temporal", st.turbo) {
            send("turbo", if st.turbo { "false" } else { "true" });
        }
        ui.separator();
        if toggle_row(ui, p, "Breeze Away", "Evita flujo de aire directo", st.breeze_away) {
            send("breeze_away", if st.breeze_away { "false" } else { "true" });
        }
        ui.separator();
        if toggle_row(ui, p, "Purificador", "Ionizador / filtro activo", st.purifier) {
            send("purifier", if st.purifier { "false" } else { "true" });
        }
        ui.separator();
        if toggle_row(ui, p, "Pantalla LED", "Indicador numérico en la unidad", st.display_on) {
            send("toggle_display", "true");
        }
        ui.separator();
        if toggle_row(ui, p, "Sonido", "Pitidos al recibir comandos", st.sound) {
            send("sound", if st.sound { "false" } else { "true" });
        }
    });
}
