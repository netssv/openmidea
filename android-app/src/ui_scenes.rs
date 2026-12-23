use crate::config::AppConfig;
use crate::scenes::{save_scenes, CustomScene};
use crate::theme::{card_frame, Palette};
use crate::ui_scene_editor::render_scene_editor;
use chrono::Local;
use egui::{Button, RichText, Ui};
use std::path::Path;

pub struct SceneEditorState {
    pub open: bool,
    pub editing: Option<usize>,
    pub draft: CustomScene,
    pub outdoor_c: f64,
    pub status: String,
}

impl Default for SceneEditorState {
    fn default() -> Self {
        Self {
            open: false,
            editing: None,
            draft: CustomScene::default(),
            outdoor_c: 28.0,
            status: String::new(),
        }
    }
}

fn preset_scenes() -> [(&'static str, &'static str, Vec<(&'static str, &'static str)>); 4] {
    [
        ("Eco Noche SV 26°", "Gear 50% · ECO · Silencio · LED off (~155 W)", vec![
            ("power", "true"), ("mode", "cool"), ("target_temperature", "26.0"),
            ("fan_speed", "silent"), ("rate_select", "50"), ("eco", "true"),
            ("turbo", "false"), ("display_on", "false"),
        ]),
        ("Confort Día SV 25°", "Gear 75% · Auto · Breeze Away (~386 W)", vec![
            ("power", "true"), ("mode", "cool"), ("target_temperature", "25.0"),
            ("fan_speed", "auto"), ("rate_select", "75"), ("breeze_away", "true"),
            ("eco", "false"), ("turbo", "false"),
        ]),
        ("Pico Calor SV 26°", "Gear 75% · Alto · ECO (~635 W máx)", vec![
            ("power", "true"), ("mode", "cool"), ("target_temperature", "26.0"),
            ("fan_speed", "high"), ("rate_select", "75"), ("eco", "true"),
            ("turbo", "false"),
        ]),
        ("Apagar todo", "Modo espera (standby)", vec![("power", "false")]),
    ]
}

pub fn render_scenes_tab(
    ui: &mut Ui,
    p: Palette,
    dir: &Path,
    cfg: &mut AppConfig,
    scenes: &mut Vec<CustomScene>,
    ed: &mut SceneEditorState,
    send_batch: &mut dyn FnMut(Vec<(String, String)>),
) {
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("ESCENAS RÁPIDAS (AUDITORÍA SV)").color(p.muted).size(11.0).strong());
        for (title, desc, kvs) in preset_scenes() {
            let btn = Button::new(RichText::new(format!("{title}\n{desc}")).color(p.ink).size(12.5))
                .fill(p.bg)
                .min_size(egui::vec2(ui.available_width(), 48.0));
            if ui.add(btn).clicked() {
                send_batch(kvs.into_iter().map(|(k, v)| (k.into(), v.into())).collect());
            }
        }
    });

    ui.add_space(8.0);
    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("MIS ESCENAS").color(p.muted).size(11.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let lbl = if ed.open { "Cerrar" } else { "+ Nueva" };
                if ui.button(RichText::new(lbl).color(p.accent).strong()).clicked() {
                    ed.open = !ed.open;
                    if ed.open && ed.editing.is_none() {
                        ed.draft = CustomScene::default();
                        ed.status.clear();
                    }
                }
            });
        });
        if scenes.is_empty() {
            ui.label(RichText::new("Sin escenas personalizadas todavía.").color(p.muted).size(12.0));
        }
        let mut del_idx = None;
        let mut edit_idx = None;
        for (i, sc) in scenes.iter().enumerate() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let btn = Button::new(RichText::new(format!("{}\n{}", sc.name, sc.summary())).color(p.ink).size(12.0))
                    .fill(p.bg)
                    .min_size(egui::vec2((ui.available_width() - 96.0).max(120.0), 44.0));
                if ui.add(btn).clicked() { send_batch(sc.to_batch()); }
                if ui.small_button("Editar").clicked() { edit_idx = Some(i); }
                if ui.small_button("✕").clicked() { del_idx = Some(i); }
            });
        }
        if let Some(i) = edit_idx {
            ed.draft = scenes[i].clone();
            ed.editing = Some(i);
            ed.open = true;
            ed.status.clear();
        }
        if let Some(i) = del_idx {
            scenes.remove(i);
            save_scenes(dir, scenes);
            if ed.editing == Some(i) { ed.editing = None; ed.open = false; }
        }
    });

    if ed.open {
        ui.add_space(8.0);
        render_scene_editor(ui, p, dir, cfg, scenes, ed, send_batch);
    }

    ui.add_space(8.0);
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("TEMPORIZADOR DE APAGADO").color(p.muted).size(11.0).strong());
        let now = Local::now().timestamp();
        if let Some(target) = cfg.sleep_target_epoch {
            let rem = (target - now).max(0);
            ui.label(RichText::new(format!("Apagado en {}h {:02}m", rem / 3600, (rem % 3600) / 60)).color(p.ochre).size(16.0).strong());
        } else {
            ui.label(RichText::new("Inactivo").color(p.muted).size(13.0));
        }
        ui.horizontal_wrapped(|ui| {
            for (mins, lbl) in [(30, "30m"), (60, "1h"), (120, "2h"), (240, "4h")] {
                if ui.button(lbl).clicked() { cfg.sleep_target_epoch = Some(now + mins * 60); }
            }
            if cfg.sleep_target_epoch.is_some() && ui.button("Cancelar").clicked() {
                cfg.sleep_target_epoch = None;
            }
        });
    });
}
