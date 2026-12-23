use crate::app::Tab;
use crate::config::Lang;
use crate::i18n::tr;
use crate::models::AcState;
use crate::theme::Palette;
use egui::{Button, RichText, TopBottomPanel};

pub enum ChromeAction {
    None,
    Refresh,
    TogglePower,
    ToggleSettings,
    ToggleLang,
    SelectTab(Tab),
}

fn top_inset() -> f32 {
    if cfg!(target_os = "android") { 48.0 } else { 10.0 }
}

fn bottom_inset() -> f32 {
    if cfg!(target_os = "android") { 28.0 } else { 6.0 }
}

pub fn render_header(ctx: &egui::Context, p: Palette, st: &AcState, lang: Lang) -> ChromeAction {
    let mut act = ChromeAction::None;
    TopBottomPanel::top("header")
        .frame(
            egui::Frame::none()
                .fill(p.surface)
                .inner_margin(egui::Margin {
                    left: 14.0,
                    right: 14.0,
                    top: top_inset(),
                    bottom: 10.0,
                }),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("MIDEA").color(p.ink).size(16.0).strong());
                let (lbl, col) = if st.demo_mode {
                    ("DEMO", p.ochre)
                } else if st.online {
                    ("LAN", p.sage)
                } else {
                    ("OFF", p.brick)
                };
                if ui
                    .add(
                        Button::new(RichText::new(lbl).color(col).size(11.0).strong())
                            .frame(false),
                    )
                    .clicked()
                {
                    act = ChromeAction::Refresh;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let pwr_lbl = if st.power { "ON" } else { "OFF" };
                    let pwr_fill = if st.power { p.accent } else { p.bg };
                    let pwr_txt = if st.power { p.accent_ink } else { p.ink };
                    let pwr_btn = Button::new(RichText::new(pwr_lbl).color(pwr_txt).strong())
                        .fill(pwr_fill)
                        .min_size(egui::vec2(52.0, 34.0));
                    if ui.add(pwr_btn).clicked() {
                        act = ChromeAction::TogglePower;
                    }
                    let gear_btn = Button::new(RichText::new("⚙").size(16.0).color(p.ink))
                        .fill(p.bg)
                        .min_size(egui::vec2(38.0, 34.0));
                    if ui.add(gear_btn).clicked() {
                        act = ChromeAction::ToggleSettings;
                    }
                    let lang_btn = Button::new(RichText::new(lang.code()).size(11.5).strong().color(p.ink))
                        .fill(p.bg)
                        .min_size(egui::vec2(38.0, 34.0));
                    if ui.add(lang_btn).clicked() {
                        act = ChromeAction::ToggleLang;
                    }
                });
            });
        });
    act
}

pub fn render_nav_bar(ctx: &egui::Context, p: Palette, current: Tab, lang: Lang) -> ChromeAction {
    let mut act = ChromeAction::None;
    TopBottomPanel::bottom("nav_bar")
        .frame(
            egui::Frame::none()
                .fill(p.surface)
                .inner_margin(egui::Margin {
                    left: 10.0,
                    right: 10.0,
                    top: 8.0,
                    bottom: bottom_inset(),
                }),
        )
        .show(ctx, |ui| {
            let items = [
                (Tab::Control, tr(lang, "Control", "Control")),
                (Tab::Options, tr(lang, "Opciones", "Options")),
                (Tab::Scenes, tr(lang, "Escenas", "Scenes")),
                (Tab::Status, tr(lang, "Estado", "Status")),
                (Tab::History, tr(lang, "Historial", "History")),
            ];
            let gap = 6.0;
            let w = ((ui.available_width() - gap * 4.0) / 5.0).max(48.0);
            ui.spacing_mut().item_spacing.x = gap;
            ui.horizontal(|ui| {
                for (t, lbl) in items {
                    let active = current == t;
                    let fill = if active { p.accent } else { p.bg };
                    let col = if active { p.accent_ink } else { p.muted };
                    let btn = Button::new(RichText::new(lbl).color(col).size(10.5).strong())
                        .fill(fill)
                        .min_size(egui::vec2(w, 40.0));
                    if ui.add(btn).clicked() {
                        act = ChromeAction::SelectTab(t);
                    }
                }
            });
        });
    act
}
