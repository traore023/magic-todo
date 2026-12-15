//! Local SQLite storage. One file in the app data folder, no server.

pub mod breaks;
pub mod settings;
pub mod tasks;

use rusqlite::Connection;
use std::path::Path;
use std::sync::Mutex;

/// Thread-safe handle to the database, kept in Tauri's managed state.
pub struct Db(pub Mutex<Connection>);

impl Db {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        migrate(&conn)?;
        Ok(Self(Mutex::new(conn)))
    }

    #[cfg(test)]
    pub fn memory() -> Self {
        let conn = Connection::open_in_memory().unwrap();
        migrate(&conn).unwrap();
        Self(Mutex::new(conn))
    }

    pub fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        // A panic while holding the lock must not brick the app: recover the
        // connection, SQLite itself stays consistent.
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Ordered list of schema migrations. Append only, never edit a released one.
const MIGRATIONS: &[&str] = &[
    // 1 — initial schema
    "CREATE TABLE tasks (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        title       TEXT    NOT NULL,
        due_date    TEXT    NOT NULL,
        position    INTEGER NOT NULL DEFAULT 0,
        done_at     TEXT,
        created_at  TEXT    NOT NULL,
        carried     INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX idx_tasks_due  ON tasks(due_date, done_at);
    CREATE INDEX idx_tasks_done ON tasks(done_at);
    CREATE TABLE settings (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );",
    // 2 — break history
    "CREATE TABLE breaks (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        started_at  TEXT    NOT NULL,
        ended_at    TEXT,
        outcome     TEXT
    );
    CREATE INDEX idx_breaks_started ON breaks(started_at);",
    // 3 — task priority (0 = none)
    "ALTER TABLE tasks ADD COLUMN priority INTEGER NOT NULL DEFAULT 0",
    // 4 — optional time of day
    "ALTER TABLE tasks ADD COLUMN due_time TEXT",
];

fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        // Schema change and version bump commit together, or not at all.
        let version = i + 1;
        if let Err(e) = conn.execute_batch(&format!(
            "BEGIN; {sql}; PRAGMA user_version = {version}; COMMIT;"
        )) {
            let _ = conn.execute_batch("ROLLBACK;");
            return Err(e);
        }
    }
    Ok(())
}
