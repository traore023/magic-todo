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
}

export type LanguagePref = "system" | "fr" | "en";
export type ThemePref = "system" | "light" | "dark";

export interface Settings {
  language: LanguagePref;
  theme: ThemePref;
  autostart: boolean;
  shortcut: string;

  bubbleVisible: boolean;
  bubbleSize: number;
  bubbleIdleOpacity: number;
  bubbleSnap: boolean;
  bubbleSide: "left" | "right";
  bubbleX: number | null;
  bubbleY: number | null;
  panelHideOnBlur: boolean;

  carryOver: boolean;

  remindersEnabled: boolean;
  reminderIntervalMin: number;

  breaksEnabled: boolean;
  breakIntervalMin: number;
  breakDurationMin: number;
  breakSnoozeMin: number;
  breakAllowSkip: boolean;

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
  allowSkip: boolean;
  snoozeMin: number;
  primary: boolean;
}

export interface AppInfo {
  version: string;
  dataDir: string;
  today: string;
}
