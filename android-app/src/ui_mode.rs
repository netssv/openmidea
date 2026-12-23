use crate::config::Lang;
use crate::i18n::tr;
use crate::theme::Palette;
use egui::{pos2, Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};
use std::f32::consts::TAU;

const MODE_KEYS: &[&str] = &["auto", "cool", "dry", "fan"];

fn mode_label(lang: Lang, key: &str) -> &'static str {
    match key {
        "auto" => "Auto",
        "cool" => tr(lang, "Frío", "Cool"),
        "dry" => tr(lang, "Seco", "Dry"),
        _ => tr(lang, "Vent.", "Fan"),
    }
}

fn draw_arc(p: &egui::Painter, c: Pos2, r: f32, a0: f32, a1: f32, stroke: Stroke) {
    let steps = 16usize;
    let pts: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let a = a0 + (a1 - a0) * (i as f32 / steps as f32);
            pos2(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect();
    p.add(Shape::line(pts, stroke));
}

fn draw_auto_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let s = r.width() / 32.0;
    let c = r.center();
    let rad = 9.5 * s;
    let st = Stroke::new(1.8_f32 * s.max(0.85), color);

    // Top-right and bottom-left open circular arrows.
    draw_arc(p, c, rad, -2.55, -0.52, st);
    let e1 = pos2(c.x + rad * (-0.52_f32).cos(), c.y + rad * (-0.52_f32).sin());
    p.line_segment([e1, pos2(e1.x - 3.6 * s, e1.y + 0.1 * s)], st);
    p.line_segment([e1, pos2(e1.x - 0.7 * s, e1.y - 3.5 * s)], st);

    draw_arc(p, c, rad, 0.59, 2.62, st);
    let e2 = pos2(c.x + rad * (2.62_f32).cos(), c.y + rad * (2.62_f32).sin());
    p.line_segment([e2, pos2(e2.x + 3.6 * s, e2.y - 0.1 * s)], st);
    p.line_segment([e2, pos2(e2.x + 0.7 * s, e2.y + 3.5 * s)], st);

    // Geometric "A" inside the arrows (font-independent).
    let a_st = Stroke::new(1.7_f32 * s.max(0.85), color);
    let apex = pos2(c.x, c.y - 3.8 * s);
    let bl = pos2(c.x - 2.6 * s, c.y + 3.6 * s);
    let br = pos2(c.x + 2.6 * s, c.y + 3.6 * s);
    p.line_segment([bl, apex], a_st);
    p.line_segment([apex, br], a_st);
    p.line_segment([pos2(c.x - 1.6 * s, c.y + 1.2 * s), pos2(c.x + 1.6 * s, c.y + 1.2 * s)], a_st);
}

fn draw_cool_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let s = r.width() / 32.0;
    let c = r.center();
    let arm = 10.6 * s;
    let main_st = Stroke::new(1.8_f32 * s.max(0.85), color);
    let tick_st = Stroke::new(1.35_f32 * s.max(0.8), color);

    for i in 0..3 {
        let ang = (i as f32) * TAU / 6.0 - std::f32::consts::FRAC_PI_2;
        let dx = ang.cos();
        let dy = ang.sin();
        p.line_segment(
            [pos2(c.x - dx * arm, c.y - dy * arm), pos2(c.x + dx * arm, c.y + dy * arm)],
            main_st,
        );
        for sign in [-1.0_f32, 1.0_f32] {
            let base = pos2(c.x + dx * sign * 6.4 * s, c.y + dy * sign * 6.4 * s);
            for side in [-1.0_f32, 1.0_f32] {
                let b_ang = ang + if sign < 0.0 { std::f32::consts::PI } else { 0.0 } + side * 0.85;
                let tip = pos2(base.x + b_ang.cos() * 3.1 * s, base.y + b_ang.sin() * 3.1 * s);
                p.line_segment([base, tip], tick_st);
            }
        }
    }
}

fn draw_dry_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let s = r.width() / 32.0;
    let c = r.center();
    let st = Stroke::new(1.8_f32 * s.max(0.85), color);

    // Closed teardrop contour matching assets/icons/mode_dry.svg.
    let mut pts = Vec::with_capacity(28);
    let tip = pos2(c.x, c.y - 10.6 * s);
    let bc = pos2(c.x, c.y + 2.8 * s);
    let br = 7.4 * s;
    pts.push(tip);
    pts.push(pos2(c.x + 4.4 * s, c.y - 3.6 * s));
    for i in 0..=20 {
        let a = -0.35 + (std::f32::consts::PI + 0.70) * (i as f32 / 20.0);
        pts.push(pos2(bc.x + br * a.cos(), bc.y + br * a.sin()));
    }
    pts.push(pos2(c.x - 4.4 * s, c.y - 3.6 * s));
    pts.push(tip);
    p.add(Shape::line(pts, st));

    // Inner specular curve for depth.
    draw_arc(p, bc, 4.1 * s, 1.75, 2.95, Stroke::new(1.3_f32 * s.max(0.8), color.gamma_multiply(0.55)));
}

fn draw_fan_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let s = r.width() / 32.0;
    let c = r.center();
    let st = Stroke::new(1.65_f32 * s.max(0.85), color);

    for i in 0..3 {
        let base_ang = (i as f32) * TAU / 3.0 - std::f32::consts::FRAC_PI_2;
        let pts: Vec<Pos2> = (0..=14)
            .map(|k| {
                let t = k as f32 / 14.0;
                let theta = t * TAU;
                let forward = (1.0 - theta.cos()) * 0.5;
                let dist = (2.6 + forward * 8.6) * s;
                let spread = theta.sin() * (0.28 + forward * 0.22);
                let ang = base_ang + spread + forward * 0.28;
                pos2(c.x + dist * ang.cos(), c.y + dist * ang.sin())
            })
            .collect();
        p.add(Shape::line(pts, st));
    }
    p.circle_filled(c, 2.3 * s, color);
}

fn draw_mode_icon(p: &egui::Painter, r: Rect, mode: &str, color: Color32) {
    match mode {
        "auto" => draw_auto_icon(p, r, color),
        "cool" => draw_cool_icon(p, r, color),
        "dry" => draw_dry_icon(p, r, color),
        _ => draw_fan_icon(p, r, color),
    }
}

/// Renders the 4-button mode selector with crisp vector icons matching `assets/icons/mode_*.svg`.
pub fn render_mode_row(
    ui: &mut Ui,
    p: Palette,
    current_mode: &str,
    enabled: bool,
    lang: Lang,
    send: &mut dyn FnMut(&str, &str),
) {
    let cols = MODE_KEYS.len() as f32;
    let gap = 6.0;
    let btn_w = ((ui.available_width() - gap * (cols - 1.0)) / cols).max(58.0);
    let btn_h = 60.0;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for &key in MODE_KEYS {
            let label = mode_label(lang, key);
            let active = current_mode == key || (key == "fan" && current_mode == "fan_only");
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
                pos2(rect.center().x, rect.top() + 22.0),
                Vec2::splat(30.0),
            );
            draw_mode_icon(ui.painter(), icon_rect, key, fg);
            ui.painter().text(
                pos2(rect.center().x, rect.bottom() - 11.0),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(11.5),
                fg,
            );
            if enabled && resp.clicked() {
                send("mode", key);
            }
        }
    });
}
