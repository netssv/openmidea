use crate::theme::Palette;

pub fn build_css(p: Palette) -> String {
    let accent_ink = p.accent_ink;
    format!(
        r#"
        window, .midea-root {{
            background-color: {bg};
            color: {ink};
            font-family: "Adwaita Sans", sans-serif;
            border: 1px solid {border};
            border-radius: 14px;
        }}
        .midea-title {{ font-size: 13px; font-weight: 700; letter-spacing: 0.08em; color: {ink}; }}
        .midea-sub {{ font-size: 11px; color: {muted}; }}
        .midea-card {{ background-color: {surface}; border: 1px solid {border}; border-radius: 10px; padding: 8px 10px; }}
        .midea-scroll, .midea-scroll viewport {{ background-color: transparent; border: none; }}
        scrollbar {{ background-color: transparent; border: none; }}
        scrollbar slider {{ background-color: {border}; border-radius: 999px; min-width: 5px; min-height: 28px; }}
        scrollbar slider:hover {{ background-color: {muted}; }}
        .midea-nav-bar {{ background-color: {surface}; border: 1px solid {border}; border-radius: 10px; padding: 3px; }}
        button.midea-nav-btn, button.midea-nav-active {{
            background-image: none;
            border-radius: 7px;
            padding: 5px 2px;
            font-size: 10px;
            box-shadow: none;
        }}
        button.midea-nav-btn {{
            background-color: transparent;
            color: {muted};
            border: 1px solid transparent;
            font-weight: 600;
        }}
        button.midea-nav-btn:hover {{
            color: {ink};
            background-color: {surface_hover};
        }}
        button.midea-nav-active {{
            background-color: {accent};
            color: {accent_ink};
            border: 1px solid {accent};
            font-weight: 700;
        }}
        .midea-hint {{
            font-size: 10px;
            color: {ochre};
        }}
        button:disabled {{
            opacity: 0.42;
        }}
        .midea-temp-big {{
            font-family: "Adwaita Mono", monospace;
            font-size: 38px;
            font-weight: 700;
            color: {ink};
        }}
        .midea-metric {{
            font-family: "Adwaita Mono", monospace;
            font-size: 15px;
            font-weight: 600;
            color: {ink};
        }}
        .midea-kicker {{
            font-size: 10px;
            font-weight: 700;
            letter-spacing: 0.08em;
            color: {muted};
        }}
        .midea-tech-k {{
            font-size: 10px;
            color: {muted};
        }}
        .midea-tech-v {{
            font-family: "Adwaita Mono", monospace;
            font-size: 10px;
            font-weight: 600;
            color: {ink};
        }}
        .midea-tech-ok {{ color: {sage}; }}
        .midea-tech-warn {{ color: {ochre}; }}
        .midea-pill-online, .midea-pill-sync, .midea-pill-off {{
            background-color: {surface};
            border: 1px solid {border};
            border-radius: 999px;
            padding: 2px 8px;
            font-size: 10px;
            font-weight: 700;
        }}
        .midea-pill-online {{ color: {sage}; }}
        .midea-pill-sync {{ color: {ochre}; }}
        .midea-pill-off {{ color: {brick}; }}
        button.midea-btn, button.midea-icon-btn {{
            background-image: none;
            background-color: {surface};
            color: {ink};
            border: 1px solid {border};
            border-radius: 8px;
            padding: 5px 8px;
            font-size: 11px;
            font-weight: 600;
            box-shadow: none;
        }}
        button.midea-icon-btn {{
            padding: 4px 8px;
            font-size: 14px;
        }}
        button.midea-btn:hover, button.midea-icon-btn:hover {{
            background-color: {surface_hover};
        }}
        button.midea-btn-active, button.midea-btn-sage {{
            background-image: none;
            color: {accent_ink};
            border-radius: 8px;
            padding: 5px 8px;
            font-size: 11px;
            font-weight: 700;
            box-shadow: none;
        }}
        button.midea-btn-active {{
            background-color: {accent};
            border: 1px solid {accent};
        }}
        button.midea-btn-sage {{
            background-color: {sage};
            border: 1px solid {sage};
        }}
        entry {{
            background-color: {bg};
            color: {ink};
            border: 1px solid {border};
            border-radius: 8px;
            padding: 6px 9px;
            font-size: 12px;
        }}
        button.midea-link-btn {{
            background: transparent;
            border: none;
            box-shadow: none;
            color: {muted};
            font-size: 11px;
            padding: 2px 4px;
        }}
        button.midea-link-btn:hover {{
            color: {ink};
        }}
        scale trough {{
            background-color: {bg};
            border: 1px solid {border};
            border-radius: 6px;
            min-height: 8px;
        }}
        scale highlight {{
            background-color: {accent};
            border-radius: 6px;
            min-height: 8px;
        }}
        scale slider {{
            background-image: none;
            background-color: {ink};
            border: 2px solid {accent};
            border-radius: 999px;
            min-width: 18px;
            min-height: 18px;
            box-shadow: none;
        }}
        "#,
        bg = p.bg,
        surface = p.surface,
        surface_hover = p.surface_hover,
        border = p.border,
        ink = p.ink,
        muted = p.muted,
        accent = p.accent,
        sage = p.sage,
        ochre = p.ochre,
        brick = p.brick,
        accent_ink = accent_ink,
    )
}
