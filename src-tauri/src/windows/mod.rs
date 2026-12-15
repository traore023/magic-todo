//! One window per role: bubble, panel, settings and break screens.

pub mod breaks;
pub mod bubble;
pub mod panel;
pub mod settings;

use tauri::{AppHandle, Monitor};

pub const BUBBLE: &str = "bubble";
pub const PANEL: &str = "panel";
pub const SETTINGS: &str = "settings";
pub const BREAK_PREFIX: &str = "break-";

/// The monitor containing a physical point, if any.
pub fn monitor_at(app: &AppHandle, x: i32, y: i32) -> Option<Monitor> {
    app.available_monitors().ok()?.into_iter().find(|m| {
        let p = m.position();
        let s = m.size();
        x >= p.x && y >= p.y && x < p.x + s.width as i32 && y < p.y + s.height as i32
    })
}
