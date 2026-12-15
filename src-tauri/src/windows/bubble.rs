//! The floating bubble: always on top, draggable, snaps to the screen edge
//! and remembers where it was left.

use crate::state::{self, AppState};
use crate::windows::{monitor_at, BUBBLE};
use std::time::{Duration, Instant};
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, Size, WebviewWindow};

/// Transparent room around the circle for the badge and the hover zoom.
pub fn padding(size: u32) -> u32 {
    ((size as f64) * 0.22).round().max(10.0) as u32
}

/// Logical side of the (square) bubble window for a given circle size.
pub fn window_side(size: u32) -> f64 {
    (size + 2 * padding(size)) as f64
}

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(BUBBLE)
}

/// Applies size, position and visibility from the settings.
pub fn apply(app: &AppHandle) {
    let Some(win) = window(app) else { return };
    let s = app.state::<AppState>().settings();
    let side = window_side(s.bubble_size);
    let _ = win.set_size(Size::Logical(LogicalSize::new(side, side)));

    let saved = match (s.bubble_x, s.bubble_y) {
        (Some(x), Some(y)) => Some(PhysicalPosition::new(x, y)),
        _ => None,
    };
    let pos = saved
        .filter(|p| monitor_at(app, p.x + 10, p.y + 10).is_some())
        .unwrap_or_else(|| default_position(app, &win, &s.bubble_side));
    set_position(app, &win, pos);

    if s.bubble_visible {
        let _ = win.show();
    } else {
        let _ = win.hide();
    }
}

fn default_position(app: &AppHandle, win: &WebviewWindow, side: &str) -> PhysicalPosition<i32> {
    let monitor = app
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| win.current_monitor().ok().flatten());
    let Some(m) = monitor else {
        return PhysicalPosition::new(100, 100);
    };
    let area = m.work_area();
    let (w, h) = win
        .outer_size()
        .map(|s| (s.width as i32, s.height as i32))
        .unwrap_or((80, 80));
    let margin = (12.0 * m.scale_factor()) as i32;
    let x = if side == "left" {
        area.position.x + margin
    } else {
        area.position.x + area.size.width as i32 - w - margin
    };
    // Bottom corner of the chosen side, out of the way of most content.
    let y = area.position.y + area.size.height as i32 - h - margin;
    PhysicalPosition::new(x, y)
}

fn set_position(app: &AppHandle, win: &WebviewWindow, pos: PhysicalPosition<i32>) {
    app.state::<AppState>().ui().bubble_set_pos = Some(pos);
    let _ = win.set_position(pos);
}

pub fn set_visible(app: &AppHandle, visible: bool) {
    let state = app.state::<AppState>();
    if let Ok(s) = state.update_settings(|s| s.bubble_visible = visible) {
        state::settings_changed(app, &s);
    }
    if let Some(win) = window(app) {
        let _ = if visible { win.show() } else { win.hide() };
    }
    if !visible {
        crate::windows::panel::hide(app);
    }
    crate::tray::refresh(app);
}

/// Called on every move event of the bubble window. A drag produces a burst
/// of events: we wait until they stop, then snap and save. A single watcher
/// thread runs per drag, however many events arrive.
pub fn on_moved(app: &AppHandle, pos: PhysicalPosition<i32>) {
    const SETTLE: Duration = Duration::from_millis(350);
    let state = app.state::<AppState>();
    let start_watcher = {
        let mut ui = state.ui();
        if ui.bubble_set_pos == Some(pos) {
            return; // echo of our own set_position
        }
        ui.bubble_set_pos = None;
        let idle = ui.move_settles_at.is_none();
        ui.move_settles_at = Some(Instant::now() + SETTLE);
        idle
    };
    crate::windows::panel::hide(app);
    if !start_watcher {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || loop {
        let deadline = app.state::<AppState>().ui().move_settles_at;
        let Some(deadline) = deadline else { return };
        let now = Instant::now();
        if now < deadline {
            std::thread::sleep(deadline - now);
            continue;
        }
        app.state::<AppState>().ui().move_settles_at = None;
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || finish_move(&handle));
        return;
    });
}

fn finish_move(app: &AppHandle) {
    let Some(win) = window(app) else { return };
    let Ok(mut pos) = win.outer_position() else {
        return;
    };
    let state = app.state::<AppState>();
    let s = state.settings();
    let size = win
        .outer_size()
        .map(|s| (s.width as i32, s.height as i32))
        .unwrap_or((80, 80));

    if let Some(m) = monitor_at(app, pos.x + size.0 / 2, pos.y + size.1 / 2) {
        let area = m.work_area();
        let (ax, ay) = (area.position.x, area.position.y);
        let (aw, ah) = (area.size.width as i32, area.size.height as i32);
        let margin = (12.0 * m.scale_factor()) as i32;
        if s.bubble_snap {
            let center = pos.x + size.0 / 2;
            pos.x = if center < ax + aw / 2 {
                ax + margin
            } else {
                ax + aw - size.0 - margin
            };
        }
        // Keep the bubble fully reachable.
        pos.x = pos.x.clamp(ax, (ax + aw - size.0).max(ax));
        pos.y = pos.y.clamp(ay, (ay + ah - size.1).max(ay));
        set_position(app, &win, pos);
    }

    let _ = state.update_settings(|s| {
        s.bubble_x = Some(pos.x);
        s.bubble_y = Some(pos.y);
    });
}
