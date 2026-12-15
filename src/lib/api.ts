// Typed wrappers around the Rust commands (src-tauri/src/commands).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppInfo, BreakInfo, BreakOutcome, SaveResult, Settings, Task } from "./types";

export const tasks = {
  today: () => invoke<Task[]>("tasks_today"),
  doneToday: () => invoke<Task[]>("tasks_done_today"),
  count: () => invoke<number>("tasks_count"),
  upcoming: () => invoke<Task[]>("tasks_upcoming"),
  overdue: () => invoke<Task[]>("tasks_overdue"),
  history: (search = "") => invoke<Task[]>("tasks_history", { search }),
  add: (title: string, dueDate?: string, priority = 0, dueTime: string | null = null) =>
    invoke<Task>("task_add", { title, dueDate, priority, dueTime }),
  setTime: (id: number, dueTime: string | null) => invoke<Task>("task_set_time", { id, dueTime }),
  setPriority: (id: number, priority: number) => invoke<Task>("task_set_priority", { id, priority }),
  rename: (id: number, title: string) => invoke<Task>("task_rename", { id, title }),
  reschedule: (id: number, dueDate: string) => invoke<Task>("task_reschedule", { id, dueDate }),
  complete: (id: number) => invoke<void>("task_complete", { id }),
  reopen: (id: number) => invoke<void>("task_reopen", { id }),
  redo: (id: number) => invoke<Task>("task_redo", { id }),
  remove: (id: number) => invoke<void>("task_delete", { id }),
  reorder: (ids: number[]) => invoke<void>("tasks_reorder", { ids }),
};

export const settings = {
  get: () => invoke<Settings>("settings_get"),
  save: (s: Settings) => invoke<SaveResult>("settings_save", { settings: s }),
};

export const app = {
  togglePanel: () => invoke<void>("panel_toggle"),
  showPanel: () => invoke<void>("panel_show"),
  hidePanel: () => invoke<void>("panel_hide"),
  fitPanel: (height: number) => invoke<void>("panel_fit", { height }),
  resizePanel: (width: number, fromLeft: boolean, done = false) =>
    invoke<void>("panel_resize", { width, fromLeft, done }),
  setBubbleVisible: (visible: boolean) => invoke<void>("bubble_set_visible", { visible }),
  openSettings: () => invoke<void>("settings_open"),
  quit: () => invoke<void>("app_quit"),
  info: () => invoke<AppInfo>("app_info"),
  exportData: () => invoke<string>("data_export"),
  importData: (json: string) => invoke<number>("data_import", { json }),
};

export const breaks = {
  start: () => invoke<void>("break_start"),
  info: () => invoke<BreakInfo>("break_info"),
  end: (outcome: BreakOutcome) => invoke<void>("break_end", { outcome }),
};

/** Fires with today's remaining count whenever any task changes. */
export const onTasksChanged = (cb: (count: number) => void): Promise<UnlistenFn> =>
  listen<number>("tasks-changed", (e) => cb(e.payload));

export const onSettingsChanged = (cb: (s: Settings) => void): Promise<UnlistenFn> =>
  listen<Settings>("settings-changed", (e) => cb(e.payload));

export const onPanelShown = (cb: () => void): Promise<UnlistenFn> => listen("panel-shown", () => cb());
