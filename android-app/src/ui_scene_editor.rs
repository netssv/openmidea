use crate::config::AppConfig;
use crate::scenes::{estimate_scene, save_scenes, CustomScene};
use crate::theme::{card_frame, Palette};
use crate::ui_scenes::SceneEditorState;
use egui::{Button, RichText, TextEdit, Ui};
use std::path::Path;

pub fn render_scene_editor(
    ui: &mut Ui,
    p: Palette,
    dir: &Path,
    cfg: &AppConfig,
    scenes: &mut Vec<CustomScene>,
    ed: &mut SceneEditorState,
    send_batch: &mut dyn FnMut(Vec<(String, String)>),
) {
    card_frame(p).show(ui, |ui| {
        let heading = if ed.editing.is_some() { "EDITAR ESCENA" } else { "CREADOR DE ESCENAS" };
        ui.label(RichText::new(heading).color(p.accent).size(11.0).strong());
        ui.add(
            TextEdit::singleline(&mut ed.draft.name)
                .hint_text("Nombre (ej. Dormir 26°)")
                .desired_width(ui.available_width()),
        );
        ui.checkbox(&mut ed.draft.power, "Encender equipo");
        if ed.draft.power {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Modo:").color(p.muted).size(12.0));
                for (k, lbl) in [("cool", "Frío"), ("dry", "Seco"), ("auto", "Auto"), ("fan", "Vent.")] {
                    if ui.selectable_label(ed.draft.mode == k, lbl).clicked() {
                        ed.draft.mode = k.into();
                    }
                }
            });
            ui.add(egui::Slider::new(&mut ed.draft.target_temp, 16.0..=30.0).step_by(0.5).text("°C"));
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Gear:").color(p.muted).size(12.0));
                for g in [50u8, 75, 100] {
                    if ui.selectable_label(ed.draft.rate_select == g, format!("{g}%")).clicked() {
                        ed.draft.rate_select = g;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Vent:").color(p.muted).size(12.0));
                for (k, lbl) in [
                    ("silent", "Silencio"), ("low", "Bajo"), ("medium", "Medio"),
                    ("high", "Alto"), ("auto", "Auto"),
                ] {
                    if ui.selectable_label(ed.draft.fan_speed == k, lbl).clicked() {
                        ed.draft.fan_speed = k.into();
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut ed.draft.eco, "ECO");
                ui.checkbox(&mut ed.draft.turbo, "Turbo");
                ui.checkbox(&mut ed.draft.breeze_away, "Breeze");
                ui.checkbox(&mut ed.draft.purifier, "Ionizador");
                ui.checkbox(&mut ed.draft.display_on, "LED");
                ui.checkbox(&mut ed.draft.sound, "Sonido");
            });
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Ref. SV:").color(p.muted).size(11.5));
            for (t, lbl) in [(24.0, "Noche 24°"), (28.0, "Prom. 28°"), (32.0, "Calor 32°")] {
                if ui.selectable_label((ed.outdoor_c - t).abs() < 0.1, lbl).clicked() {
                    ed.outdoor_c = t;
                }
            }
        });
        let m = estimate_scene(&ed.draft, &cfg.power, ed.outdoor_c);
        let col = if m.saturated { p.ochre } else { p.sage };
        ui.label(
            RichText::new(format!(
                "Est: {:.0} W · {:.0} kJ/h · {:.2} kWh/8h ({}{:.2})",
                m.avg_w, m.kj_h, m.kwh_8h, cfg.currency, m.kwh_8h * cfg.tariff_per_kwh
            ))
            .color(p.ink)
            .size(12.0),
        );
        if m.cop > 0.0 {
            ui.label(RichText::new(format!("COP {:.2} · {}", m.cop, m.note)).color(col).size(11.5));
        } else {
            ui.label(RichText::new(m.note).color(p.muted).size(11.5));
        }
        ui.horizontal(|ui| {
            let save_btn = Button::new(RichText::new("Guardar").color(p.accent_ink).strong()).fill(p.accent);
            if ui.add(save_btn).clicked() {
                if ed.draft.name.trim().is_empty() {
                    ed.status = "Escribe un nombre.".into();
                } else {
                    ed.draft.name = ed.draft.name.trim().to_string();
                    if let Some(idx) = ed.editing { scenes[idx] = ed.draft.clone(); }
                    else { scenes.push(ed.draft.clone()); }
                    save_scenes(dir, scenes);
                    ed.editing = None;
                    ed.open = false;
                    ed.status.clear();
                }
            }
            if ui.button("Probar ahora").clicked() { send_batch(ed.draft.to_batch()); }
            if ui.button("Cancelar").clicked() { ed.editing = None; ed.open = false; }
        });
        if !ed.status.is_empty() {
            ui.label(RichText::new(&ed.status).color(p.ochre).size(11.5));
        }
    });
}
