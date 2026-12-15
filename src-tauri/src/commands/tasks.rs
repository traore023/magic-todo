//! Task commands called from the UI. Every change notifies all windows.

use crate::db::tasks::{self, parse_day};
use crate::models::Task;
use crate::state::{now_rfc3339, tasks_changed, today, AppState};
use tauri::{AppHandle, State};

type Result<T> = std::result::Result<T, String>;

#[tauri::command]
pub fn tasks_today(state: State<AppState>) -> Result<Vec<Task>> {
    tasks::today(&state.db.lock(), today())
}

#[tauri::command]
pub fn tasks_done_today(state: State<AppState>) -> Result<Vec<Task>> {
    tasks::done_on(&state.db.lock(), today())
}

#[tauri::command]
pub fn tasks_count(state: State<AppState>) -> Result<i64> {
    tasks::count_today(&state.db.lock(), today())
}

#[tauri::command]
pub fn tasks_upcoming(state: State<AppState>) -> Result<Vec<Task>> {
    tasks::upcoming(&state.db.lock(), today())
}

#[tauri::command]
pub fn tasks_overdue(state: State<AppState>) -> Result<Vec<Task>> {
    tasks::overdue(&state.db.lock(), today())
}

#[tauri::command]
pub fn tasks_history(state: State<AppState>, search: String) -> Result<Vec<Task>> {
    tasks::history(&state.db.lock(), &search, 500)
}

#[tauri::command]
pub fn task_add(
    app: AppHandle,
    state: State<AppState>,
    title: String,
    due_date: Option<String>,
    priority: Option<i64>,
    due_time: Option<String>,
) -> Result<Task> {
    let due = match due_date {
        Some(d) => parse_day(&d)?,
        None => today(),
    };
    let task = tasks::add_full(
        &state.db.lock(),
        &title,
        due,
        due_time.as_deref(),
        priority.unwrap_or(0),
        &now_rfc3339(),
    )?;
    tasks_changed(&app);
    Ok(task)
}

#[tauri::command]
pub fn task_rename(app: AppHandle, state: State<AppState>, id: i64, title: String) -> Result<Task> {
    let task = tasks::rename(&state.db.lock(), id, &title)?;
    tasks_changed(&app);
    Ok(task)
}

#[tauri::command]
pub fn task_set_time(
    app: AppHandle,
    state: State<AppState>,
    id: i64,
    due_time: Option<String>,
) -> Result<Task> {
    let task = tasks::set_time(&state.db.lock(), id, due_time.as_deref())?;
    tasks_changed(&app);
    Ok(task)
}

#[tauri::command]
pub fn task_set_priority(
    app: AppHandle,
    state: State<AppState>,
    id: i64,
    priority: i64,
) -> Result<Task> {
    let task = tasks::set_priority(&state.db.lock(), id, priority)?;
    tasks_changed(&app);
    Ok(task)
}

#[tauri::command]
pub fn task_reschedule(
    app: AppHandle,
    state: State<AppState>,
    id: i64,
    due_date: String,
) -> Result<Task> {
    let task = tasks::reschedule(&state.db.lock(), id, parse_day(&due_date)?)?;
    tasks_changed(&app);
    Ok(task)
}

#[tauri::command]
pub fn task_complete(app: AppHandle, state: State<AppState>, id: i64) -> Result<()> {
    tasks::complete(&state.db.lock(), id, &now_rfc3339())?;
    tasks_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn task_reopen(app: AppHandle, state: State<AppState>, id: i64) -> Result<()> {
    tasks::reopen(&state.db.lock(), id)?;
    tasks_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn task_redo(app: AppHandle, state: State<AppState>, id: i64) -> Result<Task> {
    let task = tasks::redo(&state.db.lock(), id, today(), &now_rfc3339())?;
    tasks_changed(&app);
    Ok(task)
}

#[tauri::command]
pub fn task_delete(app: AppHandle, state: State<AppState>, id: i64) -> Result<()> {
    tasks::delete(&state.db.lock(), id)?;
    tasks_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn tasks_reorder(app: AppHandle, state: State<AppState>, ids: Vec<i64>) -> Result<()> {
    tasks::reorder(&mut state.db.lock(), &ids)?;
    tasks_changed(&app);
    Ok(())
}
