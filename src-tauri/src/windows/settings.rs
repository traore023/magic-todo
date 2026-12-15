//! The settings window, created on demand.

use crate::i18n::{self, t};
use crate::state::AppState;
use crate::windows::SETTINGS;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub fn open(app: &AppHandle) {
    crate::windows::panel::hide(app);
    if let Some(win) = app.get_webview_window(SETTINGS) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }
    let lang = i18n::lang(&app.state::<AppState>().settings());

    // While settings are open, Magic To-Do behaves like a normal app (Dock, ⌘-Tab).
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);

    let built = WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App("settings.html".into()))
        .title(t(lang, "settings_title"))
        .inner_size(780.0, 620.0)
        .min_inner_size(640.0, 480.0)
        .center()
        .focused(true)
        .build();
    if let Err(e) = built {
        log::error!("cannot open settings: {e}");
    }
}

/// Back to a discreet accessory app once settings are closed.
pub fn on_closed(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}
