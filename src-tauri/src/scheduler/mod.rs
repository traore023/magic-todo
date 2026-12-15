//! Background clock: day change and carry-over, periodic reminders and
//! screen breaks. Runs in Rust so it works while every window is hidden.

pub mod rules;

use crate::db;
use crate::i18n;
use crate::models::BreakOutcome;
use crate::state::{self, now_local, today, AppState};
use crate::windows::breaks;
use rules::{check, minutes, Tick};
use std::time::Duration;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

/// A short, soft system sound for reminder notifications.
#[cfg(target_os = "macos")]
const NOTIFICATION_SOUND: &str = "Glass";
#[cfg(target_os = "windows")]
const NOTIFICATION_SOUND: &str = "Default";
#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
const NOTIFICATION_SOUND: &str = "message-new-instant";

const TICK: Duration = Duration::from_secs(15);

pub fn start(app: AppHandle) {
    std::thread::spawn(move || loop {
        tick(&app);
        std::thread::sleep(TICK);
    });
}

/// Forget pending timers so new intervals take effect from now.
pub fn reset(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut sched = state.sched();
    sched.next_reminder = None;
    sched.next_break = None;
}

/// Runs carry-over if enabled. Returns true when tasks moved.
pub fn carry_over_now(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    if !state.settings().carry_over {
        return false;
    }
    let moved = db::tasks::carry_over(&mut state.db.lock(), today()).unwrap_or(0);
    moved > 0
}

fn tick(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let now = now_local();

    // New day: carry unfinished tasks over and refresh every view.
    let new_day = {
        let mut sched = state.sched();
        let changed = sched.day != Some(now.date());
        sched.day = Some(now.date());
        changed
    };
    if new_day {
        carry_over_now(app);
        state::tasks_changed(app);
    }

    // Tasks with a time: one notification when their time comes, whatever
    // the active hours (the user picked that time on purpose).
    let since = state.sched().timed_checked.replace(now);
    if let Some(since) = since.filter(|s| *s < now) {
        let fmt = |t: chrono::NaiveDateTime| t.format("%H:%M").to_string();
        // Just past midnight, the window starts at the beginning of the day.
        let after = if since.date() == now.date() {
            fmt(since)
        } else {
            String::new()
        };
        let due = db::tasks::timed_between(&state.db.lock(), now.date(), &after, &fmt(now))
            .unwrap_or_default();
        let lang = i18n::lang(&settings);
        for task in due {
            let mut note = app
                .notification()
                .builder()
                .title(format!(
                    "{} · {}",
                    i18n::t(lang, "task_time_title"),
                    task.due_time.as_deref().unwrap_or("")
                ))
                .body(&task.title);
            if settings.reminder_sound_on() {
                note = note.sound(NOTIFICATION_SOUND);
            }
            let _ = note.show();
        }
    }

    // Reminders.
    if settings.reminders_enabled {
        let interval = minutes(settings.reminder_interval_min);
        let due = *state.sched().next_reminder.get_or_insert(now + interval);
        match check(&settings, now, due) {
            Tick::Wait => {}
            decision => {
                state.sched().next_reminder = Some(now + interval);
                let (count, total) = {
                    let conn = state.db.lock();
                    (
                        db::tasks::count_today(&conn, today()).unwrap_or(0),
                        db::tasks::total_today(&conn, today()).unwrap_or(0),
                    )
                };
                if decision == Tick::Fire && count > 0 {
                    let lang = i18n::lang(&settings);
                    let mut note = app
                        .notification()
                        .builder()
                        .title(i18n::t(lang, "reminder_title"))
                        .body(i18n::reminder_body(lang, &settings.user_name, count, total));
                    if settings.reminder_sound_on() {
                        note = note.sound(NOTIFICATION_SOUND);
                    }
                    let _ = note.show();
                }
            }
        }
    } else {
        state.sched().next_reminder = None;
    }

    // Screen breaks.
    let started = state.sched().break_started;
    if let Some(started) = started {
        // Safety net: never leave a break screen up much longer than asked.
        if now > started + minutes(settings.break_duration_min) + chrono::Duration::seconds(30) {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || breaks::end(&handle, BreakOutcome::Taken));
        }
    } else if settings.breaks_enabled {
        let interval = minutes(settings.break_interval_min);
        let due = *state.sched().next_break.get_or_insert(now + interval);
        match check(&settings, now, due) {
            Tick::Wait => {}
            Tick::Skip => state.sched().next_break = Some(now + interval),
            Tick::Fire => {
                state.sched().next_break = None;
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || breaks::start(&handle));
            }
        }
    } else {
        state.sched().next_break = None;
    }
}
