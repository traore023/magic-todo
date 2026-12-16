//! The settings window, created on first use, then hidden rather than
//! destroyed when closed so it reopens at once.

use crate::i18n::{self, t};
use crate::state::AppState;
use crate::windows::BUBBLE;
use crate::windows::SETTINGS;
use std::time::Duration;
use tauri::window::Color;
use tauri::{AppHandle, Manager, Theme, WebviewUrl, WebviewWindowBuilder};

pub fn open(app: &AppHandle) {
    crate::windows::panel::hide(app);
    if let Some(win) = app.get_webview_window(SETTINGS) {
        #[cfg(target_os = "macos")]
        let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }
    let settings = app.state::<AppState>().settings();
    let lang = i18n::lang(&settings);
    let theme = effective_theme(app, &settings.theme);
    // Paint the window in the page's own background colour and only show it
    // once the page has drawn itself: no white flash on a dark screen.
    let background = match theme {
        Theme::Dark => Color(0x18, 0x17, 0x1f, 0xff),
        _ => Color(0xff, 0xff, 0xff, 0xff),
    };

    // While settings are open, Magic To-Do behaves like a normal app (Dock, ⌘-Tab).
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);

    let built = WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App("settings.html".into()))
        .title(t(lang, "settings_title"))
        .inner_size(780.0, 620.0)
        // Narrower than 740, the longest labels (German, Spanish) no longer fit.
        .min_inner_size(740.0, 480.0)
        .center()
        .theme(Some(theme))
        .background_color(background)
        .visible(false)
        .focused(true)
        .build();
    match built {
        // The page shows the window when it's ready; this is only a safety net.
        Ok(win) => {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(800));
                if !win.is_visible().unwrap_or(true) {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            });
        }
        Err(e) => log::error!("cannot open settings: {e}"),
    }
}

/// The theme the windows actually use: the user's choice, or the system's.
fn effective_theme(app: &AppHandle, pref: &str) -> Theme {
    match pref {
        "dark" => Theme::Dark,
        "light" => Theme::Light,
        _ => app
            .get_webview_window(BUBBLE)
            .and_then(|w| w.theme().ok())
            .unwrap_or(Theme::Light),
    }
}

/// Back to a discreet accessory app once settings are closed.
pub fn on_closed(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}
