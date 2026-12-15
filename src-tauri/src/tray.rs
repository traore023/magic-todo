//! System tray (menu bar on macOS): the way back when the bubble is hidden.

use crate::i18n::{self, t};
use crate::state::AppState;
use crate::windows;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

const TRAY_ID: &str = "magic-todo-tray";

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let lang = i18n::lang(&settings);
    let toggle = if settings.bubble_visible {
        "hide_bubble"
    } else {
        "show_bubble"
    };
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open_tasks", t(lang, "open_tasks"), true, None::<&str>)?,
            &MenuItem::with_id(app, "toggle_bubble", t(lang, toggle), true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "break_now", t(lang, "break_now"), true, None::<&str>)?,
            &MenuItem::with_id(app, "settings", t(lang, "settings"), true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", t(lang, "quit"), true, None::<&str>)?,
        ],
    )
}

pub fn init(app: &AppHandle) -> tauri::Result<()> {
    // macOS: monochrome template that follows the menu bar colour.
    // Windows / Linux: the coloured app icon, readable on any taskbar.
    #[cfg(target_os = "macos")]
    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?);
    #[cfg(not(target_os = "macos"))]
    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?);
    builder
        .tooltip("Magic To-Do")
        .menu(&build_menu(app)?)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open_tasks" => windows::panel::show(app),
            "toggle_bubble" => {
                let visible = app.state::<AppState>().settings().bubble_visible;
                windows::bubble::set_visible(app, !visible);
            }
            "break_now" => windows::breaks::start(app),
            "settings" => windows::settings::open(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

/// Rebuilds the menu (language or bubble visibility changed).
pub fn refresh(app: &AppHandle) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY_ID), build_menu(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

/// Shows today's count next to the tray icon (macOS) and in its tooltip.
pub fn set_count(app: &AppHandle, count: i64) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let lang = i18n::lang(&app.state::<AppState>().settings());
    let _ = tray.set_tooltip(Some(i18n::tray_tooltip(lang, count)));
    #[cfg(target_os = "macos")]
    {
        let title = if count > 0 {
            count.to_string()
        } else {
            String::new()
        };
        let _ = tray.set_title(Some(title));
    }
}
