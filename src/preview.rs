use crate::config::ThemeMode;
use crate::models::AcState;
use crate::theme::palette;
use cairo::{Context, Format, ImageSurface};
use std::fs::File;

fn hex_rgb(hex: &str) -> (f64, f64, f64) {
    let h = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(0) as f64 / 255.0;
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(0) as f64 / 255.0;
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(0) as f64 / 255.0;
    (r, g, b)
}

fn round_rect(cr: &Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let pi = std::f64::consts::PI;
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -pi / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, pi / 2.0);
    cr.arc(x + r, y + h - r, r, pi / 2.0, pi);
    cr.arc(x + r, y + r, r, pi, 3.0 * pi / 2.0);
    cr.close_path();
}

fn sample_state() -> AcState {
    AcState {
        online: true, power: true, target_temperature: 23.0,
        indoor_temperature: Some(24.2), outdoor_temperature: Some(24.6),
        mode: "cool".into(), fan_speed: "high".into(), swing_mode: "vertical".into(),
        compressor_freq_hz: Some(38), compressor_current_a: Some(3),
        compressor_voltage_v: Some(220), updated_at: "23:21:04".into(),
        ..Default::default()
    }
}

pub fn render_preview(mode: ThemeMode, out_path: &str) -> Result<(), String> {
    let (w, h) = (360, 440);
    let surface = ImageSurface::create(Format::ARgb32, w, h).map_err(|e| e.to_string())?;
    let cr = Context::new(&surface).map_err(|e| e.to_string())?;
    let p = palette(mode);
    let s = sample_state();

    let (br, bg, bb) = hex_rgb(p.bg);
    let (sr, sg, sb) = hex_rgb(p.surface);
    let (ir, ig, ib) = hex_rgb(p.ink);
    let (mr, mg, mb) = hex_rgb(p.muted);
    let (ar, ag, ab) = hex_rgb(p.accent);
    let (gr, gg, gb) = hex_rgb(p.sage);

    // Outer panel
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
    cr.paint().map_err(|e| e.to_string())?;
    round_rect(&cr, 8.0, 8.0, 344.0, 424.0, 14.0);
    cr.set_source_rgb(br, bg, bb);
    let _ = cr.fill_preserve();
    cr.set_source_rgba(ir, ig, ib, 0.14);
    cr.set_line_width(1.0);
    let _ = cr.stroke();

    // Header
    cr.select_font_face("Adwaita Sans", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(14.0);
    cr.set_source_rgb(ir, ig, ib);
    cr.move_to(24.0, 38.0);
    let _ = cr.show_text("MIDEA");
    cr.select_font_face("Adwaita Sans", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
    cr.set_font_size(11.0);
    cr.set_source_rgb(mr, mg, mb);
    cr.move_to(24.0, 54.0);
    let _ = cr.show_text("Luchinas");

    // Status pill
    round_rect(&cr, 174.0, 26.0, 74.0, 22.0, 11.0);
    cr.set_source_rgb(sr, sg, sb);
    let _ = cr.fill();
    cr.set_font_size(9.5);
    cr.set_source_rgb(gr, gg, gb);
    cr.move_to(186.0, 40.5);
    let _ = cr.show_text("EN LÍNEA");

    // Power pill
    round_rect(&cr, 286.0, 24.0, 50.0, 26.0, 8.0);
    cr.set_source_rgb(ar, ag, ab);
    let _ = cr.fill();
    cr.set_source_rgb(0.97, 0.95, 0.93);
    cr.set_font_size(11.0);
    cr.move_to(301.0, 41.0);
    let _ = cr.show_text("ON");

    // Gear button
    round_rect(&cr, 254.0, 24.0, 26.0, 26.0, 8.0);
    cr.set_source_rgb(sr, sg, sb);
    let _ = cr.fill();
    cr.set_source_rgb(ir, ig, ib);
    cr.move_to(262.0, 41.0);
    let _ = cr.show_text("⚙");

    // Hero temp card
    round_rect(&cr, 24.0, 70.0, 312.0, 118.0, 10.0);
    cr.set_source_rgb(sr, sg, sb);
    let _ = cr.fill();
    cr.select_font_face("Adwaita Mono", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(40.0);
    cr.set_source_rgb(ir, ig, ib);
    cr.move_to(122.0, 118.0);
    let _ = cr.show_text(&format!("{:.1}°", s.target_temperature));

    // Slider track + active fill + thumb
    round_rect(&cr, 40.0, 134.0, 280.0, 8.0, 4.0);
    cr.set_source_rgb(br, bg, bb);
    let _ = cr.fill();
    round_rect(&cr, 40.0, 134.0, 140.0, 8.0, 4.0);
    cr.set_source_rgb(ar, ag, ab);
    let _ = cr.fill();
    cr.arc(180.0, 138.0, 9.0, 0.0, 2.0 * std::f64::consts::PI);
    cr.set_source_rgb(ir, ig, ib);
    let _ = cr.fill_preserve();
    cr.set_source_rgb(ar, ag, ab);
    cr.set_line_width(2.0);
    let _ = cr.stroke();

    // Indoor / Outdoor
    cr.set_font_size(12.5);
    cr.set_source_rgb(ir, ig, ib);
    cr.move_to(56.0, 174.0);
    let _ = cr.show_text("INT 24.2°");
    cr.move_to(216.0, 174.0);
    let _ = cr.show_text("EXT 24.6°");

    // Draw segmented rows
    let draw_row = |y: f64, title: &str, items: &[&str], active: usize| {
        cr.select_font_face("Adwaita Sans", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
        cr.set_font_size(9.5);
        cr.set_source_rgb(mr, mg, mb);
        cr.move_to(24.0, y);
        let _ = cr.show_text(title);
        let n = items.len() as f64;
        let gap = 6.0;
        let bw = (312.0 - gap * (n - 1.0)) / n;
        for (i, label) in items.iter().enumerate() {
            let x = 24.0 + i as f64 * (bw + gap);
            round_rect(&cr, x, y + 6.0, bw, 28.0, 8.0);
            if i == active {
                cr.set_source_rgb(ar, ag, ab);
            } else {
                cr.set_source_rgb(sr, sg, sb);
            }
            let _ = cr.fill();
            cr.set_font_size(10.0);
            if i == active {
                cr.set_source_rgb(0.97, 0.95, 0.93);
            } else {
                cr.set_source_rgb(ir, ig, ib);
            }
            cr.move_to(x + 8.0, y + 24.0);
            let _ = cr.show_text(label);
        }
    };

    draw_row(210.0, "MODO", &["AUTO", "FRÍO", "SECO", "VENT."], 1);
    draw_row(268.0, "VENTILADOR", &["SIL.", "BAJO", "MED.", "ALTO", "AUTO", "MAX"], 3);
    draw_row(326.0, "OSCILACIÓN", &["NO", "HOR.", "VER.", "AMBOS"], 2);

    // Footer
    cr.set_font_size(10.5);
    cr.set_source_rgb(mr, mg, mb);
    cr.move_to(24.0, 412.0);
    let _ = cr.show_text("192.168.68.54 · Err 29 · 23:21");

    let mut file = File::create(out_path).map_err(|e| e.to_string())?;
    surface.write_to_png(&mut file).map_err(|e| e.to_string())
}
