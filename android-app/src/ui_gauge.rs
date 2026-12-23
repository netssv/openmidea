use crate::config::Lang;
use crate::i18n::tr;
use crate::models::AcState;
use crate::theme::Palette;
use egui::{pos2, Align2, FontId, Id, Rect, Rounding, Sense, Stroke, Ui, Vec2};

/// Recessed matte readout card with large target temperature and tactile horizontal slider.
/// Returns `Some(new_temp)` on drag release or tap when power is on.
pub fn render_temp_gauge(ui: &mut Ui, p: Palette, st: &AcState, lang: Lang) -> Option<f64> {
    let w = ui.available_width();
    let h = 148.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click_and_drag());
    let span = (st.max_temp - st.min_temp).max(1.0);
    let drag_id = Id::new("midea_temp_slider_drag");

    let track_pad = 22.0;
    let track_l = rect.left() + track_pad;
    let track_r = rect.right() - track_pad;
    let track_w = (track_r - track_l).max(60.0);
    let track_y = rect.bottom() - 28.0;

    let x_to_temp = |x: f32| -> f64 {
        let t = ((x - track_l) / track_w).clamp(0.0, 1.0) as f64;
        let raw = st.min_temp + t * span;
        ((raw * 2.0).round() / 2.0).clamp(st.min_temp, st.max_temp)
    };

    let mut preview: Option<f64> = ui.data(|d| d.get_temp(drag_id));
    let mut committed: Option<f64> = None;

    if st.power && st.online {
        if resp.dragged() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let t = x_to_temp(pos.x);
                preview = Some(t);
                ui.data_mut(|d| d.insert_temp(drag_id, t));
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
                if pos.y >= track_y - 26.0 {
                    let t = x_to_temp(pos.x);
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

    // Recessed inner container matching OpenMidea matte mockup.
    painter.rect(rect, Rounding::same(12.0), p.bg, Stroke::new(1.0_f32, p.border));

    // Hero target temperature readout.
    let temp_col = if st.power && st.online { p.ink } else { p.muted };
    let temp_str = if (shown_temp - shown_temp.round()).abs() < 0.05 {
        format!("{:.0}°C", shown_temp)
    } else {
        format!("{shown_temp:.1}°C")
    };
    painter.text(
        pos2(rect.center().x, rect.top() + 48.0),
        Align2::CENTER_CENTER,
        temp_str,
        FontId::proportional(52.0),
        temp_col,
    );

    // Subtle uppercase monospace metadata line.
    let ind = st
        .indoor_temperature
        .map(|t| format!("{t:.1}°C"))
        .unwrap_or_else(|| "--".into());
    let out = st
        .outdoor_temperature
        .map(|t| format!(" · {} {t:.1}°C", tr(lang, "EXT", "OUT")))
        .unwrap_or_default();
    let sub = format!(
        "{} {ind}{out}   {} {:.0}–{:.0}°C",
        tr(lang, "INT", "INDOOR"),
        tr(lang, "OBJ", "TARGET"),
        st.min_temp,
        st.max_temp
    );
    painter.text(
        pos2(rect.center().x, rect.top() + 92.0),
        Align2::CENTER_CENTER,
        sub,
        FontId::monospace(10.5),
        p.muted,
    );

    // Horizontal tactile slider track + fill.
    let track_h = 6.0;
    let track_rect = Rect::from_min_max(
        pos2(track_l, track_y - track_h * 0.5),
        pos2(track_r, track_y + track_h * 0.5),
    );
    painter.rect_filled(track_rect, Rounding::same(track_h * 0.5), p.surface_hover);

    let thumb_x = track_l + frac * track_w;
    let fill_rect = Rect::from_min_max(
        pos2(track_l, track_y - track_h * 0.5),
        pos2(thumb_x.max(track_l + track_h), track_y + track_h * 0.5),
    );
    painter.rect_filled(fill_rect, Rounding::same(track_h * 0.5), active_col);

    // Indoor temperature reference marker on track.
    if let Some(ind_t) = st.indoor_temperature {
        let ind_f = ((ind_t - st.min_temp) / span).clamp(0.0, 1.0) as f32;
        let ix = track_l + ind_f * track_w;
        painter.line_segment(
            [pos2(ix, track_y - 6.0), pos2(ix, track_y + 6.0)],
            Stroke::new(1.5_f32, p.muted.gamma_multiply(0.7)),
        );
    }

    // Crisp circular thumb.
    let thumb_r = if preview.is_some() { 11.0 } else { 9.0 };
    let thumb_pos = pos2(thumb_x, track_y);
    painter.circle_filled(thumb_pos, thumb_r, p.ink);
    painter.circle_stroke(thumb_pos, thumb_r, Stroke::new(2.5_f32, active_col));

    committed
}
