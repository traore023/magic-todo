//! Shared application state and small helpers used across modules.

use crate::db::{self, Db};
use crate::models::Settings;
use chrono::{Local, NaiveDate, NaiveDateTime};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};

pub struct AppState {
    pub db: Db,
    pub settings: Mutex<Settings>,
    pub sched: Mutex<SchedState>,
    pub ui: Mutex<UiState>,
}

/// Timers driven by the scheduler thread.
#[derive(Default)]
pub struct SchedState {
    pub day: Option<NaiveDate>,
    pub next_reminder: Option<NaiveDateTime>,
    pub next_break: Option<NaiveDateTime>,
    /// When the break currently on screen started.
    pub break_started: Option<NaiveDateTime>,
    /// History row of the break currently on screen.
    pub break_id: Option<i64>,
    /// Up to when timed tasks were checked, so each one notifies once.
    pub timed_checked: Option<NaiveDateTime>,
}

/// Small bits of window bookkeeping.
#[derive(Default)]
pub struct UiState {
    /// When the panel last hid itself after losing focus. A click on the
    /// bubble steals focus first, so we must not reopen it right away.
    pub panel_auto_hidden_at: Option<Instant>,
    /// When the current bubble drag counts as finished (no move since).
    pub move_settles_at: Option<Instant>,
    /// The last position we set ourselves, so we can ignore its echo.
    pub bubble_set_pos: Option<PhysicalPosition<i32>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl AppState {
    pub fn new(db: Db) -> Self {
        let settings = db::settings::load(&db.lock());
        Self {
            db,
            settings: Mutex::new(settings),
            sched: Mutex::new(SchedState::default()),
            ui: Mutex::new(UiState::default()),
        }
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    pub fn set_settings(&self, s: Settings) -> Result<(), String> {
        db::settings::save(&self.db.lock(), &s).map_err(|e| e.to_string())?;
        *lock(&self.settings) = s;
        Ok(())
    }

    /// Changes settings in place and saves them.
    pub fn update_settings(&self, f: impl FnOnce(&mut Settings)) -> Result<Settings, String> {
        let mut s = self.settings();
        f(&mut s);
        self.set_settings(s.clone())?;
        Ok(s)
    }

    pub fn sched(&self) -> MutexGuard<'_, SchedState> {
        lock(&self.sched)
    }

    pub fn ui(&self) -> MutexGuard<'_, UiState> {
        lock(&self.ui)
    }
}

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

pub fn now_local() -> NaiveDateTime {
    Local::now().naive_local()
}

pub fn now_rfc3339() -> String {
    Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
}

/// Tells every window that tasks changed and refreshes the tray counter.
pub fn tasks_changed(app: &AppHandle) {
    let state = app.state::<AppState>();
    let count = db::tasks::count_today(&state.db.lock(), today()).unwrap_or(0);
    let _ = app.emit("tasks-changed", count);
    crate::tray::set_count(app, count);
}

pub fn settings_changed(app: &AppHandle, s: &Settings) {
    let _ = app.emit("settings-changed", s);
}
