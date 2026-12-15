//! Global keyboard shortcut that opens the task panel from anywhere.

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                crate::windows::panel::toggle(app);
            }
        })
        .build()
}

/// Replaces the current shortcut. An empty string disables it.
pub fn register(app: &AppHandle, accelerator: &str) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let accelerator = accelerator.trim();
    if accelerator.is_empty() {
        return Ok(());
    }
    let shortcut: Shortcut = accelerator
        .parse()
        .map_err(|_| format!("invalid shortcut: {accelerator}"))?;
    gs.register(shortcut)
        .map_err(|e| format!("shortcut unavailable ({accelerator}): {e}"))
}
