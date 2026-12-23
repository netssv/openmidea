use crate::theme::Palette;
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Rounding, Sense, Shape, Stroke, Ui};
use std::f32::consts::PI;

fn arc_points(center: Pos2, r: f32, start_deg: f32, end_deg: f32, steps: usize) -> Vec<Pos2> {
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = (start_deg + (end_deg - start_deg) * t) * (PI / 180.0);
            Pos2::new(center.x + r * a.cos(), center.y + r * a.sin())
        })
        .collect()
}

pub fn draw_google_logo(painter: &egui::Painter, center: Pos2, r: f32) {
    let sw = (r * 0.42).max(1.8);
    let mid = r * 0.78;
    let blue = Color32::from_rgb(0x42, 0x85, 0xF4);
    let red = Color32::from_rgb(0xEA, 0x43, 0x35);
    let yellow = Color32::from_rgb(0xFB, 0xBC, 0x05);
    let green = Color32::from_rgb(0x34, 0xA8, 0x53);

    painter.add(Shape::line(arc_points(center, mid, -145.0, -40.0, 12), Stroke::new(sw, red)));
    painter.add(Shape::line(arc_points(center, mid, 145.0, 215.0, 10), Stroke::new(sw, yellow)));
    painter.add(Shape::line(arc_points(center, mid, 45.0, 145.0, 12), Stroke::new(sw, green)));
    painter.add(Shape::line(arc_points(center, mid, -10.0, 48.0, 10), Stroke::new(sw, blue)));
    let bar_y = center.y;
    painter.line_segment(
        [Pos2::new(center.x + r * 0.02, bar_y), Pos2::new(center.x + mid + sw * 0.35, bar_y)],
        Stroke::new(sw, blue),
    );
}

pub fn draw_openmidea_logo(ui: &mut Ui, p: Palette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let painter = ui.painter();
    let rnd = size * 0.24;
    painter.rect(rect, Rounding::same(rnd), p.surface, Stroke::new(1.5_f32, p.border));

    let c = rect.center();
    let u = size / 100.0;

    // Open padlock shackle (top)
    let sh_center = Pos2::new(c.x, c.y - 12.0 * u);
    let sh_r = 16.0 * u;
    let sh_sw = 6.0 * u;
    painter.add(Shape::line(arc_points(sh_center, sh_r, 180.0, 355.0, 18), Stroke::new(sh_sw, p.ink)));
    painter.line_segment(
        [Pos2::new(sh_center.x - sh_r, sh_center.y), Pos2::new(sh_center.x - sh_r, c.y - 2.0 * u)],
        Stroke::new(sh_sw, p.ink),
    );
    painter.line_segment(
        [Pos2::new(sh_center.x + sh_r, sh_center.y), Pos2::new(sh_center.x + sh_r, sh_center.y + 4.5 * u)],
        Stroke::new(sh_sw, p.ink),
    );

    // AC indoor unit body
    let body = Rect::from_center_size(Pos2::new(c.x, c.y + 6.0 * u), egui::vec2(64.0 * u, 26.0 * u));
    painter.rect(body, Rounding::same(6.0 * u), p.ink, Stroke::NONE);
    let louver_col = p.surface;
    painter.line_segment(
        [Pos2::new(body.left() + 8.0 * u, body.top() + 8.0 * u), Pos2::new(body.right() - 8.0 * u, body.top() + 8.0 * u)],
        Stroke::new(2.0 * u, louver_col),
    );
    let vent = Rect::from_min_max(
        Pos2::new(body.left() + 6.0 * u, body.bottom() - 8.0 * u),
        Pos2::new(body.right() - 6.0 * u, body.bottom() - 2.5 * u),
    );
    painter.rect_filled(vent, Rounding::same(2.0 * u), p.bg);

    // Airflow waves
    for (i, ox) in [-16.0_f32, -5.0, 6.0, 17.0].iter().enumerate() {
        let col = if i % 2 == 0 { p.accent } else { p.sage };
        let pts: Vec<Pos2> = (0..=8)
            .map(|k| {
                let t = k as f32 / 8.0;
                let y = body.bottom() + (2.0 + t * 15.0) * u;
                let x = c.x + (ox + (t * PI * 1.4).sin() * 3.0) * u;
                Pos2::new(x, y)
            })
            .collect();
        painter.add(Shape::line(pts, Stroke::new(2.6 * u, col)));
    }
}

pub fn render_splash(ui: &mut Ui, p: Palette, elapsed: f32) -> bool {
    let total = 1.45_f32;
    let progress = (elapsed / total).clamp(0.0, 1.0);
    let (_, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click());
    let skipped = resp.clicked();

    let center_y = (ui.max_rect().height() * 0.30).max(60.0);
    ui.painter().text(
        Pos2::new(ui.max_rect().center().x, ui.max_rect().bottom() - 36.0),
        Align2::CENTER_CENTER,
        "Control local Midea · Respaldo Google",
        FontId::proportional(11.5),
        p.muted,
    );

    egui::Area::new(egui::Id::new("openmidea_splash_center"))
        .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, -center_y * 0.15))
        .show(ui.ctx(), |ui| {
            ui.vertical_centered(|ui| {
                draw_openmidea_logo(ui, p, 98.0);
                ui.add_space(18.0);
                ui.label(RichText::new("OPENMIDEA").color(p.ink).size(24.0).strong());
                ui.add_space(16.0);
                let (bar, _) = ui.allocate_exact_size(egui::vec2(150.0, 4.0), Sense::hover());
                ui.painter().rect_filled(bar, Rounding::same(2.0), p.surface);
                let fill = Rect::from_min_size(bar.min, egui::vec2(bar.width() * progress, bar.height()));
                ui.painter().rect_filled(fill, Rounding::same(2.0), p.accent);
            });
        });
    skipped || elapsed >= total
}
