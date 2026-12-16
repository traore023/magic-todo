<div align="center">

<img src="assets/icon.png" width="96" height="96" alt="Magic To-Do icon" />

# Magic To-Do

**Today's tasks, always in sight.**

A tiny floating bubble that sits on the edge of your screen and shows how many tasks are left *today*.
Click it, check things off, get back to work.

[![CI](https://img.shields.io/badge/CI-GitHub_Actions-6d5dfc)](.github/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-a855f7)](LICENSE)
![Platforms](https://img.shields.io/badge/macOS%20·%20Windows%20·%20Linux-supported-17151f)
![Built with Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)

[Français](README.fr.md) · [Features](#features) · [Install](#install) · [Build from source](#build-from-source) · [Contributing](CONTRIBUTING.md)

<br />

<img src="docs/screenshots/panel-light.jpg" width="300" alt="Today's tasks panel, light theme" />
&nbsp;&nbsp;
<img src="docs/screenshots/panel-dark.jpg" width="300" alt="Today's tasks panel, dark theme" />

</div>

---

## Why Magic To-Do?

Note and to-do apps are great at storing tasks, and great at hiding them in a window you never open.
Magic To-Do does one thing differently: **your remaining tasks for today are always on screen**, as a small
badge on a floating bubble, like an unread-messages counter. Tasks planned for other days stay out of
the way until their day comes.

## Features

**The bubble**

- Always on top, on every desktop/space, never in the taskbar.
- Drag it anywhere. It snaps to the nearest screen edge (optional) and remembers its place.
- A red badge shows how many tasks are left today. A green check when you're done.
- Adjustable size (small, medium, large or anything from 30 to 80 px) and idle opacity.
- Right-click for quick actions; hide it whenever you want and bring it back from the tray or the shortcut.

<img src="docs/screenshots/bubble.png" width="100" alt="The floating bubble" />

**Today's panel** (click the bubble)

- The bubble steps aside while the panel is open.
- Only **today's** tasks. Check one and it slides away, with *Undo* for a few seconds.
- Add a task in a click: the field opens a small composer with a larger text box, the priority, the day
  (today, tomorrow or any date) and an optional time. <kbd>Enter</kbd> adds it, <kbd>Esc</kbd> closes.
- A task with a time sends a notification when that time comes.
- Sort the list your way: your own order (drag), priority, time or date added.
- *Done today*: one click shows what you already finished today, struck through in green, and lets you reopen it.
- The panel grows with your list (up to about 80 % of the screen, then it scrolls) and you can widen it by dragging its edge.
- Double-click to rename, drag to reorder, one click to move a task to tomorrow.
- Three priorities (high, medium, low), shown as the colour of the task's circle. Set one from the flag
  button or the composer, or type `!1`, `!2` or `!3` in a new task. No priority by default.
- **Upcoming**: tasks planned for later days, grouped by day.
- **History**: everything you've completed, by day, searchable, with *Do again today*.
- Keyboard: <kbd>Esc</kbd> closes, <kbd>⌘/Ctrl</kbd>+<kbd>1/2/3</kbd> switch views, <kbd>⌘/Ctrl</kbd>+<kbd>,</kbd> opens settings.

**Carry-over** — unfinished tasks move to the next day automatically (can be turned off; they then show up as *Overdue*).

**Reminders** — a notification every hour, every 2 hours or at your own frequency, telling you how far along you are ("4 of 9 left, nice progress"). Nothing is sent when you're done, and checking the last task of the day sets off a little confetti celebration.

**Screen breaks** — developers forget to stand up. Every *N* minutes a calm dark screen covers all your monitors, with a soft chime that swells gently, a sleepy frog, a countdown and a friendly message that calls you by your first name (38 per language, with special ones in the evening). *Snooze* is there, and so is *I'll keep going*: you always stay in control. The screen also shows today's breaks, with the skipped ones in red, and gets a little more insistent if you keep skipping them. A break is only a window on top: your builds, downloads and AI agents keep running underneath.

<img src="docs/screenshots/break.jpg" width="620" alt="Screen break" />

**Everything else**

- A short welcome on first launch: your first name, then a quick tour of the main settings.
- A 1-minute interval for reminders and breaks, handy to try them out.
- Active hours and days for reminders and breaks (e.g. 9:00–19:00, Monday to Friday).
- Sounds you control: a soft sound for reminders, a chime for breaks, and one switch to silence everything.
- Light, dark or system theme. English, French, Turkish, German and Spanish.
- Launch at login, global keyboard shortcut (default <kbd>⌘/Ctrl</kbd>+<kbd>⌥/Alt</kbd>+<kbd>B</kbd>).
- JSON export and import. Your data stays on your computer in a local SQLite file. No account, no cloud, no telemetry.

<img src="docs/screenshots/settings.jpg" width="620" alt="Settings window" />

## Install

Download the installer for your system from the [latest release](https://github.com/traore023/magic-todo/releases/latest):

| Your computer                         | File                                         |
| ------------------------------------- | -------------------------------------------- |
| Mac with an Apple chip (M1 and later) | `Magic-To-Do-x.y.z-macOS-Apple-Silicon.dmg` |
| Mac with an Intel processor           | `Magic-To-Do-x.y.z-macOS-Intel.dmg`         |
| Windows 10 or 11                      | `Magic-To-Do-x.y.z-Windows-Setup.exe`       |
| Linux                                 | `.AppImage` (any distribution), `.deb` or `.rpm` |

Not sure which Mac you have? Apple menu → *About This Mac*: "Chip: Apple M…" or "Processor: … Intel".

The installers are not code-signed yet, so your system warns you the first time:

- **macOS:** open the app once, then go to System Settings → Privacy & Security and click *Open Anyway*.
  If macOS says the app is "damaged", run `xattr -dr com.apple.quarantine "/Applications/Magic To-Do.app"`
  and open it again.
- **Windows:** on the "Windows protected your PC" screen, click *More info*, then *Run anyway*.
- **Linux:** make the AppImage executable first: `chmod +x Magic-To-Do-*.AppImage`.

Magic To-Do lives in the menu bar (macOS) or system tray (Windows/Linux). Quit it from there.

## Build from source

Requirements: [Rust](https://rustup.rs) ≥ 1.92, [Node.js](https://nodejs.org) ≥ 20.19, and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system
(Xcode Command Line Tools on macOS, WebView2 + MSVC on Windows, `webkit2gtk-4.1` on Linux).

```bash
git clone https://github.com/traore023/magic-todo.git
cd magic-todo
npm install
npm run app:dev      # run the app with hot reload
npm run app:build    # build installers into src-tauri/target/release/bundle
```

Other useful commands:

```bash
npm run dev          # UI only, in your browser, with fake data (no Rust needed)
npm run check        # TypeScript + Svelte type checking
npm test             # UI unit tests (Vitest)
cd src-tauri && cargo test   # Rust tests: database, carry-over, timing rules
```

The UI preview (`npm run dev`) opens each window as a page: `/panel.html`, `/settings.html`,
`/break.html`, `/bubble.html`. Add `?theme=dark` or `?theme=light` to force a theme.

## How it works

```
src-tauri/               Rust core
  src/db/                SQLite schema, migrations and queries (tasks, settings)
  src/commands/          functions the UI calls via invoke()
  src/scheduler/         day change + carry-over, reminders, screen breaks
  src/windows/           bubble, panel, settings and break windows
  src/tray.rs            menu bar / system tray
  src/shortcut.rs        global keyboard shortcut
src/                     Svelte 5 + TypeScript UI, one entry per window
  bubble/ panel/ settings/ break/
  lib/                   API client, i18n, dates, components, design tokens
```

- **One window per role.** The bubble is a small transparent window; the panel opens beside it on the
  side with room; settings and break screens are created on demand (one break window per monitor).
- **The Rust side owns the data and the clock.** Reminders, breaks and midnight carry-over keep
  working while every window is hidden.
- **Local-first.** Data lives in `magic-todo.db` in your app data folder
  (`~/Library/Application Support/io.github.magictodo.app` on macOS, `%APPDATA%\io.github.magictodo.app` on Windows,
  `~/.local/share/io.github.magictodo.app` on Linux). Settings → Data shows the exact path.

## Known limitations

- **Linux on Wayland:** compositors may refuse "always on top" and free window placement. Run Magic To-Do
  through XWayland (`GDK_BACKEND=x11 magic-todo`) or add a "keep above" window rule (KDE).
- **macOS full-screen apps:** the bubble shows on every Space but may not float above another app's
  native full-screen window yet.
- Breaks don't yet detect idleness or full-screen video; use active hours or *Snooze*.
- Notifications on macOS need permission the first time (System Settings → Notifications → Magic To-Do).

## Privacy and security

- No account, no server, no analytics: Magic To-Do makes no network requests.
- The interface runs with a strict Content Security Policy and only the window permissions it needs.
- Found a security problem? Please report it privately, see [SECURITY.md](SECURITY.md).

## Code signing policy

Windows installers are to be signed through the free code signing that
[SignPath Foundation](https://signpath.org) offers open-source projects. The application is in progress:
until it is accepted, the Windows installer is unsigned. macOS builds carry an ad-hoc signature; notarization
by Apple will follow.

- **Committers and reviewers:** [traore023](https://github.com/traore023). Changes proposed by anyone else,
  for example in a pull request, are reviewed before they are merged.
- **Approvers:** [traore023](https://github.com/traore023) approves every signing request by hand.
- **Builds:** every installer is built from this repository's source code by GitHub Actions, on
  GitHub-hosted runners ([release workflow](.github/workflows/release.yml)).
- **Privacy:** this program will not transfer any information to other networked systems unless
  specifically requested by the user or the person installing or operating it.
- **Uninstalling:** Windows: Settings → Apps → Magic To-Do → Uninstall. macOS: move the app to the Trash.
  Linux: remove the package with your package manager, or delete the AppImage.

## Roadmap

Next up: idle detection for breaks, recurring tasks, notes on tasks, signed and notarized builds, auto-update.
Ideas and pull requests are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE) © 2026 Magic To-Do contributors. Icons inspired by [Lucide](https://lucide.dev) (ISC).
