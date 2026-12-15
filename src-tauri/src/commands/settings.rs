//! Reading and saving settings, and applying their side effects.

use crate::models::Settings;
use crate::state::{settings_changed, tasks_changed, AppState};
use crate::{scheduler, shortcut, tray, windows};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

#[tauri::command]
pub fn settings_get(state: State<AppState>) -> Settings {
    state.settings()
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    /// What was stored (values clamped, position kept).
    pub settings: Settings,
    /// A non-fatal problem to show, e.g. a shortcut already in use.
    pub warning: Option<String>,
}

/// Saves settings and applies whatever changed.
#[tauri::command]
pub fn settings_save(app: AppHandle, settings: Settings) -> Result<SaveResult, String> {
    apply(&app, settings)
}

pub fn apply(app: &AppHandle, new: Settings) -> Result<SaveResult, String> {
    let state = app.state::<AppState>();
    let old = state.settings();
    let mut new = new.sanitized();

    // The bubble position is owned by the drag logic, unless the user picked
    // another default side: then we move it there.
    if new.bubble_side != old.bubble_side {
        new.bubble_x = None;
        new.bubble_y = None;
    } else {
        new.bubble_x = old.bubble_x;
        new.bubble_y = old.bubble_y;
    }

    let mut warning = None;
    if new.shortcut != old.shortcut {
        if let Err(e) = shortcut::register(app, &new.shortcut) {
            warning = Some(e);
            new.shortcut = old.shortcut.clone();
            let _ = shortcut::register(app, &old.shortcut);
        }
    }

    state.set_settings(new.clone())?;

    if new.bubble_size != old.bubble_size
        || new.bubble_side != old.bubble_side
        || new.bubble_visible != old.bubble_visible
    {
        windows::bubble::apply(app);
        if !new.bubble_visible {
            windows::panel::hide(app);
        }
    }
    if new.panel_width != old.panel_width {
        windows::panel::apply_width(app);
    }
    if new.autostart != old.autostart {
        let launcher = app.autolaunch();
        let _ = if new.autostart {
            launcher.enable()
        } else {
            launcher.disable()
        };
    }
    if new.reminder_interval_min != old.reminder_interval_min
        || new.break_interval_min != old.break_interval_min
        || new.reminders_enabled != old.reminders_enabled
        || new.breaks_enabled != old.breaks_enabled
    {
        scheduler::reset(app);
    }
    if new.carry_over && !old.carry_over && scheduler::carry_over_now(app) {
        tasks_changed(app);
    }
    if new.language != old.language || new.bubble_visible != old.bubble_visible {
        tray::refresh(app);
        tasks_changed(app);
    }

    settings_changed(app, &new);
    Ok(SaveResult {
        settings: new,
        warning,
    })
}
