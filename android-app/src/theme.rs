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
    bg: Color32::from_rgb(0x1a, 0x19, 0x17),
    surface: Color32::from_rgb(0x24, 0x22, 0x1f),
    surface_hover: Color32::from_rgb(0x2e, 0x2b, 0x27),
    border: Color32::from_rgba_premultiplied(28, 27, 26, 28),
    ink: Color32::from_rgb(0xf2, 0xee, 0xe6),
    muted: Color32::from_rgb(0x9b, 0x94, 0x8a),
    accent: Color32::from_rgb(0xd9, 0x6b, 0x38),
    accent_ink: Color32::from_rgb(0xf2, 0xee, 0xe6),
    sage: Color32::from_rgb(0x6f, 0xa8, 0x7a),
    ochre: Color32::from_rgb(0xc9, 0x98, 0x46),
    brick: Color32::from_rgb(0xcf, 0x52, 0x46),
};

pub const DARK_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0x00, 0x00, 0x00),
    surface: Color32::from_rgb(0x0f, 0x0f, 0x0f),
    surface_hover: Color32::from_rgb(0x1c, 0x1c, 0x1c),
    border: Color32::from_rgba_premultiplied(36, 36, 36, 36),
    ink: Color32::from_rgb(0xf4, 0xf2, 0xef),
    muted: Color32::from_rgb(0x8c, 0x89, 0x85),
    accent: Color32::from_rgb(0xc9, 0x36, 0x36),
    accent_ink: Color32::from_rgb(0xff, 0xff, 0xff),
    sage: Color32::from_rgb(0x6f, 0xa8, 0x7a),
    ochre: Color32::from_rgb(0xc9, 0x98, 0x46),
    brick: Color32::from_rgb(0xe0, 0x4f, 0x4f),
};

pub const LIGHT_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0xff, 0xff, 0xff),
    surface: Color32::from_rgb(0xf3, 0xf4, 0xf6),
    surface_hover: Color32::from_rgb(0xe5, 0xe7, 0xeb),
    border: Color32::from_rgba_premultiplied(12, 12, 14, 28),
    ink: Color32::from_rgb(0x14, 0x16, 0x1a),
    muted: Color32::from_rgb(0x5f, 0x66, 0x72),
    accent: Color32::from_rgb(0x25, 0x63, 0xeb),
    accent_ink: Color32::from_rgb(0xff, 0xff, 0xff),
    sage: Color32::from_rgb(0x2f, 0x7d, 0x52),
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
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::same(12.0))
}
