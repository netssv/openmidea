use crate::models::AcState;
use crate::theme::Palette;
use egui::{Align2, FontId, Id, Pos2, Sense, Stroke, Ui, Vec2};
use std::f32::consts::{PI, TAU};

const START_ANGLE: f32 = 0.75 * PI; // 135 deg (bottom-left)
const SWEEP_ANGLE: f32 = 1.50 * PI; // 270 deg clockwise over the top
const ARC_SEGMENTS: usize = 64;

fn temp_to_angle(temp: f64, min_t: f64, max_t: f64) -> f32 {
    let span = (max_t - min_t).max(1.0);
    let t = ((temp - min_t) / span).clamp(0.0, 1.0) as f32;
    START_ANGLE + t * SWEEP_ANGLE
}

fn pos_to_temp(pos: Pos2, center: Pos2, min_t: f64, max_t: f64) -> f64 {
    let d = pos - center;
    let mut rel = d.y.atan2(d.x) - START_ANGLE;
    while rel < 0.0 {
        rel += TAU;
    }
    let t = if rel <= SWEEP_ANGLE {
        rel / SWEEP_ANGLE
    } else if rel > SWEEP_ANGLE + (TAU - SWEEP_ANGLE) * 0.5 {
        0.0
    } else {
        1.0
    };
    let raw = min_t + (t as f64) * (max_t - min_t);
    ((raw * 2.0).round() / 2.0).clamp(min_t, max_t)
}

fn point_on_circle(center: Pos2, radius: f32, angle: f32) -> Pos2 {
    Pos2::new(center.x + radius * angle.cos(), center.y + radius * angle.sin())
}

fn draw_arc(painter: &egui::Painter, center: Pos2, radius: f32, t0: f32, t1: f32, stroke: Stroke) {
    if t1 <= t0 {
        return;
    }
    let steps = ((ARC_SEGMENTS as f32) * (t1 - t0)).max(2.0).ceil() as usize;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let f = t0 + (t1 - t0) * (i as f32 / steps as f32);
        pts.push(point_on_circle(center, radius, START_ANGLE + f * SWEEP_ANGLE));
    }
    painter.add(egui::Shape::line(pts, stroke));
}

/// Matte Midea-style rotary temperature gauge with live drag preview.
/// Returns `Some(new_temp)` on drag release or tap when power is on.
pub fn render_temp_gauge(ui: &mut Ui, p: Palette, st: &AcState) -> Option<f64> {
    let size = ui.available_width().clamp(210.0, 246.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click_and_drag());
    let center = rect.center() + egui::vec2(0.0, 6.0);
    let radius = size * 0.40;
    let track_w = 10.0_f32;
    let span = (st.max_temp - st.min_temp).max(1.0);
    let drag_id = Id::new("midea_temp_gauge_drag");

    let mut preview: Option<f64> = ui.data(|d| d.get_temp(drag_id));
    let mut committed: Option<f64> = None;

    if st.power && st.online {
        if resp.dragged() {
            if let Some(pos) = resp.interact_pointer_pos() {
                if (pos - center).length() >= radius * 0.42 {
                    let t = pos_to_temp(pos, center, st.min_temp, st.max_temp);
                    preview = Some(t);
                    ui.data_mut(|d| d.insert_temp(drag_id, t));
                }
            }
        } else if resp.drag_stopped() {
            if let Some(t) = preview.take() {
                ui.data_mut(|d| d.remove::<f64>(drag_id));
                if (t - st.target_temperature).abs() >= 0.25 {
                    committed = Some(t);
                }
            }
        } else if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                if (pos - center).length() >= radius * 0.42 {
                    let t = pos_to_temp(pos, center, st.min_temp, st.max_temp);
                    if (t - st.target_temperature).abs() >= 0.25 {
                        committed = Some(t);
                    }
                }
            }
        } else if preview.is_some() {
            preview = None;
            ui.data_mut(|d| d.remove::<f64>(drag_id));
        }
    } else if preview.is_some() {
        preview = None;
        ui.data_mut(|d| d.remove::<f64>(drag_id));
    }

    let shown_temp = preview.unwrap_or(st.target_temperature);
    let frac = ((shown_temp - st.min_temp) / span).clamp(0.0, 1.0) as f32;
    let active_col = if st.power && st.online {
        p.accent
    } else {
        p.muted.gamma_multiply(0.45)
    };
    let painter = ui.painter();

    // Recessed track ring + subtle inner border
    draw_arc(painter, center, radius, 0.0, 1.0, Stroke::new(track_w, p.bg));
    draw_arc(painter, center, radius, 0.0, frac, Stroke::new(track_w, active_col));

    // Reference tick marks (minor 0.5°, major 1.0°).
    let steps = (span * 2.0).round() as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let ang = START_ANGLE + t * SWEEP_ANGLE;
        let is_major = i % 2 == 0;
        let r_out = radius - track_w * 0.65;
        let r_in = if is_major { r_out - 7.0 } else { r_out - 3.5 };
        let col = if t <= frac && st.power && st.online {
            p.ink.gamma_multiply(if is_major { 0.45 } else { 0.22 })
        } else {
            p.muted.gamma_multiply(if is_major { 0.42 } else { 0.20 })
        };
        painter.line_segment(
            [point_on_circle(center, r_in, ang), point_on_circle(center, r_out, ang)],
            Stroke::new(if is_major { 1.4_f32 } else { 0.9_f32 }, col),
        );
    }

    // Endpoint labels (16° / 30°) and center guide (23°)
    let p_min = point_on_circle(center, radius + 18.0, START_ANGLE);
    let p_max = point_on_circle(center, radius + 18.0, START_ANGLE + SWEEP_ANGLE);
    let p_mid = point_on_circle(center, radius + 17.0, START_ANGLE + 0.5 * SWEEP_ANGLE);
    let lbl_font = FontId::monospace(10.5);
    painter.text(p_min, Align2::CENTER_CENTER, format!("{:.0}°", st.min_temp), lbl_font.clone(), p.muted);
    painter.text(p_mid, Align2::CENTER_CENTER, format!("{:.0}°", (st.min_temp + st.max_temp) * 0.5), lbl_font.clone(), p.muted);
    painter.text(p_max, Align2::CENTER_CENTER, format!("{:.0}°", st.max_temp), lbl_font, p.muted);

    // Indoor temperature reference dot on inner track
    if let Some(ind) = st.indoor_temperature {
        let ind_ang = temp_to_angle(ind, st.min_temp, st.max_temp);
        let ind_pt = point_on_circle(center, radius - track_w - 8.0, ind_ang);
        painter.circle_filled(ind_pt, 3.5, p.sage);
    }

    // Tactile solid knob
    let knob_ang = START_ANGLE + frac * SWEEP_ANGLE;
    let knob_pos = point_on_circle(center, radius, knob_ang);
    let knob_r = if preview.is_some() { 13.0 } else { 11.0 };
    painter.circle_filled(knob_pos, knob_r, p.ink);
    painter.circle_stroke(knob_pos, knob_r, Stroke::new(2.5_f32, p.surface));
    painter.circle_filled(knob_pos, 3.5, active_col);

    // Center readout
    let status_txt = if !st.online {
        "Sin conexión"
    } else if st.power {
        match st.mode.as_str() {
            "cool" => "Enfriando",
            "dry" => "Seco",
            "fan" | "fan_only" => "Ventilador",
            "auto" => "Auto",
            _ => "Encendido",
        }
    } else {
        "En espera"
    };
    painter.text(
        center + egui::vec2(0.0, -32.0),
        Align2::CENTER_CENTER,
        status_txt,
        FontId::proportional(12.0),
        p.muted,
    );
    let temp_col = if st.power && st.online { p.ink } else { p.muted };
    painter.text(
        center + egui::vec2(0.0, 2.0),
        Align2::CENTER_CENTER,
        format!("{shown_temp:.1}°"),
        FontId::monospace(44.0),
        temp_col,
    );
    let ind = st.indoor_temperature.map(|t| format!("{t:.1}°")).unwrap_or_else(|| "--".into());
    let out = st.outdoor_temperature.map(|t| format!("{t:.1}°")).unwrap_or_else(|| "--".into());
    painter.text(
        center + egui::vec2(0.0, 34.0),
        Align2::CENTER_CENTER,
        format!("Int. {ind} · Ext. {out}"),
        FontId::proportional(12.0),
        p.muted,
    );

    committed
}
