//! Settings are stored as a single JSON document so new options never need
//! a schema migration.

use crate::models::Settings;
use rusqlite::{params, Connection, OptionalExtension};

const KEY: &str = "app";

pub fn load(conn: &Connection) -> Settings {
    let raw: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [KEY], |r| {
            r.get(0)
        })
        .optional()
        .unwrap_or(None);
    raw.and_then(|s| serde_json::from_str::<Settings>(&s).ok())
        .unwrap_or_default()
        .sanitized()
}

pub fn save(conn: &Connection, settings: &Settings) -> rusqlite::Result<()> {
    let json = serde_json::to_string(settings).expect("settings serialize");
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![KEY, json],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    #[test]
    fn defaults_when_empty_then_roundtrip() {
        let db = Db::memory();
        let conn = db.lock();
        let mut s = load(&conn);
        assert_eq!(s, Settings::default());
        s.bubble_size = 80;
        s.carry_over = false;
        save(&conn, &s).unwrap();
        assert_eq!(load(&conn), s);
    }

    #[test]
    fn master_sound_switch_silences_everything() {
        let mut s = Settings::default();
        assert!(s.reminder_sound_on() && s.break_sound_on());
        s.sounds_enabled = false;
        assert!(!s.reminder_sound_on() && !s.break_sound_on());
        s.sounds_enabled = true;
        s.reminder_sound = false;
        assert!(!s.reminder_sound_on() && s.break_sound_on());
    }

    #[test]
    fn partial_json_falls_back_to_defaults() {
        let db = Db::memory();
        let conn = db.lock();
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('app', '{\"bubbleSize\": 999}')",
            [],
        )
        .unwrap();
        let s = load(&conn);
        assert_eq!(s.bubble_size, 80, "clamped");
        assert!(s.carry_over, "missing field uses default");
    }

    #[test]
    fn intervals_never_go_below_their_floor() {
        let db = Db::memory();
        let conn = db.lock();
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('app', '{\"breakIntervalMin\": 1, \"reminderIntervalMin\": 1}')",
            [],
        )
        .unwrap();
        let s = load(&conn);
        assert_eq!(s.break_interval_min, 25);
        assert_eq!(s.reminder_interval_min, 30);
    }
}
