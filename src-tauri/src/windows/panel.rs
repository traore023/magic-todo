//! The task panel that opens next to the bubble.

use crate::state::AppState;
use crate::windows::{bubble, monitor_at, BUBBLE, PANEL};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};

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
