//! Pure timing rules for reminders and screen breaks, kept free of any Tauri
//! type so they are easy to test.

use crate::models::Settings;
use chrono::{Datelike, Duration, NaiveDateTime, NaiveTime};

pub fn parse_hhmm(s: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(s.trim(), "%H:%M").ok()
}

/// True when `now` falls on an active day and inside the active hours.
/// An end time before the start time means the range crosses midnight.
pub fn is_active(settings: &Settings, now: NaiveDateTime) -> bool {
    let weekday = now.weekday().number_from_monday() as u8;
    if !settings.active_days.contains(&weekday) {
        return false;
    }
    let (Some(start), Some(end)) = (
        parse_hhmm(&settings.active_start),
        parse_hhmm(&settings.active_end),
    ) else {
        return true;
    };
    let t = now.time();
    if start == end {
        true
    } else if start < end {
        t >= start && t < end
    } else {
        t >= start || t < end
    }
}

/// What the scheduler should do with a periodic timer at `now`.
#[derive(Debug, PartialEq, Eq)]
pub enum Tick {
    /// Not yet due.
    Wait,
    /// Due and inside active hours: fire, then schedule the next one.
    Fire,
    /// Due but outside active hours: skip silently and reschedule.
    Skip,
}

pub fn check(settings: &Settings, now: NaiveDateTime, due: NaiveDateTime) -> Tick {
    if now < due {
        Tick::Wait
    } else if is_active(settings, now) {
        Tick::Fire
    } else {
        Tick::Skip
    }
}

pub fn minutes(m: u32) -> Duration {
    Duration::minutes(m as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn at(date: &str, time: &str) -> NaiveDateTime {
        NaiveDate::parse_from_str(date, "%Y-%m-%d")
            .unwrap()
            .and_time(parse_hhmm(time).unwrap())
    }

    #[test]
    fn active_hours_and_days() {
        // Defaults: Mon–Fri, 09:00–19:00.
        // 2026-12-15 is a Tuesday, 2026-12-19 a Saturday.
        let s = Settings::default();
        assert!(is_active(&s, at("2026-12-15", "09:00")));
        assert!(is_active(&s, at("2026-12-15", "18:59")));
        assert!(!is_active(&s, at("2026-12-15", "19:00")));
        assert!(!is_active(&s, at("2026-12-15", "08:30")));
        assert!(!is_active(&s, at("2026-12-19", "12:00")));
    }

    #[test]
    fn overnight_range() {
        let s = Settings {
            active_start: "22:00".into(),
            active_end: "02:00".into(),
            active_days: (1..=7).collect(),
            ..Settings::default()
        };
        assert!(is_active(&s, at("2026-12-15", "23:30")));
        assert!(is_active(&s, at("2026-12-15", "01:00")));
        assert!(!is_active(&s, at("2026-12-15", "12:00")));
    }

    #[test]
    fn tick_decisions() {
        let s = Settings::default();
        let due = at("2026-12-15", "11:00");
        assert_eq!(check(&s, at("2026-12-15", "10:59"), due), Tick::Wait);
        assert_eq!(check(&s, at("2026-12-15", "11:00"), due), Tick::Fire);
        assert_eq!(check(&s, at("2026-12-15", "20:00"), due), Tick::Skip);
    }
}
