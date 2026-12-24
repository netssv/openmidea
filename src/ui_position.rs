use crate::config::{save_config, AppConfig, WindowAnchor};
use crate::ui_controls::{make_section_label, set_active_style};
use gtk::gdk::{Cursor, CursorType, EventMask, Rectangle};
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const MARGIN_X: i32 = 12;
const MARGIN_Y: i32 = 8;

pub fn screen_workarea(window: &gtk::Window) -> Option<Rectangle> {
    let display = gtk::gdk::Display::default()?;
    let mon = window
        .window()
        .and_then(|w| display.monitor_at_window(&w))
        .or_else(|| display.primary_monitor())
        .or_else(|| display.monitor(0))?;
    Some(mon.workarea())
}

fn clamp_to_workarea(wa: Rectangle, x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
    let max_x = (wa.x() + wa.width() - w - 4).max(wa.x() + 4);
    let max_y = (wa.y() + wa.height() - h - 4).max(wa.y() + 4);
    (x.clamp(wa.x() + 4, max_x), y.clamp(wa.y() + 4, max_y))
}

fn window_dims(window: &gtk::Window, wa: Rectangle) -> (i32, i32) {
    let (mut w, mut h) = window.size();
    if w <= 1 {
        w = 340.min((wa.width() - 16).max(260));
    }
    if h <= 1 {
        h = window.preferred_height().1.min(wa.height() - 16);
    }
    (w, h)
}

pub fn position_window(window: &gtk::Window, cfg: &AppConfig) {
    let Some(wa) = screen_workarea(window) else { return; };
    let (w, h) = window_dims(window, wa);
    let (left, right) = (wa.x() + MARGIN_X, wa.x() + wa.width() - w - MARGIN_X);
    let (top, bottom) = (wa.y() + MARGIN_Y, wa.y() + wa.height() - h - MARGIN_Y);
    let (cx, cy) = (wa.x() + (wa.width() - w) / 2, wa.y() + (wa.height() - h) / 2);

    let (x, y) = match cfg.window_anchor {
        WindowAnchor::TopLeft => (left, top),
        WindowAnchor::TopCenter => (cx, top),
        WindowAnchor::TopRight => (right, top),
        WindowAnchor::CenterLeft => (left, cy),
        WindowAnchor::Center => (cx, cy),
        WindowAnchor::CenterRight => (right, cy),
        WindowAnchor::BottomLeft => (left, bottom),
        WindowAnchor::BottomCenter => (cx, bottom),
        WindowAnchor::BottomRight => (right, bottom),
        WindowAnchor::Custom => match (cfg.window_x, cfg.window_y) {
            (Some(px), Some(py)) => (px, py),
            _ => (right, top),
        },
    };
    let (fx, fy) = clamp_to_workarea(wa, x, y, w, h);
    window.move_(fx, fy);
}

pub fn attach_header_drag(
    window: &gtk::Window,
    drag_box: &gtk::EventBox,
    cfg_rc: &Rc<RefCell<AppConfig>>,
    on_custom_move: Rc<dyn Fn()>,
) {
    drag_box.set_visible_window(false);
    drag_box.set_tooltip_text(Some("Arrastra para mover el widget"));
    drag_box.add_events(EventMask::BUTTON_PRESS_MASK | EventMask::BUTTON_RELEASE_MASK | EventMask::POINTER_MOTION_MASK);

    drag_box.connect_realize(|eb| {
        if let Some(gw) = eb.window() {
            let cur = Cursor::from_name(&gw.display(), "grab")
                .or_else(|| Cursor::for_display(&gw.display(), CursorType::Fleur));
            gw.set_cursor(cur.as_ref());
        }
    });

    let drag_state: Rc<RefCell<Option<(f64, f64, i32, i32)>>> = Rc::new(RefCell::new(None));
    let (w1, ds1) = (window.clone(), Rc::clone(&drag_state));
    drag_box.connect_button_press_event(move |_, e| {
        if e.button() == 1 {
            let (rx, ry) = e.root();
            let (wx, wy) = w1.position();
            *ds1.borrow_mut() = Some((rx, ry, wx, wy));
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });

    let (w2, ds2) = (window.clone(), Rc::clone(&drag_state));
    drag_box.connect_motion_notify_event(move |_, e| {
        if let Some((srx, sry, swx, swy)) = *ds2.borrow() {
            let (rx, ry) = e.root();
            let (nx, ny) = (swx + (rx - srx).round() as i32, swy + (ry - sry).round() as i32);
            let (fx, fy) = screen_workarea(&w2)
                .map(|wa| { let (ww, wh) = window_dims(&w2, wa); clamp_to_workarea(wa, nx, ny, ww, wh) })
                .unwrap_or((nx, ny));
            w2.move_(fx, fy);
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });

    let (w3, ds3, cfg) = (window.clone(), Rc::clone(&drag_state), Rc::clone(cfg_rc));
    drag_box.connect_button_release_event(move |_, e| {
        if e.button() == 1 && ds3.borrow_mut().take().is_some() {
            let (wx, wy) = w3.position();
            let mut c = cfg.borrow_mut();
            c.window_anchor = WindowAnchor::Custom;
            c.window_x = Some(wx);
            c.window_y = Some(wy);
            save_config(&c);
            drop(c);
            on_custom_move();
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });
}

pub fn build_position_section(
    window: &gtk::Window,
    cfg_rc: &Rc<RefCell<AppConfig>>,
) -> (gtk::Box, Rc<dyn Fn()>) {
    let wrap = gtk::Box::new(gtk::Orientation::Vertical, 6);
    wrap.pack_start(&make_section_label("POSICIÓN Y BORDES"), false, false, 0);

    let grid = gtk::Grid::new();
    grid.set_row_spacing(4);
    grid.set_column_spacing(4);
    grid.set_column_homogeneous(true);

    let items: [(WindowAnchor, &str, i32, i32); 9] = [
        (WindowAnchor::TopLeft, "↖", 0, 0),
        (WindowAnchor::TopCenter, "↑", 1, 0),
        (WindowAnchor::TopRight, "↗", 2, 0),
        (WindowAnchor::CenterLeft, "←", 0, 1),
        (WindowAnchor::Center, "•", 1, 1),
        (WindowAnchor::CenterRight, "→", 2, 1),
        (WindowAnchor::BottomLeft, "↙", 0, 2),
        (WindowAnchor::BottomCenter, "↓", 1, 2),
        (WindowAnchor::BottomRight, "↘", 2, 2),
    ];

    let mut btns: Vec<(WindowAnchor, gtk::Button)> = Vec::new();
    let current = cfg_rc.borrow().window_anchor;
    for (anchor, label, col, row) in items {
        let btn = gtk::Button::with_label(label);
        btn.set_can_focus(false);
        set_active_style(&btn, current == anchor, false);
        grid.attach(&btn, col, row, 1, 1);
        btns.push((anchor, btn));
    }

    let sync_btns: Rc<dyn Fn()> = {
        let cfg = Rc::clone(cfg_rc);
        let group = btns.clone();
        Rc::new(move || {
            let cur = cfg.borrow().window_anchor;
            for (a, b) in &group {
                set_active_style(b, *a == cur, false);
            }
        })
    };

    for (anchor, btn) in &btns {
        let cfg = Rc::clone(cfg_rc);
        let w = window.clone();
        let sync = Rc::clone(&sync_btns);
        let target = *anchor;
        btn.connect_clicked(move |_| {
            {
                let mut c = cfg.borrow_mut();
                c.window_anchor = target;
                c.window_x = None;
                c.window_y = None;
                save_config(&c);
                position_window(&w, &c);
            }
            sync();
        });
    }

    let hint = gtk::Label::new(Some("Arrastra la cabecera para mover libremente"));
    hint.set_halign(gtk::Align::Start);
    hint.style_context().add_class("midea-sub");

    wrap.pack_start(&grid, false, false, 0);
    wrap.pack_start(&hint, false, false, 0);
    (wrap, sync_btns)
}
