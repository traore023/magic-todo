//! The few strings shown by the Rust side (tray menu, notifications, window
//! titles). Everything else is translated in the UI.

use crate::models::Settings;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
}

pub fn lang(settings: &Settings) -> Lang {
    match settings.language.as_str() {
        "fr" => Lang::Fr,
        "en" => Lang::En,
        _ => {
            let sys = sys_locale::get_locale().unwrap_or_default().to_lowercase();
            if sys.starts_with("fr") {
                Lang::Fr
            } else {
                Lang::En
            }
        }
    }
}

pub fn t(lang: Lang, key: &str) -> &'static str {
    use Lang::*;
    match (key, lang) {
        ("show_bubble", Fr) => "Afficher la bulle",
        ("show_bubble", En) => "Show bubble",
        ("hide_bubble", Fr) => "Masquer la bulle",
        ("hide_bubble", En) => "Hide bubble",
        ("open_tasks", Fr) => "Tâches du jour",
        ("open_tasks", En) => "Today's tasks",
        ("break_now", Fr) => "Faire une pause maintenant",
        ("break_now", En) => "Take a break now",
        ("settings", Fr) => "Paramètres…",
        ("settings", En) => "Settings…",
        ("quit", Fr) => "Quitter Bulle",
        ("quit", En) => "Quit Bulle",
        ("settings_title", Fr) => "Paramètres de Bulle",
        ("settings_title", En) => "Bulle Settings",
        ("reminder_title", Fr) => "Tâches du jour",
        ("reminder_title", En) => "Today's tasks",
        _ => "",
    }
}

pub fn reminder_body(lang: Lang, count: i64) -> String {
    match (lang, count) {
        (Lang::Fr, 1) => "Il vous reste 1 tâche à faire aujourd'hui.".into(),
        (Lang::Fr, n) => format!("Il vous reste {n} tâches à faire aujourd'hui."),
        (Lang::En, 1) => "You have 1 task left today.".into(),
        (Lang::En, n) => format!("You have {n} tasks left today."),
    }
}

pub fn tray_tooltip(lang: Lang, count: i64) -> String {
    match (lang, count) {
        (Lang::Fr, 0 | 1) => format!("Bulle — {count} tâche aujourd'hui"),
        (Lang::Fr, _) => format!("Bulle — {count} tâches aujourd'hui"),
        (Lang::En, 1) => "Bulle — 1 task today".into(),
        (Lang::En, _) => format!("Bulle — {count} tasks today"),
    }
}
