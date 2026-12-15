//! Window actions, screen breaks and backups.

use crate::db;
use crate::models::{Backup, BreakInfo, BreakOutcome};
use crate::state::{now_rfc3339, tasks_changed, today, AppState};
use crate::windows::{self, BREAK_PREFIX};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, WebviewWindow};

type Result<T> = std::result::Result<T, String>;

/// The panel asks for the height its content needs; Rust caps it to the screen.
#[tauri::command]
pub fn panel_fit(app: AppHandle, height: f64) {
    windows::panel::fit(&app, height);
}

/// Edge drag of the panel: new width in logical pixels.
#[tauri::command]
pub fn panel_resize(app: AppHandle, width: f64, from_left: bool, done: bool) {
    windows::panel::resize(&app, width, from_left);
    if done {
        windows::panel::resize_done(&app);
    }
}

#[tauri::command]
pub fn panel_toggle(app: AppHandle) {
    windows::panel::toggle(&app);
}

#[tauri::command]
pub fn panel_show(app: AppHandle) {
    windows::panel::show(&app);
}

#[tauri::command]
pub fn panel_hide(app: AppHandle) {
    windows::panel::hide(&app);
}

#[tauri::command]
pub fn bubble_set_visible(app: AppHandle, visible: bool) {
    windows::bubble::set_visible(&app, visible);
}

#[tauri::command]
pub fn settings_open(app: AppHandle) {
    windows::settings::open(&app);
}

#[tauri::command]
pub fn app_quit(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn break_start(app: AppHandle) {
    windows::breaks::start(&app);
}

#[tauri::command]
pub fn break_info(window: WebviewWindow, state: State<AppState>) -> BreakInfo {
    let s = state.settings();
    let current = state.sched().break_id;
    let mut history = db::breaks::on_day(&state.db.lock(), today()).unwrap_or_default();
    history.retain(|b| Some(b.id) != current);
    let skipped_streak = db::breaks::skipped_streak(&history);
    BreakInfo {
        history,
        skipped_streak,
        duration_secs: s.break_duration_min as u64 * 60,
        snooze_min: s.break_snooze_min,
        sound: s.break_sound_on(),
        primary: window.label() == format!("{BREAK_PREFIX}0"),
    }
}

#[tauri::command]
pub fn break_end(app: AppHandle, outcome: BreakOutcome) {
    windows::breaks::end(&app, outcome);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: String,
    data_dir: String,
    today: String,
}

#[tauri::command]
pub fn app_info(app: AppHandle) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        data_dir: app
            .path()
            .app_data_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        today: db::tasks::day(today()),
    }
}

/// Writes a JSON backup into the Downloads folder and returns its path.
#[tauri::command]
pub fn data_export(app: AppHandle, state: State<AppState>) -> Result<String> {
    let backup = Backup {
        app: "magic-todo".into(),
        version: 1,
        exported_at: now_rfc3339(),
        settings: state.settings(),
        tasks: db::tasks::all(&state.db.lock())?,
    };
    let dir = app
        .path()
        .download_dir()
        .or_else(|_| app.path().home_dir())
        .map_err(|e| e.to_string())?;
    let path = dir.join(format!(
        "magic-todo-backup-{}.json",
        db::tasks::day(today())
    ));
    let json = serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

/// Replaces all tasks and settings with the content of a backup file.
#[tauri::command]
pub fn data_import(app: AppHandle, state: State<AppState>, json: String) -> Result<usize> {
    const MAX_BYTES: usize = 50 * 1024 * 1024;
    const MAX_TASKS: usize = 200_000;
    if json.len() > MAX_BYTES {
        return Err("backup file too large".into());
    }
    let mut backup: Backup =
        serde_json::from_str(&json).map_err(|e| format!("invalid backup: {e}"))?;
    // "bulle" was the app's first name: its backups still import.
    if backup.app != "magic-todo" && backup.app != "bulle" {
        return Err("not a Magic To-Do backup".into());
    }
    if backup.tasks.len() > MAX_TASKS {
        return Err("too many tasks in this backup".into());
    }
    // Someone importing a backup has already been welcomed.
    backup.settings.onboarded = true;
    db::tasks::replace_all(&mut state.db.lock(), &backup.tasks)?;
    crate::commands::settings::apply(&app, backup.settings)?;
    tasks_changed(&app);
    Ok(backup.tasks.len())
}
