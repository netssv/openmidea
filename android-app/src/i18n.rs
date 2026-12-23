use crate::config::{Lang, ThemeMode};

#[inline]
pub fn tr(lang: Lang, es: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Es => es,
        Lang::En => en,
    }
}

pub fn theme_label(lang: Lang, mode: ThemeMode) -> &'static str {
    match (lang, mode) {
        (Lang::Es, ThemeMode::Matte) => "Grafito",
        (Lang::En, ThemeMode::Matte) => "Matte",
        (Lang::Es, ThemeMode::Light) => "Claro",
        (Lang::En, ThemeMode::Light) => "Light",
        (Lang::Es, ThemeMode::Dark) => "Oscuro",
        (Lang::En, ThemeMode::Dark) => "Dark",
    }
}
