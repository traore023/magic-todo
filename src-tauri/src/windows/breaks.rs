//! Screen breaks: a dark full-screen window on every monitor.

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
    app.state::<AppState>().sched().break_started = Some(now_local());

    let mut monitors = app.available_monitors().unwrap_or_default();
    // The primary screen goes first: it gets the buttons.
    if let Ok(Some(primary)) = app.primary_monitor() {
        monitors.sort_by_key(|m| (m.name() != primary.name()) as u8);
    }
    for (i, m) in monitors.iter().enumerate() {
        let label = format!("{BREAK_PREFIX}{i}");
        let built = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("break.html".into()))
            .title("Bulle")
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
                let p = m.position();
                let s = m.size();
                let _ = win.set_position(PhysicalPosition::new(p.x, p.y));
                let _ = win.set_size(PhysicalSize::new(s.width, s.height));
                let _ = win.show();
                if i == 0 {
                    let _ = win.set_focus();
                }
            }
            Err(e) => log::error!("cannot open break window: {e}"),
        }
    }
}

/// Ends the break. `snooze` postpones it by the snooze delay, otherwise the
/// next one is a full interval away.
pub fn end(app: &AppHandle, snooze: bool) {
    for (label, win) in app.webview_windows() {
        if label.starts_with(BREAK_PREFIX) {
            let _ = win.destroy();
        }
    }
    let state = app.state::<AppState>();
    let s = state.settings();
    let mut sched = state.sched();
    sched.break_started = None;
    let delay = if snooze {
        s.break_snooze_min
    } else {
        s.break_interval_min
    };
    sched.next_break = Some(now_local() + minutes(delay));
}
