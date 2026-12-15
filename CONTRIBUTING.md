# Contributing to Magic To-Do

Thanks for helping! Magic To-Do aims to stay **small, fast and focused**: today's tasks, always in sight.

## Getting started

1. Install [Rust](https://rustup.rs) (≥ 1.92), [Node.js](https://nodejs.org) (≥ 20.19) and the
   [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).
2. `npm install`
3. `npm run app:dev` to run the app, or `npm run dev` to work on the UI in a browser with fake data
   (see `src/lib/mock.ts`).

## Before opening a pull request

```bash
npm run check                       # types
npm test                            # UI tests
cd src-tauri
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs the same checks on macOS, Windows and Linux.

## Where things live

| You want to…                         | Look at                                   |
| ------------------------------------ | ----------------------------------------- |
| change how tasks are stored/queried  | `src-tauri/src/db/tasks.rs` (+ tests)     |
| add a setting                        | `src-tauri/src/models.rs`, `src/lib/types.ts`, `src/settings/Settings.svelte` |
| change reminders or breaks timing    | `src-tauri/src/scheduler/`                |
| change window behaviour              | `src-tauri/src/windows/`                  |
| add or fix a translation             | `src/lib/i18n.ts`, `src-tauri/src/i18n.rs`|
| tweak colors, radii, shadows         | `src/lib/styles/tokens.css`               |

### Adding a setting

Settings are stored as one JSON document, and every field has a default (`#[serde(default)]`), so a new
setting needs **no database migration**. Add the field in `models.rs` (with its default and, if needed,
clamping in `sanitized()`), mirror it in `src/lib/types.ts` and `src/lib/mock.ts`, then add the control.

### Changing the database schema

Append a new SQL string to `MIGRATIONS` in `src-tauri/src/db/mod.rs`. Never edit a migration that has
already been released.

### Adding a language

Add a dictionary in `src/lib/i18n.ts` with the same keys as `fr` (TypeScript will tell you what's
missing), and the few strings in `src-tauri/src/i18n.rs`.

## Style

- Keep the UI calm: one accent color, generous spacing, subtle motion, respect `prefers-reduced-motion`.
- Small, focused commits with clear messages.
- Be kind in reviews and issues.

By contributing you agree that your work is released under the [MIT License](LICENSE).
