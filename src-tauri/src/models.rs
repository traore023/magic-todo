//! Data types shared between the database, the scheduler and the UI.

use serde::{Deserialize, Serialize};

pub const PANEL_MIN_WIDTH: u32 = 320;
pub const PANEL_MAX_WIDTH: u32 = 720;

/// Shortest gaps the settings accept, in minutes: a break never comes before
/// a 25-minute focus session, a progress reminder never more than twice an hour.
pub const BREAK_INTERVAL_MIN: u32 = 25;
pub const REMINDER_INTERVAL_MIN: u32 = 30;

/// A task. `due_date` is a local calendar day (`YYYY-MM-DD`): a task only
/// shows up in the bubble on that day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub due_date: String,
    pub position: i64,
    /// RFC 3339 local time when the task was checked, `None` while open.
    pub done_at: Option<String>,
    pub created_at: String,
    /// How many times the task was carried over to the next day.
    pub carried: i64,
    /// 0 = none (default), 1 = low, 2 = medium, 3 = high.
    #[serde(default)]
    pub priority: i64,
    /// Optional time of day (`HH:MM`). A notification is sent at that time.
    #[serde(default)]
    pub due_time: Option<String>,
}

pub const PRIORITY_MAX: i64 = 3;

/// Every user preference. Unknown or missing fields fall back to their
/// defaults, so older settings keep loading after an upgrade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    // General
    pub language: String, // "system" | "en" | "fr" | "tr" | "de" | "es"
    pub theme: String,    // "system" | "light" | "dark"
    pub autostart: bool,
    pub shortcut: String,
    /// First name used in break messages, reminders and congratulations.
    pub user_name: String,

    // Bubble
    pub bubble_visible: bool,
    pub bubble_size: u32,
    pub bubble_idle_opacity: f64,
    pub bubble_snap: bool,
    pub bubble_side: String, // "left" | "right"
    pub bubble_x: Option<i32>,
    pub bubble_y: Option<i32>,
    pub panel_hide_on_blur: bool,
    /// Width of the task panel, in logical pixels.
    pub panel_width: u32,
    /// Also list the tasks already done today, under the open ones.
    pub panel_show_done: bool,
    /// Order of the task lists: "manual" (drag), "priority", "time" or "added".
    pub task_sort: String,
    /// The welcome tour was completed or skipped.
    pub onboarded: bool,

    // Tasks
    pub carry_over: bool,

    /// Master switch: when off, Magic To-Do makes no sound at all.
    pub sounds_enabled: bool,

    // Reminders
    pub reminders_enabled: bool,
    pub reminder_interval_min: u32,
    /// Reminder notifications play the system's notification sound.
    pub reminder_sound: bool,

    // Screen breaks
    pub breaks_enabled: bool,
    pub break_interval_min: u32,
    pub break_duration_min: u32,
    pub break_snooze_min: u32,
    /// Soft rising chime when the break screen appears.
    pub break_sound: bool,

    // Active hours, shared by reminders and breaks
    pub active_start: String, // "HH:MM"
    pub active_end: String,   // "HH:MM"
    /// ISO weekdays, 1 = Monday … 7 = Sunday.
    pub active_days: Vec<u8>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "system".into(),
            theme: "system".into(),
            autostart: false,
            shortcut: "CommandOrControl+Alt+B".into(),
            user_name: String::new(),
            bubble_visible: true,
            bubble_size: 52,
            bubble_idle_opacity: 0.9,
            bubble_snap: true,
            bubble_side: "right".into(),
            bubble_x: None,
            bubble_y: None,
            panel_hide_on_blur: true,
            panel_width: 380,
            panel_show_done: false,
            task_sort: "manual".into(),
            onboarded: false,
            carry_over: true,
            reminders_enabled: false,
            reminder_interval_min: 120,
            reminder_sound: true,
            sounds_enabled: true,
            breaks_enabled: false,
            break_interval_min: 120,
            break_duration_min: 5,
            break_snooze_min: 5,
            break_sound: true,
            active_start: "09:00".into(),
            active_end: "19:00".into(),
            active_days: vec![1, 2, 3, 4, 5],
        }
    }
}

impl Settings {
    pub fn reminder_sound_on(&self) -> bool {
        self.sounds_enabled && self.reminder_sound
    }

    pub fn break_sound_on(&self) -> bool {
        self.sounds_enabled && self.break_sound
    }

    /// Clamp values coming from the UI or an imported file into safe ranges.
    pub fn sanitized(mut self) -> Self {
        self.bubble_size = self.bubble_size.clamp(30, 80);
        self.panel_width = self.panel_width.clamp(PANEL_MIN_WIDTH, PANEL_MAX_WIDTH);
        self.bubble_idle_opacity = self.bubble_idle_opacity.clamp(0.3, 1.0);
        self.reminder_interval_min = self
            .reminder_interval_min
            .clamp(REMINDER_INTERVAL_MIN, 24 * 60);
        self.break_interval_min = self.break_interval_min.clamp(BREAK_INTERVAL_MIN, 24 * 60);
        self.break_duration_min = self.break_duration_min.clamp(1, 60);
        self.break_snooze_min = self.break_snooze_min.clamp(1, 60);
        self.user_name = self.user_name.trim().chars().take(40).collect();
        if !matches!(
            self.task_sort.as_str(),
            "manual" | "priority" | "time" | "added"
        ) {
            self.task_sort = "manual".into();
        }
        if !matches!(
            self.language.as_str(),
            "system" | "en" | "fr" | "tr" | "de" | "es"
        ) {
            self.language = "system".into();
        }
        if !matches!(self.theme.as_str(), "system" | "light" | "dark") {
            self.theme = "system".into();
        }
        if !matches!(self.bubble_side.as_str(), "left" | "right") {
            self.bubble_side = "right".into();
        }
        self.active_days.retain(|d| (1..=7).contains(d));
        self.active_days.sort_unstable();
        self.active_days.dedup();
        self
    }
}

/// Everything exported to / imported from a JSON backup file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub app: String,
    pub version: u32,
    pub exported_at: String,
    pub settings: Settings,
    pub tasks: Vec<Task>,
}

/// What the break screen needs to render.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakInfo {
    pub duration_secs: u64,
    pub snooze_min: u32,
    pub sound: bool,
    pub primary: bool,
    /// Today's earlier breaks, oldest first.
    pub history: Vec<BreakRecord>,
    /// How many breaks in a row were cut short (snoozes don't count).
    pub skipped_streak: u32,
}

/// How a break ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BreakOutcome {
    /// The countdown ran to the end.
    Taken,
    /// "I'll keep going": the break was not respected.
    Skipped,
    /// Postponed by the snooze delay.
    Snoozed,
}

impl BreakOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Taken => "taken",
            Self::Skipped => "skipped",
            Self::Snoozed => "snoozed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "taken" => Some(Self::Taken),
            "skipped" => Some(Self::Skipped),
            "snoozed" => Some(Self::Snoozed),
            _ => None,
        }
    }
}

/// One break, as stored in the history.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakRecord {
    pub id: i64,
    /// Local time, `YYYY-MM-DDTHH:MM:SS`.
    pub started_at: String,
    pub ended_at: Option<String>,
    pub outcome: Option<BreakOutcome>,
}
