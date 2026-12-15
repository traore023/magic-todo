//! The task panel that opens next to the bubble.

use crate::models::{PANEL_MAX_WIDTH, PANEL_MIN_WIDTH};
use crate::state::{self, AppState};
use crate::windows::{bubble, monitor_at, BUBBLE, PANEL};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, WebviewWindow};

/// The panel never covers more than this share of the screen height.
const MAX_HEIGHT_SHARE: f64 = 0.82;
/// Smallest height: room for the date picker, and views don't jump around.
const MIN_HEIGHT: f64 = 500.0;

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(PANEL)
}

pub fn is_visible(app: &AppHandle) -> bool {
    window(app)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false)
}

pub fn toggle(app: &AppHandle) {
    if is_visible(app) {
        hide(app);
        return;
    }
    // The click on the bubble may itself have hidden the panel (focus loss).
    let recently_hidden = app
        .state::<AppState>()
        .ui()
        .panel_auto_hidden_at
        .is_some_and(|t| t.elapsed() < Duration::from_millis(400));
    if !recently_hidden {
        show(app);
    }
}

/// Opens the panel where the bubble is. The bubble steps aside while the
/// panel is open, and comes back when it closes.
pub fn show(app: &AppHandle) {
    let Some(win) = window(app) else { return };
    size_to_settings(app, &win);
    place(app, &win);
    let _ = win.show();
    let _ = win.set_focus();
    if let Some(b) = app.get_webview_window(BUBBLE) {
        let _ = b.hide();
    }
    let _ = app.emit_to(PANEL, "panel-shown", ());
}

pub fn hide(app: &AppHandle) {
    if let Some(win) = window(app) {
        remember_width(app, &win);
        let _ = win.hide();
    }
    if app.state::<AppState>().settings().bubble_visible {
        if let Some(b) = app.get_webview_window(BUBBLE) {
            let _ = b.show();
        }
    }
}

/// Hide on focus loss, if the user wants it.
pub fn on_blur(app: &AppHandle) {
    if !is_visible(app) || !app.state::<AppState>().settings().panel_hide_on_blur {
        return;
    }
    app.state::<AppState>().ui().panel_auto_hidden_at = Some(Instant::now());
    hide(app);
}

/// Puts the panel beside the bubble, on the side with room, inside the screen.
fn place(app: &AppHandle, panel: &WebviewWindow) {
    let Some(b) = app.get_webview_window(BUBBLE) else {
        return;
    };
    let bubble_visible = b.is_visible().unwrap_or(false);
    let (Ok(bpos), Ok(bsize), Ok(psize)) = (b.outer_position(), b.outer_size(), panel.outer_size())
    else {
        return;
    };
    let (bw, bh) = (bsize.width as i32, bsize.height as i32);
    let (pw, ph) = (psize.width as i32, psize.height as i32);

    let monitor = monitor_at(app, bpos.x + bw / 2, bpos.y + bh / 2)
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(m) = monitor else { return };
    let area = m.work_area();
    let (ax, ay) = (area.position.x, area.position.y);
    let (aw, ah) = (area.size.width as i32, area.size.height as i32);

    if !bubble_visible {
        // Bubble hidden (opened from the tray or the shortcut): center it.
        let _ = panel.set_position(PhysicalPosition::new(
            ax + (aw - pw) / 2,
            ay + (ah - ph) / 3,
        ));
        return;
    }

    let scale = m.scale_factor();
    let pad =
        (bubble::padding(app.state::<AppState>().settings().bubble_size) as f64 * scale) as i32;
    // The panel takes the bubble's place: its outer edge lines up with the
    // bubble's and it opens towards the middle of the screen.
    let bubble_on_right = bpos.x + bw / 2 > ax + aw / 2;
    let x = if bubble_on_right {
        bpos.x + bw - pad / 2 - pw
    } else {
        bpos.x + pad / 2
    };
    let y = bpos.y - (24.0 * scale) as i32;
    let x = x.clamp(ax, (ax + aw - pw).max(ax));
    let y = y.clamp(ay, (ay + ah - ph).max(ay));
    let _ = panel.set_position(PhysicalPosition::new(x, y));
}

/// Largest height allowed on the panel's current screen, in logical pixels.
fn max_height(app: &AppHandle, win: &WebviewWindow) -> f64 {
    let monitor = win
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());
    match monitor {
        Some(m) => m.work_area().size.height as f64 / m.scale_factor() * MAX_HEIGHT_SHARE,
        None => 700.0,
    }
}

/// Applies the saved width and the size limits. The user can widen the
/// panel by dragging its edges; the height follows the content.
fn size_to_settings(app: &AppHandle, win: &WebviewWindow) {
    let width = app.state::<AppState>().settings().panel_width as f64;
    let max_h = max_height(app, win);
    let scale = win.scale_factor().unwrap_or(1.0);
    let height = win
        .inner_size()
        .map(|s| s.height as f64 / scale)
        .unwrap_or(560.0)
        .clamp(MIN_HEIGHT.min(max_h), max_h);
    lock_height(win, height);
    let _ = win.set_size(Size::Logical(LogicalSize::new(width, height)));
}

/// The height follows the content, so only the width can be dragged: the
/// top and bottom edges then show no resize cursor that would do nothing.
fn lock_height(win: &WebviewWindow, height: f64) {
    let _ = win.set_min_size(Some(Size::Logical(LogicalSize::new(
        PANEL_MIN_WIDTH as f64,
        height,
    ))));
    let _ = win.set_max_size(Some(Size::Logical(LogicalSize::new(
        PANEL_MAX_WIDTH as f64,
        height,
    ))));
}

/// Settings changed the width: resize now if the panel is open.
pub fn apply_width(app: &AppHandle) {
    if let Some(win) = window(app) {
        size_to_settings(app, &win);
        if is_visible(app) {
            keep_inside(app, &win);
        }
    }
}

/// Live resize from the panel's own edge grips (macOS has no native drag
/// resize for borderless windows). With `from_left`, the right edge stays put.
pub fn resize(app: &AppHandle, width: f64, from_left: bool) {
    let Some(win) = window(app) else { return };
    let scale = win.scale_factor().unwrap_or(1.0);
    let (Ok(pos), Ok(size)) = (win.outer_position(), win.inner_size()) else {
        return;
    };
    let width = width
        .round()
        .clamp(PANEL_MIN_WIDTH as f64, PANEL_MAX_WIDTH as f64);
    let height = size.height as f64 / scale;
    let new_px = (width * scale).round() as i32;
    if new_px == size.width as i32 {
        return;
    }
    if from_left {
        let x = pos.x + size.width as i32 - new_px;
        let _ = win.set_position(PhysicalPosition::new(x, pos.y));
    }
    let _ = win.set_size(Size::Logical(LogicalSize::new(width, height)));
}

/// Called when an edge drag ends.
pub fn resize_done(app: &AppHandle) {
    if let Some(win) = window(app) {
        remember_width(app, &win);
    }
}

/// Saves the width the user dragged the panel to.
fn remember_width(app: &AppHandle, win: &WebviewWindow) {
    let scale = win.scale_factor().unwrap_or(1.0);
    let Ok(size) = win.inner_size() else { return };
    let width = (size.width as f64 / scale).round() as u32;
    let state = app.state::<AppState>();
    let mut s = state.settings();
    if width == s.panel_width || !(PANEL_MIN_WIDTH..=PANEL_MAX_WIDTH).contains(&width) {
        return;
    }
    s.panel_width = width;
    if state.set_settings(s.clone()).is_ok() {
        state::settings_changed(app, &s);
    }
}

/// Fits the height to the content, up to [`MAX_HEIGHT_SHARE`] of the screen.
/// Past that, the list scrolls.
pub fn fit(app: &AppHandle, content_height: f64) {
    let Some(win) = window(app) else { return };
    let scale = win.scale_factor().unwrap_or(1.0);
    let max_h = max_height(app, &win);
    let height = content_height.clamp(MIN_HEIGHT.min(max_h), max_h).round();
    let Ok(size) = win.inner_size() else { return };
    let current = size.height as f64 / scale;
    if (current - height).abs() < 1.0 {
        return;
    }
    let width = size.width as f64 / scale;
    lock_height(&win, height);
    let _ = win.set_size(Size::Logical(LogicalSize::new(width, height)));
    if is_visible(app) {
        keep_inside(app, &win);
    }
}

/// Moves the panel back inside the work area of its screen if it grew past it.
fn keep_inside(app: &AppHandle, win: &WebviewWindow) {
    let Some(m) = win
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten())
    else {
        return;
    };
    let (Ok(pos), Ok(size)) = (win.outer_position(), win.outer_size()) else {
        return;
    };
    let area = m.work_area();
    let (ax, ay) = (area.position.x, area.position.y);
    let (aw, ah) = (area.size.width as i32, area.size.height as i32);
    let x = pos.x.clamp(ax, (ax + aw - size.width as i32).max(ax));
    let y = pos.y.clamp(ay, (ay + ah - size.height as i32).max(ay));
    if x != pos.x || y != pos.y {
        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
}
