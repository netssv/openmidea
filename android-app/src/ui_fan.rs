use crate::config::Lang;
use crate::i18n::tr;
use crate::theme::Palette;
use egui::{pos2, Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};

const SPEED_KEYS: &[&str] = &["auto", "silent", "low", "medium", "high", "max"];

fn speed_label(lang: Lang, key: &str) -> &'static str {
    match key {
        "auto" => "Auto",
        "silent" => tr(lang, "Sil.", "Quiet"),
        "low" => tr(lang, "Baja", "Low"),
        "medium" => tr(lang, "Media", "Med"),
        "high" => tr(lang, "Alta", "High"),
        _ => tr(lang, "Máx.", "Max"),
    }
}

fn draw_arc(p: &egui::Painter, c: Pos2, r: f32, a0: f32, a1: f32, stroke: Stroke) {
    let steps = 14usize;
    let pts: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let a = a0 + (a1 - a0) * (i as f32 / steps as f32);
            pos2(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect();
    p.add(Shape::line(pts, stroke));
}

fn draw_fan_auto(p: &egui::Painter, r: Rect, color: Color32) {
    let s = r.width() / 32.0;
    let c = r.center();
    let rad = 9.2 * s;
    let st = Stroke::new(1.7_f32 * s.max(0.8), color);

    draw_arc(p, c, rad, -2.55, -0.52, st);
    let e1 = pos2(c.x + rad * (-0.52_f32).cos(), c.y + rad * (-0.52_f32).sin());
    p.line_segment([e1, pos2(e1.x - 3.4 * s, e1.y + 0.1 * s)], st);
    p.line_segment([e1, pos2(e1.x - 0.6 * s, e1.y - 3.3 * s)], st);

    draw_arc(p, c, rad, 0.59, 2.62, st);
    let e2 = pos2(c.x + rad * (2.62_f32).cos(), c.y + rad * (2.62_f32).sin());
    p.line_segment([e2, pos2(e2.x + 3.4 * s, e2.y - 0.1 * s)], st);
    p.line_segment([e2, pos2(e2.x + 0.6 * s, e2.y + 3.3 * s)], st);

    let a_st = Stroke::new(1.6_f32 * s.max(0.8), color);
    let apex = pos2(c.x, c.y - 3.6 * s);
    p.line_segment([pos2(c.x - 2.4 * s, c.y + 3.4 * s), apex], a_st);
    p.line_segment([apex, pos2(c.x + 2.4 * s, c.y + 3.4 * s)], a_st);
    p.line_segment(
        [pos2(c.x - 1.5 * s, c.y + 1.1 * s), pos2(c.x + 1.5 * s, c.y + 1.1 * s)],
        a_st,
    );
}

fn draw_fan_silent(p: &egui::Painter, r: Rect, color: Color32) {
    let s = r.width() / 32.0;
    let c = r.center();
    let st = Stroke::new(1.7_f32 * s.max(0.85), color);

    // Subtle crescent moon representing quiet/night operation.
    draw_arc(p, pos2(c.x - 1.0 * s, c.y + 0.5 * s), 8.2 * s, 0.65, 5.10, st);
    draw_arc(p, pos2(c.x + 3.2 * s, c.y - 2.4 * s), 6.4 * s, 1.35, 3.85, st);
}

fn draw_speed_bars(p: &egui::Painter, r: Rect, level: u8, color: Color32) {
    let s = r.width() / 32.0;
    let bar_w = 3.8 * s;
    let gap = 2.4 * s;
    let total_w = 4.0 * bar_w + 3.0 * gap;
    let x0 = r.center().x - total_w * 0.5;
    let bottom = r.top() + 26.0 * s;
    let heights = [6.0_f32, 10.5_f32, 15.0_f32, 19.5_f32];

    for (i, h) in heights.iter().enumerate() {
        let active = (i as u8) < level;
        let col = if active { color } else { color.gamma_multiply(0.24) };
        let bar = Rect::from_min_max(
            pos2(x0 + (i as f32) * (bar_w + gap), bottom - h * s),
            pos2(x0 + (i as f32) * (bar_w + gap) + bar_w, bottom),
        );
        p.rect_filled(bar, Rounding::same(1.3 * s), col);
    }
}

fn draw_fan_speed_icon(p: &egui::Painter, r: Rect, speed: &str, color: Color32) {
    match speed {
        "auto" => draw_fan_auto(p, r, color),
        "silent" => draw_fan_silent(p, r, color),
        "low" => draw_speed_bars(p, r, 1, color),
        "medium" => draw_speed_bars(p, r, 2, color),
        "high" => draw_speed_bars(p, r, 3, color),
        _ => draw_speed_bars(p, r, 4, color),
    }
}

/// Renders the 6-button fan speed selector with vector icons matching `assets/icons/fan_*.svg`.
pub fn render_fan_speed_grid(
    ui: &mut Ui,
    p: Palette,
    current_speed: &str,
    enabled: bool,
    lang: Lang,
    send: &mut dyn FnMut(&str, &str),
) {
    let cols = 3usize;
    let gap = 6.0;
    let btn_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(64.0);
    let btn_h = 54.0;

    for row in SPEED_KEYS.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &key in row {
                let label = speed_label(lang, key);
                let active = current_speed == key;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, btn_h), Sense::click());
                let fill = if active { p.accent } else { p.bg };
                let stroke_col = if active { p.accent } else { p.border };
                let fg = if active {
                    p.accent_ink
                } else if enabled {
                    p.ink
                } else {
                    p.muted.gamma_multiply(0.45)
                };
                ui.painter()
                    .rect(rect, Rounding::same(10.0), fill, Stroke::new(1.0_f32, stroke_col));

                let icon_rect = Rect::from_center_size(
                    pos2(rect.center().x, rect.top() + 19.0),
                    Vec2::splat(26.0),
                );
                draw_fan_speed_icon(ui.painter(), icon_rect, key, fg);
                ui.painter().text(
                    pos2(rect.center().x, rect.bottom() - 10.0),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(11.0),
                    fg,
                );
                if enabled && resp.clicked() {
                    send("fan_speed", key);
                }
            }
        });
        ui.add_space(gap);
    }
}
