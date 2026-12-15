//! The few strings shown by the Rust side (tray menu, notifications, window
//! titles). Everything else is translated in the UI (src/lib/i18n.ts).

use crate::models::Settings;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Fr,
    Tr,
    De,
    Es,
}

fn from_code(code: &str) -> Option<Lang> {
    match code.get(..2)?.to_ascii_lowercase().as_str() {
        "en" => Some(Lang::En),
        "fr" => Some(Lang::Fr),
        "tr" => Some(Lang::Tr),
        "de" => Some(Lang::De),
        "es" => Some(Lang::Es),
        _ => None,
    }
}

pub fn lang(settings: &Settings) -> Lang {
    from_code(&settings.language)
        .or_else(|| sys_locale::get_locale().and_then(|l| from_code(&l)))
        .unwrap_or(Lang::En)
}

/// Fills `{name}`. Without a name, drops it with the space or comma before it
/// ("Allez {name}, on s'y met ?" → "Allez, on s'y met ?").
pub fn with_name(template: &str, name: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        template.replace(", {name}", "").replace(" {name}", "")
    } else {
        template.replace("{name}", name)
    }
}

pub fn t(lang: Lang, key: &str) -> &'static str {
    use Lang::*;
    match (key, lang) {
        ("show_bubble", En) => "Show bubble",
        ("show_bubble", Fr) => "Afficher la bulle",
        ("show_bubble", Tr) => "Baloncuğu göster",
        ("show_bubble", De) => "Blase anzeigen",
        ("show_bubble", Es) => "Mostrar burbuja",
        ("hide_bubble", En) => "Hide bubble",
        ("hide_bubble", Fr) => "Masquer la bulle",
        ("hide_bubble", Tr) => "Baloncuğu gizle",
        ("hide_bubble", De) => "Blase ausblenden",
        ("hide_bubble", Es) => "Ocultar burbuja",
        ("open_tasks", En) => "Today's tasks",
        ("open_tasks", Fr) => "Tâches du jour",
        ("open_tasks", Tr) => "Bugünün görevleri",
        ("open_tasks", De) => "Heutige Aufgaben",
        ("open_tasks", Es) => "Tareas de hoy",
        ("break_now", En) => "Take a break now",
        ("break_now", Fr) => "Faire une pause maintenant",
        ("break_now", Tr) => "Şimdi mola ver",
        ("break_now", De) => "Jetzt Pause machen",
        ("break_now", Es) => "Tomar un descanso ahora",
        ("settings", En) => "Settings…",
        ("settings", Fr) => "Paramètres…",
        ("settings", Tr) => "Ayarlar…",
        ("settings", De) => "Einstellungen…",
        ("settings", Es) => "Ajustes…",
        ("quit", En) => "Quit Magic To-Do",
        ("quit", Fr) => "Quitter Magic To-Do",
        ("quit", Tr) => "Magic To-Do'dan çık",
        ("quit", De) => "Magic To-Do beenden",
        ("quit", Es) => "Salir de Magic To-Do",
        ("settings_title", En) => "Magic To-Do Settings",
        ("settings_title", Fr) => "Paramètres de Magic To-Do",
        ("settings_title", Tr) => "Magic To-Do Ayarları",
        ("settings_title", De) => "Magic To-Do – Einstellungen",
        ("settings_title", Es) => "Ajustes de Magic To-Do",
        ("reminder_title", En) => "Today's tasks",
        ("reminder_title", Fr) => "Tâches du jour",
        ("reminder_title", Tr) => "Bugünün görevleri",
        ("reminder_title", De) => "Heutige Aufgaben",
        ("reminder_title", Es) => "Tareas de hoy",
        ("task_time_title", En) => "It's time",
        ("task_time_title", Fr) => "C'est l'heure",
        ("task_time_title", Tr) => "Zamanı geldi",
        ("task_time_title", De) => "Es ist so weit",
        ("task_time_title", Es) => "Es la hora",
        _ => "",
    }
}

/// Reminder text that reflects progress: nothing done yet, under half,
/// over half, or only one left.
pub fn reminder_body(lang: Lang, name: &str, left: i64, total: i64) -> String {
    use Lang::*;
    let total = total.max(left);
    let done = total - left;
    let stage = if left == 1 {
        3
    } else if done == 0 {
        0
    } else if done * 2 >= total {
        2
    } else {
        1
    };
    let template = match (lang, stage) {
        (En, 0) => "{left} of {total} tasks left. Come on {name}, let's get started!",
        (En, 1) => "{left} of {total} tasks left. Keep going {name}, you've got this.",
        (En, 2) => "{left} of {total} tasks left. Great progress, {name}!",
        (En, _) => "Only 1 of {total} tasks left, {name}. Almost there, well done!",
        (Fr, 0) => "Il te reste {left} tâches sur {total}. Allez {name}, on s'y met ?",
        (Fr, 1) => "Il te reste {left} tâches sur {total}. Courage {name}, tu peux le faire.",
        (Fr, 2) => "Il te reste {left} tâches sur {total}. Belle progression, {name} !",
        (Fr, _) => "Plus qu'une tâche sur {total}, {name}. Tu y es presque, bravo !",
        (Tr, 0) => "{total} görevden {left} tanesi kaldı. Hadi {name}, başlayalım!",
        (Tr, 1) => "{total} görevden {left} tanesi kaldı. Devam {name}, yapabilirsin.",
        (Tr, 2) => "{total} görevden {left} tanesi kaldı. Harika gidiyorsun, {name}!",
        (Tr, _) => "{total} görevden sadece 1 tane kaldı, {name}. Az kaldı, bravo!",
        (De, 0) => "Noch {left} von {total} Aufgaben. Los geht's, {name}!",
        (De, 1) => "Noch {left} von {total} Aufgaben. Dranbleiben, {name}, du schaffst das.",
        (De, 2) => "Noch {left} von {total} Aufgaben. Toller Fortschritt, {name}!",
        (De, _) => "Nur noch 1 von {total} Aufgaben, {name}. Fast geschafft, super!",
        (Es, 0) => "Te quedan {left} de {total} tareas. ¡Vamos {name}, a empezar!",
        (Es, 1) => "Te quedan {left} de {total} tareas. Ánimo {name}, tú puedes.",
        (Es, 2) => "Te quedan {left} de {total} tareas. ¡Buen progreso, {name}!",
        (Es, _) => "Solo te queda 1 de {total} tareas, {name}. ¡Ya casi, bravo!",
    };
    with_name(template, name)
        .replace("{left}", &left.to_string())
        .replace("{total}", &total.to_string())
}

pub fn tray_tooltip(lang: Lang, count: i64) -> String {
    use Lang::*;
    match (lang, count) {
        (En, 1) => "Magic To-Do — 1 task today".into(),
        (En, n) => format!("Magic To-Do — {n} tasks today"),
        (Fr, 0 | 1) => format!("Magic To-Do — {count} tâche aujourd'hui"),
        (Fr, n) => format!("Magic To-Do — {n} tâches aujourd'hui"),
        (Tr, n) => format!("Magic To-Do — bugün {n} görev"),
        (De, 1) => "Magic To-Do — 1 Aufgabe heute".into(),
        (De, n) => format!("Magic To-Do — {n} Aufgaben heute"),
        (Es, 1) => "Magic To-Do — 1 tarea hoy".into(),
        (Es, n) => format!("Magic To-Do — {n} tareas hoy"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_filled_or_dropped() {
        assert_eq!(
            with_name("Allez {name}, on s'y met ?", "Fabian"),
            "Allez Fabian, on s'y met ?"
        );
        assert_eq!(
            with_name("Allez {name}, on s'y met ?", ""),
            "Allez, on s'y met ?"
        );
        assert_eq!(with_name("Great progress, {name}!", " "), "Great progress!");
    }

    #[test]
    fn reminder_reflects_progress() {
        let fr = |l, t| reminder_body(Lang::Fr, "Fabian", l, t);
        assert!(fr(9, 9).contains("on s'y met"));
        assert!(fr(8, 9).contains("Courage"));
        assert!(fr(4, 9).contains("Belle progression"));
        assert!(fr(1, 9).starts_with("Plus qu'une tâche sur 9"));
        assert_eq!(
            reminder_body(Lang::En, "", 4, 9),
            "4 of 9 tasks left. Great progress!"
        );
    }

    #[test]
    fn every_language_has_every_key() {
        for lang in [Lang::En, Lang::Fr, Lang::Tr, Lang::De, Lang::Es] {
            for key in [
                "show_bubble",
                "hide_bubble",
                "open_tasks",
                "break_now",
                "settings",
                "quit",
                "settings_title",
                "reminder_title",
                "task_time_title",
            ] {
                assert!(!t(lang, key).is_empty(), "{lang:?} {key}");
            }
        }
    }
}
