use crate::theme::Palette;
use egui::{pos2, Align2, Color32, FontId, Rect, Rounding, Sense, Stroke, Ui, Vec2};

/// Fixed vertical louver positions supported by `SWING_UD_ANGLE` (0x0009):
/// P1 = highest angle (-15°), P5 = lowest angle (85°).
const ANGLES: &[(u8, &str, f32)] = &[
    (1, "P1", -15.0),
    (25, "P2", 10.0),
    (50, "P3", 35.0),
    (75, "P4", 60.0),
    (100, "P5", 85.0),
];

fn draw_louver_icon(p: &egui::Painter, r: Rect, angle_deg: f32, color: Color32) {
    let sx = r.width() / 32.0;
    let sy = r.height() / 32.0;
    let pt = |x: f32, y: f32| pos2(r.left() + x * sx, r.top() + y * sy);

    // AC indoor unit body silhouette (matches assets/icons/angle_p1..p5.svg).
    let body = Rect::from_min_max(pt(3.0, 6.0), pt(17.0, 15.0));
    p.rect_stroke(body, Rounding::same(2.0 * sx), Stroke::new(1.5_f32, color));
    p.line_segment(
        [pt(6.0, 10.5), pt(14.0, 10.5)],
        Stroke::new(1.1_f32, color.gamma_multiply(0.65)),
    );

    let pivot = pt(16.5, 14.5);
    p.circle_filled(pivot, 1.4 * sx, color);

    let rad = angle_deg.to_radians();
    let len = 12.8 * sx;
    let tip = pos2(pivot.x + len * rad.cos(), pivot.y + len * rad.sin());
    p.line_segment([pivot, tip], Stroke::new(2.5_f32, color));

    // Secondary airflow direction line parallel to the louver blade.
    let nx = -rad.sin();
    let ny = rad.cos();
    let air_start = pos2(pivot.x + nx * 3.6 * sx + rad.cos() * 1.4 * sx, pivot.y + ny * 3.6 * sy + rad.sin() * 1.4 * sy);
    let air_len = 9.0 * sx;
    let air_end = pos2(air_start.x + air_len * rad.cos(), air_start.y + air_len * rad.sin());
    p.line_segment([air_start, air_end], Stroke::new(1.2_f32, color.gamma_multiply(0.5)));
}

/// Renders the 5-button fixed vertical louver angle selector (no duplicate Auto/Vert button).
pub fn render_vertical_angle_row(
    ui: &mut Ui,
    p: Palette,
    current: u8,
    swing_mode: &str,
    enabled: bool,
    send: &mut dyn FnMut(&str, &str),
) {
    let oscillating_v = matches!(swing_mode, "vertical" | "both");
    let hdr = if oscillating_v {
        "POSICIÓN FIJA (P1 alto · P5 bajo) — tocá para fijar"
    } else {
        "POSICIÓN FIJA (P1 alto · P5 bajo)"
    };
    ui.label(egui::RichText::new(hdr).color(p.muted).size(10.5).strong());
    ui.add_space(4.0);

    let cols = ANGLES.len() as f32;
    let gap = 6.0;
    let btn_w = ((ui.available_width() - gap * (cols - 1.0)) / cols).max(46.0);
    let btn_h = 58.0;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for &(val, label, deg) in ANGLES {
            let active = !oscillating_v && current == val;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, btn_h), Sense::click());
            let fill = if active { p.accent } else { p.bg };
            let stroke_col = if active {
                p.accent
            } else {
                p.muted.gamma_multiply(0.28)
            };
            let fg = if active {
                p.accent_ink
            } else if enabled {
                p.ink
            } else {
                p.muted.gamma_multiply(0.45)
            };
            ui.painter()
                .rect(rect, Rounding::same(8.0), fill, Stroke::new(1.0_f32, stroke_col));

            let icon_rect = Rect::from_center_size(
                pos2(rect.center().x, rect.top() + 21.0),
                Vec2::splat(34.0),
            );
            draw_louver_icon(ui.painter(), icon_rect, deg, fg);
            ui.painter().text(
                pos2(rect.center().x, rect.bottom() - 10.0),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(11.5),
                fg,
            );
            if enabled && resp.clicked() {
                send("vertical_swing_angle", &val.to_string());
            }
        }
    });
}
