use crate::config::ThemeMode;
use crate::theme_css::build_css;
use gtk::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: &'static str,
    pub surface: &'static str,
    pub surface_hover: &'static str,
    pub border: &'static str,
    pub ink: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
    pub sage: &'static str,
    pub ochre: &'static str,
    pub brick: &'static str,
}

pub const DARK_PALETTE: Palette = Palette {
    bg: "#1a1917",
    surface: "#24221f",
    surface_hover: "#2e2b27",
    border: "rgba(255, 248, 238, 0.11)",
    ink: "#f2eee6",
    muted: "#9b948a",
    accent: "#d96b38",
    sage: "#6fa87a",
    ochre: "#c99846",
    brick: "#cf5246",
};

pub const LIGHT_PALETTE: Palette = Palette {
    bg: "#f4f0e8",
    surface: "#e8e2d5",
    surface_hover: "#ddd5c5",
    border: "rgba(28, 26, 23, 0.13)",
    ink: "#1c1a17",
    muted: "#686259",
    accent: "#d96b38",
    sage: "#4d7c57",
    ochre: "#a6792a",
    brick: "#b84035",
};

pub fn palette(mode: ThemeMode) -> Palette {
    match mode {
        ThemeMode::Dark => DARK_PALETTE,
        ThemeMode::Light => LIGHT_PALETTE,
    }
}

pub fn apply_css(provider: &gtk::CssProvider, mode: ThemeMode) {
    let css = build_css(palette(mode));
    let _ = provider.load_from_data(css.as_bytes());
    if let Some(screen) = gtk::gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
