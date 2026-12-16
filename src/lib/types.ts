// Mirrors the Rust types in src-tauri/src/models.rs (camelCase over the wire).

export interface Task {
  id: number;
  title: string;
  /** Local calendar day, YYYY-MM-DD. */
  dueDate: string;
  position: number;
  /** RFC 3339 time when checked, null while open. */
  doneAt: string | null;
  createdAt: string;
  /** How many times it was carried over to the next day. */
  carried: number;
  /** 0 = none, 1 = low, 2 = medium, 3 = high. */
  priority: number;
  /** Optional time of day, HH:MM. */
  dueTime: string | null;
}

export type LanguagePref = "system" | "en" | "fr" | "tr" | "de" | "es";
export type ThemePref = "system" | "light" | "dark";

export interface Settings {
  language: LanguagePref;
  theme: ThemePref;
  autostart: boolean;
  shortcut: string;
  /** First name used in break messages, reminders and congratulations. */
  userName: string;

  bubbleVisible: boolean;
  bubbleSize: number;
  bubbleIdleOpacity: number;
  bubbleSnap: boolean;
  bubbleSide: "left" | "right";
  bubbleX: number | null;
  bubbleY: number | null;
  panelHideOnBlur: boolean;
  panelWidth: number;
  panelShowDone: boolean;
  taskSort: TaskSort;
  /** The welcome tour was completed or skipped. */
  onboarded: boolean;

  carryOver: boolean;

  remindersEnabled: boolean;
  reminderIntervalMin: number;

  breaksEnabled: boolean;
  breakIntervalMin: number;
  breakDurationMin: number;
  breakSnoozeMin: number;
  breakSound: boolean;
  reminderSound: boolean;
  soundsEnabled: boolean;

  activeStart: string;
  activeEnd: string;
  /** ISO weekdays: 1 = Monday … 7 = Sunday. */
  activeDays: number[];
}

export interface SaveResult {
  settings: Settings;
  warning: string | null;
}

export interface BreakInfo {
  durationSecs: number;
  snoozeMin: number;
  sound: boolean;
  primary: boolean;
  /** Today's earlier breaks, oldest first. */
  history: BreakRecord[];
  /** Breaks cut short in a row. */
  skippedStreak: number;
}

export type BreakOutcome = "taken" | "skipped" | "snoozed";

export interface BreakRecord {
  id: number;
  /** Local time, YYYY-MM-DDTHH:MM:SS. */
  startedAt: string;
  endedAt: string | null;
  outcome: BreakOutcome | null;
}

export interface AppInfo {
  version: string;
  dataDir: string;
  today: string;
}

export type TaskSort = "manual" | "priority" | "time" | "added";
