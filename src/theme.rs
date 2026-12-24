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
    pub accent_ink: &'static str,
    pub sage: &'static str,
    pub ochre: &'static str,
    pub brick: &'static str,
}

pub const MATTE_PALETTE: Palette = Palette {
    bg: "#181815",
    surface: "#21211d",
    surface_hover: "#2b2b26",
    border: "#363630",
    ink: "#f2f1eb",
    muted: "#9a988e",
    accent: "#5d9c92",
    accent_ink: "#121615",
    sage: "#5d9c92",
    ochre: "#c99846",
    brick: "#cf5246",
};

pub const DARK_PALETTE: Palette = Palette {
    bg: "#0c0c0b",
    surface: "#151513",
    surface_hover: "#20201d",
    border: "#2c2c27",
    ink: "#f4f2ed",
    muted: "#8c8a82",
    accent: "#d96b38",
    accent_ink: "#141210",
    sage: "#5d9c92",
    ochre: "#c99846",
    brick: "#e04f4f",
};

pub const LIGHT_PALETTE: Palette = Palette {
    bg: "#f2f0e8",
    surface: "#fbfaf6",
    surface_hover: "#e7e3d8",
    border: "#d8d3c6",
    ink: "#1e1e1b",
    muted: "#6e6c63",
    accent: "#3e7d73",
    accent_ink: "#fbfaf6",
    sage: "#3e7d73",
    ochre: "#a36f1d",
    brick: "#c43838",
};

pub fn palette(mode: ThemeMode) -> Palette {
    match mode {
        ThemeMode::Matte => MATTE_PALETTE,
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
