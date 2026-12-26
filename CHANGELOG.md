# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- New task: what was typed is no longer lost when the composer closes (a click outside, Escape,
  **Close**, another tab or quitting the app). The draft (text, priority, day and time) stays in the
  add bar and reopening continues it; the small ✕ in the bar discards it.
- Breaks: the break screen now covers every screen. With a Retina screen next to a non-Retina one,
  all break windows used to land on the main screen.

## [0.6.4] — 2026-12-16

### Fixed

- macOS: a downloaded copy no longer says "Magic To-Do is damaged and can't be opened". Only the
  program inside the app was signed, so macOS took the app for a broken one; the whole app is now
  signed. As the app is not yet certified by Apple, macOS still asks once: open it, then click
  **Open Anyway** in System Settings → Privacy & Security.

## [0.6.3] — 2026-12-16

### Changed

- Downloads: the installers have plain names that say which computer they are for, such as
  `Magic-To-Do-x.y.z-macOS-Apple-Silicon.dmg` or `Magic-To-Do-x.y.z-Windows-Setup.exe`. The `.msi`
  (same as the Windows setup) and the `.app.tar.gz` files are no longer published, and each release
  page explains which file to pick, with direct download links.

## [0.6.2] — 2026-12-16

### Changed

- Break and reminder frequency: the "1 min" choice, added for testing, is gone. Breaks come every
  25 min, 1 h, 2 h, 3 h or 4 h, reminders every 30 min to 4 h; a custom value can't go below those
  minimums, and a shorter value saved earlier is raised to the minimum.
- Settings: the frequency choices sit under their label, so they fit in every language, and the
  window can no longer be made narrower than its content (740 px).

## [0.6.1] — 2026-12-16

### Changed

- Break screen: only the main message is shown. The two small lines under it ("Stand up, stretch…",
  "Breathe in…") and the note at the bottom about apps running in the background are removed.

## [0.6.0] — 2026-12-15

### Added

- Break screen: today's breaks shown as one number per outcome (taken, snoozed, skipped) instead of a row of badges; clearer button labels; on macOS it now covers the menu bar and the Dock.
- Sort button next to the add field: my order (drag), priority, time or date added. Remembered.
- The composer has a close button, and the time is picked from hour and minute lists (no typing).
- New-task composer: a click on the add field opens a larger text box with priority, day and time
  as one-click buttons. Enter adds the task and keeps the composer open for the next one.
- Tasks can have a time of day; a notification is sent when it comes (past times show in orange).
- Sound settings: a master *Sounds* switch in General, plus a sound for reminder notifications
  (on by default) next to the break chime. Reminders and breaks can now be completely silent.
- Welcome on first launch: first name and language, then a guided tour of the bubble, reminders,
  breaks and active hours settings. Replay it from Settings → About.

### Added

- Task priorities: high, medium or low (none by default), shown as the colour of the task's circle.
  Set from the flag button or by typing `!1`, `!2` or `!3` in a new task.

### Changed

- The bubble is a perfect circle cut from the logo, with no shadow or glow; its size ranges from 30 to 80 px.
- The bubble starts in the bottom-right corner of the screen, and its counter badge is snugger
  (a circle for one digit, a pill for two or more).

### Security

- Backup import checks every date, refuses files over 50 MB, and asks for confirmation inside the page.
- Database migrations commit their schema change and version together.
- Added SECURITY.md (private vulnerability reporting).

### Fixed

- Settings opened after 2 to 3 seconds: the hidden window waited for an animation frame that macOS never delivers to hidden webviews. It now shows as soon as the page is built, and stays ready in the background after being closed.
- Dragging the bubble no longer starts one background thread per move event.
- The Settings window no longer flashes white before showing its dark theme.

## [0.5.0] — 2026-12-15

### Changed

- The app is now called **Magic To-Do** (it was "Bulle"). Existing tasks and settings are carried over
  automatically on first launch, and old backups still import.
- The floating bubble is now the app logo (and so is the size preview in Settings).
- A chosen date reads "22 December" in the add bar; the weekday is added when the panel is wide enough.

## [0.4.0] — 2026-12-15

### Added

- New app icon: a glowing planet with a check mark, on a violet rounded square.
- "Done today" section under today's list, shown or hidden with one click, to see and reopen what you finished.
- Resizable panel width (drag the edge, or pick it in Settings), remembered between sessions.

### Changed

- The panel's height follows its content, up to about 82 % of the screen; the list scrolls beyond.

## [0.3.0] — 2026-12-15

### Added

- Our own date picker (quick choices and a month calendar) that closes on a click outside or Escape.
- Break history on the break screen: taken, snoozed and not respected (red) breaks of the day.
- A dedicated message when several breaks in a row are skipped.
- A 1-minute interval for reminders and breaks, to try them out quickly.

### Changed

- Breaks are recorded in the local database (taken, skipped or snoozed).

## [0.2.0] — 2026-12-15

### Added

- Turkish, German and Spanish, on top of English and French (UI, tray, notifications).
- First name setting, used in break messages, reminders and congratulations.
- Break screen: 38 friendly messages per language (8 for the evening), a sleepy frog mascot,
  and a soft chime that starts quietly and swells (can be turned off).
- Progress-aware reminders ("4 of 9 left, nice progress").
- A celebration with confetti when the last task of the day is checked.

### Changed

- The bubble hides while the panel is open and comes back when it closes.
- "I'll keep going" is always available on the break screen (the skip setting is gone).

## [0.1.0] — 2026-12-15

First release.

### Added

- Floating bubble: always on top, draggable, snaps to the screen edge, remembers its position,
  adjustable size and idle opacity, badge with today's remaining tasks.
- Today's panel: quick add with a date, check with undo, rename, reorder by drag, move to tomorrow.
- Upcoming and History views (grouped by day, searchable history, "do again today").
- Automatic carry-over of unfinished tasks to the next day (optional), with an Overdue section when off.
- Periodic reminders (1 h, 2 h, 3 h or custom) within active hours and days.
- Screen breaks on every monitor with countdown, snooze and optional skip.
- Settings window: language (FR/EN), theme, launch at login, global shortcut, data export/import.
- System tray / menu bar with task count.
- Browser preview mode with fake data for UI work.
