//! Screen breaks: a dark full-screen window on every monitor.
//!
//! A break is only a set of windows drawn on top of the others. It does not
//! lock the session, sleep the machine, pause, throttle or signal any process:
//! builds, downloads, AI agents and everything else keep running underneath.
//! Keep it that way.

use crate::db;
use crate::models::BreakOutcome;
use crate::scheduler::rules::minutes;
use crate::state::{now_local, AppState};
use crate::windows::BREAK_PREFIX;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

pub fn is_active(app: &AppHandle) -> bool {
    app.webview_windows()
        .keys()
        .any(|l| l.starts_with(BREAK_PREFIX))
}

pub fn start(app: &AppHandle) {
    if is_active(app) {
        return;
    }
    crate::windows::panel::hide(app);
    let state = app.state::<AppState>();
    let now = now_local();
    let id = db::breaks::start(&state.db.lock(), now)
        .map_err(|e| log::error!("cannot record break: {e}"))
        .ok();
    {
        let mut sched = state.sched();
        sched.break_started = Some(now);
        sched.break_id = id;
    }

    let mut monitors = app.available_monitors().unwrap_or_default();
    // The primary screen goes first: it gets the buttons.
    if let Ok(Some(primary)) = app.primary_monitor() {
        monitors.sort_by_key(|m| (m.name() != primary.name()) as u8);
    }
    // On macOS the screens come from AppKit itself, primary (menu bar) first.
    let count = screen_count().unwrap_or(monitors.len()).max(1);
    for i in 0..count {
        let label = format!("{BREAK_PREFIX}{i}");
        let built = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("break.html".into()))
            .title("Magic To-Do")
            .decorations(false)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible_on_all_workspaces(true)
            .focused(i == 0)
            .visible(false)
            .build();
        match built {
            Ok(win) => {
                if let Some(m) = monitors.get(i) {
                    let p = m.position();
                    let s = m.size();
                    let _ = win.set_position(PhysicalPosition::new(p.x, p.y));
                    let _ = win.set_size(PhysicalSize::new(s.width, s.height));
                }
                cover_screen(&win, i);
                let _ = win.show();
                if i == 0 {
                    let _ = win.set_focus();
                }
            }
            Err(e) => log::error!("cannot open break window: {e}"),
        }
    }
}

/// Number of screens as AppKit sees them (None off the main thread).
#[cfg(target_os = "macos")]
fn screen_count() -> Option<usize> {
    let mtm = objc2::MainThreadMarker::new()?;
    Some(objc2_app_kit::NSScreen::screens(mtm).count())
}

#[cfg(not(target_os = "macos"))]
fn screen_count() -> Option<usize> {
    None
}

/// On macOS an "always on top" window still sits under the menu bar and the
/// Dock. The screen-saver level puts the break above both, and the frame is
/// set to the whole screen `index` in AppKit's own coordinates. This is what
/// puts each window on its own screen: a physical position from Tauri is
/// converted with the scale of the screen the window starts on, so with a
/// Retina screen next to a non-Retina one every window used to land on the
/// main screen. Nothing else changes: other apps keep running and the Dock
/// comes back with the window.
#[cfg(target_os = "macos")]
fn cover_screen(win: &tauri::WebviewWindow, index: usize) {
    use objc2_app_kit::{NSScreen, NSScreenSaverWindowLevel, NSWindow};
    let Some(mtm) = objc2::MainThreadMarker::new() else {
        return;
    };
    if let Ok(ptr) = win.ns_window() {
        // SAFETY: Tauri gives us the live NSWindow of this webview window, and
        // we just checked that we are on the main thread.
        let ns: &NSWindow = unsafe { &*(ptr as *const NSWindow) };
        ns.setLevel(NSScreenSaverWindowLevel);
        let screens = NSScreen::screens(mtm);
        let screen = if index < screens.count() {
            Some(screens.objectAtIndex(index))
        } else {
            ns.screen()
        };
        if let Some(screen) = screen {
            ns.setFrame_display(screen.frame(), true);
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn cover_screen(_win: &tauri::WebviewWindow, _index: usize) {}

/// Ends the break and records how. A snooze brings it back after the snooze
/// delay, otherwise the next one is a full interval away.
pub fn end(app: &AppHandle, outcome: BreakOutcome) {
    for (label, win) in app.webview_windows() {
        if label.starts_with(BREAK_PREFIX) {
            let _ = win.destroy();
        }
    }
    let state = app.state::<AppState>();
    let s = state.settings();
    let now = now_local();
    let id = {
        let mut sched = state.sched();
        sched.break_started = None;
        let delay = if outcome == BreakOutcome::Snoozed {
            s.break_snooze_min
        } else {
            s.break_interval_min
        };
        sched.next_break = Some(now + minutes(delay));
        sched.break_id.take()
    };
    if let Some(id) = id {
        if let Err(e) = db::breaks::finish(&state.db.lock(), id, now, outcome) {
            log::error!("cannot record break end: {e}");
        }
    }
}
