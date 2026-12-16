//! Magic To-Do — a floating bubble that keeps today's tasks in sight.
//!
//! Layout of the Rust side:
//! - `db`        SQLite schema, migrations and queries
//! - `commands`  functions the UI calls through `invoke`
//! - `scheduler` day change, reminders and screen breaks
//! - `windows`   bubble, panel, settings and break windows
//! - `tray`, `shortcut`, `i18n` small platform helpers

mod commands;
mod db;
mod i18n;
mod models;
mod scheduler;
mod shortcut;
mod state;
mod tray;
mod windows;

use state::AppState;
use tauri::{LogicalSize, Manager, RunEvent, Size, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

pub fn run() {
    tauri::Builder::default()
        // Must come first: a second launch just shows the running instance.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::bubble::set_visible(app, true);
            windows::panel::show(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(shortcut::plugin())
        .setup(|app| {
            let handle = app.handle().clone();

            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db_path = dir.join(DB_FILE);
            migrate_from_bulle(&dir, &db_path);
            let db = db::Db::open(&db_path)?;
            app.manage(AppState::new(db));
            let settings = app.state::<AppState>().settings();

            tray::init(&handle)?;
            if let Err(e) = shortcut::register(&handle, &settings.shortcut) {
                log::warn!("{e}");
            }
            let autolaunch = handle.autolaunch();
            if settings.autostart != autolaunch.is_enabled().unwrap_or(false) {
                let _ = if settings.autostart {
                    autolaunch.enable()
                } else {
                    autolaunch.disable()
                };
            }

            windows::bubble::apply(&handle);
            scheduler::carry_over_now(&handle);
            state::tasks_changed(&handle);
            // First launch: greet the user and walk them through the settings.
            if !settings.onboarded {
                windows::settings::open(&handle);
            }
            scheduler::start(handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            let app = window.app_handle();
            match (window.label(), event) {
                (windows::BUBBLE, WindowEvent::Moved(pos)) => windows::bubble::on_moved(app, *pos),
                (windows::BUBBLE, WindowEvent::ScaleFactorChanged { .. }) => {
                    let size = app.state::<AppState>().settings().bubble_size;
                    let side = windows::bubble::window_side(size);
                    let _ = window.set_size(Size::Logical(LogicalSize::new(side, side)));
                }
                (windows::PANEL, WindowEvent::Focused(false)) => windows::panel::on_blur(app),
                (windows::BUBBLE | windows::PANEL, WindowEvent::CloseRequested { api, .. }) => {
                    // Alt+F4 and friends only hide these windows.
                    api.prevent_close();
                    let _ = window.hide();
                }
                (windows::SETTINGS, WindowEvent::CloseRequested { api, .. }) => {
                    // Kept alive but hidden: the next opening is instant.
                    api.prevent_close();
                    let _ = window.hide();
                    windows::settings::on_closed(app);
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::tasks::tasks_today,
            commands::tasks::tasks_done_today,
            commands::tasks::tasks_count,
            commands::tasks::tasks_upcoming,
            commands::tasks::tasks_overdue,
            commands::tasks::tasks_history,
            commands::tasks::task_add,
            commands::tasks::task_rename,
            commands::tasks::task_set_priority,
            commands::tasks::task_set_time,
            commands::tasks::task_reschedule,
            commands::tasks::task_complete,
            commands::tasks::task_reopen,
            commands::tasks::task_redo,
            commands::tasks::task_delete,
            commands::tasks::tasks_reorder,
            commands::settings::settings_get,
            commands::settings::settings_save,
            commands::app::panel_toggle,
            commands::app::panel_show,
            commands::app::panel_fit,
            commands::app::panel_resize,
            commands::app::panel_hide,
            commands::app::bubble_set_visible,
            commands::app::settings_open,
            commands::app::app_quit,
            commands::app::app_info,
            commands::app::break_start,
            commands::app::break_info,
            commands::app::break_end,
            commands::app::data_export,
            commands::app::data_import,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Magic To-Do")
        .run(|_app, event| {
            // Magic To-Do lives in the background: closing windows must not quit it.
            // Only an explicit exit (tray menu, Quit command) carries a code.
            if let RunEvent::ExitRequested {
                api, code: None, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}

const DB_FILE: &str = "magic-todo.db";

/// The app used to be called "Bulle", with its data in another folder.
/// Bring that database over once, so nobody loses their tasks.
fn migrate_from_bulle(dir: &std::path::Path, db_path: &std::path::Path) {
    if db_path.exists() {
        return;
    }
    let Some(old_dir) = dir.parent().map(|p| p.join("io.github.bulle.app")) else {
        return;
    };
    for ext in ["", "-wal", "-shm"] {
        let from = old_dir.join(format!("bulle.db{ext}"));
        if from.exists() {
            let to = dir.join(format!("{DB_FILE}{ext}"));
            if let Err(e) = std::fs::copy(&from, &to) {
                log::warn!("cannot copy {}: {e}", from.display());
            }
        }
    }
}
