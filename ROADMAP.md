# Roadmap

Requests are listed here as soon as they come in, so nothing gets lost. Tick them off as they ship.

## v0.2 — requested and shipped 2026-12-15

- [x] **5 languages**: English, French, Turkish, German, Spanish.
- [x] **Bubble hides while the panel is open** and comes back when the panel closes.
- [x] **Break screen sound**: a soft chime that starts quietly and swells, when the break screen arrives (can be turned off).
- [x] **"I'll keep going" button** always available on the break screen: the user can always force their way back.
- [x] **Personal break messages**: ~30 friendly, funny lines per language, using the user's first name
      ("Hey Fabian, you're not a robot, you need rest." / "Hey Fabian, no table football here?").
      Evening lines to close the day ("Sufficient unto the day…"). Kept in one easy-to-edit file.
- [x] **First name** setting, used in break messages, reminders and congratulations.
- [x] **Break mascot**: a cute sleepy frog on the break screen (it wakes up happy when the break ends).
- [x] **Progress-aware reminders**: "4 of 9 tasks left, good pace", "8 of 9 left, time to get going",
      "1 of 9 left, almost there!".
- [x] **Celebration** when the very last task of the day is checked.

## v0.3 — requested and shipped 2026-12-15 (after the first test)

- [x] **Better date picker**: our own calendar instead of the system one, which looks out of place.
      It closes on a click outside or with Escape, like any menu.
- [x] **Break history on the break screen**: today's breaks, with the ones cut short by "I'll keep going"
      shown in red (not respected), snoozed ones in amber.
- [x] **Nudge when breaks keep getting skipped**: after a few skipped breaks in a row, a dedicated message
      ("Why don't you like breaks?").
- [x] **Breaks never stop background work**: the break screen is only a window on top. Builds, agents,
      downloads and every other process keep running. Make this explicit in the code and docs.
- [x] **1-minute option** for reminders and breaks, to test everything without waiting hours.

## v0.4 — requested and shipped 2026-12-15

- [x] **Show what's done today**: a toggle under today's list shows the tasks already completed today,
      struck through in green, below the open ones. A click on the green check reopens a task.
- [x] **Panel height under control**: it follows its content, never taller than about 82 % of the screen,
      and the list scrolls past that.
- [x] **Wider panel**: drag the panel's edge, or pick a width in Settings (compact to extra wide). Remembered.

## v0.5 — requested and shipped 2026-12-15

- [x] **New name: Magic To-Do** (was "Bulle"), with the new icon. Data from Bulle is migrated.
- [x] **Readable chosen date**: "22 December" instead of a cut-off "Tuesday, Dec…"; weekday only on a wide panel.

## v0.6 — requested and shipped 2026-12-15

- [x] **No more flash when Settings opens**: the window is painted in the theme's colour and shown once ready.
- [x] **Welcome on first launch**: asks for a first name (and language), then a short guided tour of the
      main settings. It can be replayed from Settings → About.
- [x] **Priorities**: three levels, coloured circle in front of each task, flag menu or `!1`–`!3`.
- [x] **Round bubble, no shadow**: the logo cut into a circle, nothing around it; size from 30 to 80 px.

## Later

- Idle detection for breaks (skip when the user is away) and full-screen video detection.
- Recurring tasks, notes on tasks.
- Signed and notarized macOS builds, Windows code signing, auto-update.
- Stay above other apps' native full-screen windows on macOS (`tauri-nspanel`).
