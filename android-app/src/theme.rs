use crate::config::ThemeMode;
use egui::{Color32, Margin, Rounding, Stroke, Style, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_ink: Color32,
    pub sage: Color32,
    pub ochre: Color32,
    pub brick: Color32,
}

pub const MATTE_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0x18, 0x18, 0x15),
    surface: Color32::from_rgb(0x21, 0x21, 0x1d),
    surface_hover: Color32::from_rgb(0x2b, 0x2b, 0x26),
    border: Color32::from_rgb(0x36, 0x36, 0x30),
    ink: Color32::from_rgb(0xf2, 0xf1, 0xeb),
    muted: Color32::from_rgb(0x9a, 0x98, 0x8e),
    accent: Color32::from_rgb(0x5d, 0x9c, 0x92),
    accent_ink: Color32::from_rgb(0x12, 0x16, 0x15),
    sage: Color32::from_rgb(0x5d, 0x9c, 0x92),
    ochre: Color32::from_rgb(0xc9, 0x98, 0x46),
    brick: Color32::from_rgb(0xcf, 0x52, 0x46),
};

pub const DARK_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0x0c, 0x0c, 0x0b),
    surface: Color32::from_rgb(0x15, 0x15, 0x13),
    surface_hover: Color32::from_rgb(0x20, 0x20, 0x1d),
    border: Color32::from_rgb(0x2c, 0x2c, 0x27),
    ink: Color32::from_rgb(0xf4, 0xf2, 0xed),
    muted: Color32::from_rgb(0x8c, 0x8a, 0x82),
    accent: Color32::from_rgb(0xd9, 0x6b, 0x38),
    accent_ink: Color32::from_rgb(0x14, 0x12, 0x10),
    sage: Color32::from_rgb(0x5d, 0x9c, 0x92),
    ochre: Color32::from_rgb(0xc9, 0x98, 0x46),
    brick: Color32::from_rgb(0xe0, 0x4f, 0x4f),
};

pub const LIGHT_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0xf2, 0xf0, 0xe8),
    surface: Color32::from_rgb(0xfb, 0xfa, 0xf6),
    surface_hover: Color32::from_rgb(0xe7, 0xe3, 0xd8),
    border: Color32::from_rgb(0xd8, 0xd3, 0xc6),
    ink: Color32::from_rgb(0x1e, 0x1e, 0x1b),
    muted: Color32::from_rgb(0x6e, 0x6c, 0x63),
    accent: Color32::from_rgb(0x3e, 0x7d, 0x73),
    accent_ink: Color32::from_rgb(0xfb, 0xfa, 0xf6),
    sage: Color32::from_rgb(0x3e, 0x7d, 0x73),
    ochre: Color32::from_rgb(0xa3, 0x6f, 0x1d),
    brick: Color32::from_rgb(0xc4, 0x38, 0x38),
};

pub fn palette(mode: ThemeMode) -> Palette {
    match mode {
        ThemeMode::Matte => MATTE_PALETTE,
        ThemeMode::Dark => DARK_PALETTE,
        ThemeMode::Light => LIGHT_PALETTE,
    }
}

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    let p = palette(mode);
    let mut visuals = match mode {
        ThemeMode::Matte | ThemeMode::Dark => Visuals::dark(),
        ThemeMode::Light => Visuals::light(),
    };
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.surface;
    visuals.extreme_bg_color = p.bg;
    visuals.override_text_color = Some(p.ink);
    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.bg_fill = p.surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.rounding = Rounding::same(10.0);
    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.hovered.rounding = Rounding::same(10.0);
    visuals.widgets.active.bg_fill = p.accent;
    visuals.widgets.active.rounding = Rounding::same(10.0);
    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.ink);

    let mut style = Style::default();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 8.0);
    style.spacing.window_margin = Margin::same(10.0);
    ctx.set_style(style);
}

pub fn card_frame(p: Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(16.0))
        .inner_margin(Margin::same(14.0))
}
