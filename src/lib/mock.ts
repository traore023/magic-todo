// Browser preview: when a page is opened outside Tauri (plain `npm run dev`),
// fake the Rust backend with in-memory data so the UI can be designed and
// reviewed in any browser. Never bundled into the app's runtime path.

import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import { addDays, dayOf, todayISO } from "./dates";
import type { Settings, Task } from "./types";

const today = todayISO();
const now = () => new Date().toISOString();
let nextId = 100;

const settings: Settings = {
  language: (new URLSearchParams(location.search).get("lang") as Settings["language"]) ?? "fr",
  theme: (new URLSearchParams(location.search).get("theme") as Settings["theme"]) ?? "system",
  autostart: false,
  shortcut: "CommandOrControl+Alt+B",
  userName: "Fabian",
  bubbleVisible: true,
  bubbleSize: 52,
  bubbleIdleOpacity: 0.9,
  bubbleSnap: true,
  bubbleSide: "right",
  bubbleX: null,
  bubbleY: null,
  panelHideOnBlur: true,
  panelWidth: 380,
  panelShowDone: false,
  taskSort: "manual",
  // Add ?welcome to the URL to see the first-launch tour.
  onboarded: !new URLSearchParams(location.search).has("welcome"),
  carryOver: true,
  remindersEnabled: true,
  reminderIntervalMin: 120,
  breaksEnabled: true,
  breakIntervalMin: 120,
  breakDurationMin: 5,
  breakSnoozeMin: 5,
  breakSound: true,
  reminderSound: true,
  soundsEnabled: true,
  activeStart: "09:00",
  activeEnd: "19:00",
  activeDays: [1, 2, 3, 4, 5],
};

const task = (id: number, title: string, dueDate: string, extra: Partial<Task> = {}): Task => ({
  id,
  title,
  dueDate,
  position: id,
  doneAt: null,
  createdAt: now(),
  carried: 0,
  priority: 0,
  dueTime: null,
  ...extra,
});

let tasks: Task[] = [
  task(1, "Relire la PR du module de paiement", today, { priority: 3 }),
  task(2, "Appeler le comptable", today, { carried: 1, priority: 2 }),
  task(3, "Préparer la démo de jeudi", today, { priority: 1, dueTime: "15:30" }),
  task(4, "Envoyer la facture de novembre", addDays(today, 1)),
  task(5, "Rendez-vous dentiste", addDays(today, 3)),
  task(6, "Mettre à jour les dépendances", today, { doneAt: now() }),
  task(7, "Écrire le README", addDays(today, -1), { doneAt: new Date(Date.now() - 86_400_000).toISOString() }),
];

const open = () => tasks.filter((t) => !t.doneAt);
const countToday = () => open().filter((t) => t.dueDate === today).length;
const changed = () => emit("tasks-changed", countToday());
const sortPos = (a: Task, b: Task) => a.dueDate.localeCompare(b.dueDate) || a.position - b.position;

mockWindows(document.body.className.replace("window-", "") || "panel");
mockIPC(
  (cmd, raw) => {
    const args = (raw ?? {}) as Record<string, any>;
    const find = () => tasks.find((t) => t.id === args.id)!;
    switch (cmd) {
      case "tasks_today":
        return open().filter((t) => t.dueDate === today).sort(sortPos);
      case "tasks_count":
        return countToday();
      case "tasks_upcoming":
        return open().filter((t) => t.dueDate > today).sort(sortPos);
      case "tasks_overdue":
        return open().filter((t) => t.dueDate < today).sort(sortPos);
      case "tasks_done_today":
        return tasks.filter((t) => t.doneAt && dayOf(t.doneAt) === today).sort((a, b) => b.doneAt!.localeCompare(a.doneAt!));
      case "tasks_history":
        return tasks
          .filter((t) => t.doneAt && t.title.toLowerCase().includes(String(args.search ?? "").toLowerCase()))
          .sort((a, b) => b.doneAt!.localeCompare(a.doneAt!));
      case "task_add": {
        const t = task(nextId++, args.title, args.dueDate ?? today);
        t.priority = args.priority ?? 0;
        t.dueTime = args.dueTime ?? null;
        tasks.push(t);
        changed();
        return t;
      }
      case "task_set_time":
        find().dueTime = args.dueTime;
        changed();
        return find();
      case "task_set_priority":
        find().priority = args.priority;
        changed();
        return find();
      case "task_rename":
        find().title = args.title;
        changed();
        return find();
      case "task_reschedule":
        find().dueDate = args.dueDate;
        find().position = nextId++;
        changed();
        return find();
      case "task_complete":
        find().doneAt = now();
        changed();
        return null;
      case "task_reopen":
        find().doneAt = null;
        changed();
        return null;
      case "task_redo": {
        const t = task(nextId++, find().title, today);
        tasks.push(t);
        changed();
        return t;
      }
      case "task_delete":
        tasks = tasks.filter((t) => t.id !== args.id);
        changed();
        return null;
      case "tasks_reorder":
        (args.ids as number[]).forEach((id, i) => (tasks.find((t) => t.id === id)!.position = i));
        changed();
        return null;
      case "settings_get":
        return settings;
      case "settings_save":
        Object.assign(settings, args.settings);
        emit("settings-changed", settings);
        return { settings, warning: null };
      case "app_info":
        return { version: "0.6.0 (preview)", dataDir: "~/Library/Application Support/io.github.magictodo.app", today };
      case "break_info":
      {
        // Add ?nudge to the URL to see the message for skipped breaks.
        const nudge = new URLSearchParams(location.search).has("nudge");
        const rec = (id: number, h: string, outcome: "taken" | "skipped" | "snoozed") => ({
          id,
          startedAt: `${today}T${h}:00`,
          endedAt: `${today}T${h}:05`,
          outcome,
        });
        const history = [
          rec(1, "09:30", "taken"),
          rec(2, "11:30", nudge ? "skipped" : "snoozed"),
          rec(3, "11:35", nudge ? "skipped" : "taken"),
          rec(4, "13:30", "skipped"),
        ];
        return { durationSecs: 300, snoozeMin: 5, sound: true, primary: true, history, skippedStreak: nudge ? 3 : 1 };
      }
      case "data_export":
        return "~/Downloads/magic-todo-backup.json";
      default:
        console.info("[preview] ignored command", cmd, args);
        return null;
    }
  },
  { shouldMockEvents: true },
);
