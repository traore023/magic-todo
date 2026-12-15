//! Task queries. Every function takes "today" explicitly so the logic can be
//! tested without touching the system clock.

use crate::models::{Task, PRIORITY_MAX};
use chrono::NaiveDate;
use rusqlite::{params, Connection, Row};

pub type Result<T> = std::result::Result<T, String>;

const COLUMNS: &str =
    "id, title, due_date, position, done_at, created_at, carried, priority, due_time";

fn from_row(r: &Row) -> rusqlite::Result<Task> {
    Ok(Task {
        id: r.get(0)?,
        title: r.get(1)?,
        due_date: r.get(2)?,
        position: r.get(3)?,
        done_at: r.get(4)?,
        created_at: r.get(5)?,
        carried: r.get(6)?,
        priority: r.get(7)?,
        due_time: r.get(8)?,
    })
}

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub fn day(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// Validates a `YYYY-MM-DD` string coming from the UI.
/// Checks and normalises a time of day to `HH:MM`.
pub fn clean_time(s: Option<&str>) -> Result<Option<String>> {
    match s.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(t) => chrono::NaiveTime::parse_from_str(t, "%H:%M")
            .map(|t| Some(t.format("%H:%M").to_string()))
            .map_err(|_| format!("invalid time: {t}")),
    }
}

pub fn parse_day(s: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| format!("invalid date: {s}"))
}

fn clean_title(title: &str) -> Result<String> {
    let t = title.trim();
    if t.is_empty() {
        return Err("empty title".into());
    }
    Ok(t.chars().take(500).collect())
}

fn query(conn: &Connection, sql: &str, p: impl rusqlite::Params) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(sql).map_err(err)?;
    let rows = stmt.query_map(p, from_row).map_err(err)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)
}

fn next_position(conn: &Connection, due: &str) -> Result<i64> {
    conn.query_row(
        "SELECT COALESCE(MAX(position), -1) + 1 FROM tasks WHERE due_date = ?1",
        [due],
        |r| r.get(0),
    )
    .map_err(err)
}

pub fn get(conn: &Connection, id: i64) -> Result<Task> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM tasks WHERE id = ?1"),
        [id],
        from_row,
    )
    .map_err(err)
}

/// Open tasks for today only, in the user's order.
pub fn today(conn: &Connection, today: NaiveDate) -> Result<Vec<Task>> {
    query(
        conn,
        &format!(
            "SELECT {COLUMNS} FROM tasks WHERE done_at IS NULL AND due_date = ?1
             ORDER BY position, id"
        ),
        [day(today)],
    )
}

/// The number shown on the bubble's badge.
pub fn count_today(conn: &Connection, today: NaiveDate) -> Result<i64> {
    conn.query_row(
        "SELECT COUNT(*) FROM tasks WHERE done_at IS NULL AND due_date = ?1",
        [day(today)],
        |r| r.get(0),
    )
    .map_err(err)
}

/// Every task planned for today, done or not (for "4 of 9 left").
pub fn total_today(conn: &Connection, today: NaiveDate) -> Result<i64> {
    conn.query_row(
        "SELECT COUNT(*) FROM tasks WHERE due_date = ?1",
        [day(today)],
        |r| r.get(0),
    )
    .map_err(err)
}

/// Open tasks planned for a later day.
pub fn upcoming(conn: &Connection, today: NaiveDate) -> Result<Vec<Task>> {
    query(
        conn,
        &format!(
            "SELECT {COLUMNS} FROM tasks WHERE done_at IS NULL AND due_date > ?1
             ORDER BY due_date, position, id"
        ),
        [day(today)],
    )
}

/// Open tasks from a past day (only exists when carry-over is off).
pub fn overdue(conn: &Connection, today: NaiveDate) -> Result<Vec<Task>> {
    query(
        conn,
        &format!(
            "SELECT {COLUMNS} FROM tasks WHERE done_at IS NULL AND due_date < ?1
             ORDER BY due_date, position, id"
        ),
        [day(today)],
    )
}

/// Completed tasks, most recent first, optionally filtered by text.
/// Tasks completed on `day` (local date of `done_at`), most recent first.
pub fn done_on(conn: &Connection, on: NaiveDate) -> Result<Vec<Task>> {
    query(
        conn,
        &format!(
            "SELECT {COLUMNS} FROM tasks WHERE done_at IS NOT NULL
             AND substr(done_at, 1, 10) = ?1 ORDER BY done_at DESC, id DESC"
        ),
        [day(on)],
    )
}

pub fn history(conn: &Connection, search: &str, limit: i64) -> Result<Vec<Task>> {
    let pattern = format!(
        "%{}%",
        search.trim().replace('%', "\\%").replace('_', "\\_")
    );
    query(
        conn,
        &format!(
            "SELECT {COLUMNS} FROM tasks WHERE done_at IS NOT NULL
             AND title LIKE ?1 ESCAPE '\\'
             ORDER BY done_at DESC LIMIT ?2"
        ),
        params![pattern, limit],
    )
}

pub fn all(conn: &Connection) -> Result<Vec<Task>> {
    query(
        conn,
        &format!("SELECT {COLUMNS} FROM tasks ORDER BY id"),
        [],
    )
}

#[cfg(test)]
pub fn add(conn: &Connection, title: &str, due: NaiveDate, now: &str) -> Result<Task> {
    add_full(conn, title, due, None, 0, now)
}

/// Options of a new task beyond its title and day.
pub fn add_full(
    conn: &Connection,
    title: &str,
    due: NaiveDate,
    due_time: Option<&str>,
    priority: i64,
    now: &str,
) -> Result<Task> {
    let title = clean_title(title)?;
    let time = clean_time(due_time)?;
    let due = day(due);
    let pos = next_position(conn, &due)?;
    conn.execute(
        "INSERT INTO tasks (title, due_date, position, created_at, priority, due_time)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![title, due, pos, now, priority.clamp(0, PRIORITY_MAX), time],
    )
    .map_err(err)?;
    get(conn, conn.last_insert_rowid())
}

pub fn rename(conn: &Connection, id: i64, title: &str) -> Result<Task> {
    let title = clean_title(title)?;
    conn.execute(
        "UPDATE tasks SET title = ?1 WHERE id = ?2",
        params![title, id],
    )
    .map_err(err)?;
    get(conn, id)
}

pub fn set_time(conn: &Connection, id: i64, due_time: Option<&str>) -> Result<Task> {
    conn.execute(
        "UPDATE tasks SET due_time = ?1 WHERE id = ?2",
        params![clean_time(due_time)?, id],
    )
    .map_err(err)?;
    get(conn, id)
}

/// Open tasks of `on` whose time falls in `(after, until]` (`HH:MM`).
pub fn timed_between(
    conn: &Connection,
    on: NaiveDate,
    after: &str,
    until: &str,
) -> Result<Vec<Task>> {
    query(
        conn,
        &format!(
            "SELECT {COLUMNS} FROM tasks
             WHERE done_at IS NULL AND due_date = ?1 AND due_time > ?2 AND due_time <= ?3
             ORDER BY due_time, position"
        ),
        params![day(on), after, until],
    )
}

pub fn set_priority(conn: &Connection, id: i64, priority: i64) -> Result<Task> {
    conn.execute(
        "UPDATE tasks SET priority = ?1 WHERE id = ?2",
        params![priority.clamp(0, PRIORITY_MAX), id],
    )
    .map_err(err)?;
    get(conn, id)
}

/// Moves a task to another day, at the end of that day's list.
pub fn reschedule(conn: &Connection, id: i64, due: NaiveDate) -> Result<Task> {
    let due = day(due);
    let pos = next_position(conn, &due)?;
    conn.execute(
        "UPDATE tasks SET due_date = ?1, position = ?2 WHERE id = ?3",
        params![due, pos, id],
    )
    .map_err(err)?;
    get(conn, id)
}

pub fn complete(conn: &Connection, id: i64, now: &str) -> Result<()> {
    conn.execute(
        "UPDATE tasks SET done_at = ?1 WHERE id = ?2 AND done_at IS NULL",
        params![now, id],
    )
    .map_err(err)?;
    Ok(())
}

/// Undo a completion: the task returns to its day, where it was.
pub fn reopen(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("UPDATE tasks SET done_at = NULL WHERE id = ?1", [id])
        .map_err(err)?;
    Ok(())
}

/// "Do it again": a fresh copy for today, the history entry stays.
pub fn redo(conn: &Connection, id: i64, today: NaiveDate, now: &str) -> Result<Task> {
    let original = get(conn, id)?;
    add_full(
        conn,
        &original.title,
        today,
        original.due_time.as_deref(),
        original.priority,
        now,
    )
}

pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM tasks WHERE id = ?1", [id])
        .map_err(err)?;
    Ok(())
}

/// Saves a new order for a list of tasks (drag and drop).
pub fn reorder(conn: &mut Connection, ids: &[i64]) -> Result<()> {
    let tx = conn.transaction().map_err(err)?;
    for (pos, id) in ids.iter().enumerate() {
        tx.execute(
            "UPDATE tasks SET position = ?1 WHERE id = ?2",
            params![pos as i64, id],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)
}

/// Moves every unfinished task from a past day to today, after today's own
/// tasks. Returns how many were moved.
pub fn carry_over(conn: &mut Connection, today: NaiveDate) -> Result<usize> {
    let late = overdue(conn, today)?;
    if late.is_empty() {
        return Ok(0);
    }
    let today_s = day(today);
    let tx = conn.transaction().map_err(err)?;
    let first = next_position(&tx, &today_s)?;
    for (pos, t) in (first..).zip(&late) {
        tx.execute(
            "UPDATE tasks SET due_date = ?1, position = ?2, carried = carried + 1 WHERE id = ?3",
            params![today_s, pos, t.id],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)?;
    Ok(late.len())
}

/// Replaces every task with the ones from a backup.
pub fn replace_all(conn: &mut Connection, tasks: &[Task]) -> Result<()> {
    let tx = conn.transaction().map_err(err)?;
    tx.execute("DELETE FROM tasks", []).map_err(err)?;
    for t in tasks {
        // A backup is a file from outside: check every field we rely on.
        parse_day(&t.due_date)?;
        for stamp in std::iter::once(&t.created_at).chain(t.done_at.iter()) {
            chrono::DateTime::parse_from_rfc3339(stamp)
                .map_err(|e| format!("invalid date {stamp:?}: {e}"))?;
        }
        tx.execute(
            "INSERT INTO tasks (id, title, due_date, position, done_at, created_at, carried, priority, due_time)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                t.id,
                clean_title(&t.title)?,
                t.due_date,
                t.position,
                t.done_at,
                t.created_at,
                t.carried.max(0),
                t.priority.clamp(0, PRIORITY_MAX),
                clean_time(t.due_time.as_deref())?
            ],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    const NOW: &str = "2026-12-15T10:00:00+01:00";

    fn d(s: &str) -> NaiveDate {
        parse_day(s).unwrap()
    }

    #[test]
    fn times_are_checked_and_found_in_a_window() {
        let db = Db::memory();
        let conn = db.lock();
        assert!(add_full(&conn, "bad", d("2026-12-15"), Some("25:00"), 0, NOW).is_err());
        let a = add_full(&conn, "standup", d("2026-12-15"), Some("9:30"), 0, NOW).unwrap();
        assert_eq!(a.due_time.as_deref(), Some("09:30"));
        add_full(&conn, "lunch", d("2026-12-15"), Some("12:00"), 0, NOW).unwrap();
        add_full(&conn, "tomorrow", d("2026-12-16"), Some("09:30"), 0, NOW).unwrap();
        let hits = timed_between(&conn, d("2026-12-15"), "09:29", "09:30").unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "standup");
        assert!(timed_between(&conn, d("2026-12-15"), "09:30", "11:59")
            .unwrap()
            .is_empty());
        assert_eq!(set_time(&conn, a.id, None).unwrap().due_time, None);
    }

    #[test]
    fn priority_defaults_to_none_and_is_clamped() {
        let db = Db::memory();
        let conn = db.lock();
        let t = add(&conn, "plain", d("2026-12-15"), NOW).unwrap();
        assert_eq!(t.priority, 0);
        assert_eq!(set_priority(&conn, t.id, 3).unwrap().priority, 3);
        assert_eq!(set_priority(&conn, t.id, 9).unwrap().priority, 3);
        assert_eq!(set_priority(&conn, t.id, -1).unwrap().priority, 0);
        let h = add_full(&conn, "urgent", d("2026-12-15"), None, 3, NOW).unwrap();
        assert_eq!(h.priority, 3);
    }

    #[test]
    fn import_rejects_malformed_tasks() {
        let db = Db::memory();
        let mut conn = db.lock();
        let good = add(&conn, "keep me", d("2026-12-15"), NOW).unwrap();

        let mut bad = good.clone();
        bad.done_at = Some("yesterday-ish".into());
        assert!(replace_all(&mut conn, &[bad]).is_err());

        let mut bad = good.clone();
        bad.due_date = "2026-13-45".into();
        assert!(replace_all(&mut conn, &[bad]).is_err());

        // A failed import leaves the data untouched.
        assert_eq!(all(&conn).unwrap().len(), 1);

        let mut ok = good.clone();
        ok.carried = -3;
        replace_all(&mut conn, &[ok]).unwrap();
        assert_eq!(all(&conn).unwrap()[0].carried, 0);
    }

    #[test]
    fn lists_tasks_done_on_a_day() {
        let db = Db::memory();
        let conn = db.lock();
        let a = add(&conn, "done today", d("2026-12-15"), NOW).unwrap();
        let b = add(&conn, "done yesterday", d("2026-12-14"), NOW).unwrap();
        add(&conn, "still open", d("2026-12-15"), NOW).unwrap();
        complete(&conn, a.id, "2026-12-15T11:00:00+01:00").unwrap();
        complete(&conn, b.id, "2026-12-14T18:00:00+01:00").unwrap();

        let done = done_on(&conn, d("2026-12-15")).unwrap();
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].title, "done today");
    }

    #[test]
    fn only_today_is_listed_and_counted() {
        let db = Db::memory();
        let conn = db.lock();
        add(&conn, "today 1", d("2026-12-15"), NOW).unwrap();
        add(&conn, "today 2", d("2026-12-15"), NOW).unwrap();
        add(&conn, "tomorrow", d("2026-12-16"), NOW).unwrap();
        add(&conn, "yesterday", d("2026-12-14"), NOW).unwrap();

        let list = today(&conn, d("2026-12-15")).unwrap();
        assert_eq!(
            list.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(),
            ["today 1", "today 2"]
        );
        assert_eq!(count_today(&conn, d("2026-12-15")).unwrap(), 2);
        assert_eq!(upcoming(&conn, d("2026-12-15")).unwrap().len(), 1);
        assert_eq!(overdue(&conn, d("2026-12-15")).unwrap().len(), 1);
    }

    #[test]
    fn completing_hides_and_reopening_restores() {
        let db = Db::memory();
        let conn = db.lock();
        let t = add(&conn, "write tests", d("2026-12-15"), NOW).unwrap();
        add(&conn, "second", d("2026-12-15"), NOW).unwrap();
        complete(&conn, t.id, NOW).unwrap();
        assert_eq!(count_today(&conn, d("2026-12-15")).unwrap(), 1);
        assert_eq!(total_today(&conn, d("2026-12-15")).unwrap(), 2);
        assert_eq!(history(&conn, "", 50).unwrap().len(), 1);
        reopen(&conn, t.id).unwrap();
        assert_eq!(count_today(&conn, d("2026-12-15")).unwrap(), 2);
        assert!(history(&conn, "", 50).unwrap().is_empty());
    }

    #[test]
    fn carry_over_moves_unfinished_tasks_after_todays() {
        let db = Db::memory();
        let mut conn = db.lock();
        add(&conn, "fresh", d("2026-12-15"), NOW).unwrap();
        let late = add(&conn, "late", d("2026-12-13"), NOW).unwrap();
        let done = add(&conn, "done late", d("2026-12-13"), NOW).unwrap();
        complete(&conn, done.id, NOW).unwrap();
        add(&conn, "future", d("2026-12-20"), NOW).unwrap();

        let moved = carry_over(&mut conn, d("2026-12-15")).unwrap();
        assert_eq!(moved, 1);
        let list = today(&conn, d("2026-12-15")).unwrap();
        assert_eq!(
            list.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(),
            ["fresh", "late"]
        );
        assert_eq!(get(&conn, late.id).unwrap().carried, 1);
        assert_eq!(
            get(&conn, done.id).unwrap().due_date,
            "2026-12-13",
            "done tasks stay put"
        );
        assert_eq!(
            carry_over(&mut conn, d("2026-12-15")).unwrap(),
            0,
            "idempotent"
        );
    }

    #[test]
    fn history_search_and_redo() {
        let db = Db::memory();
        let conn = db.lock();
        let a = add(&conn, "Call the bank", d("2026-12-10"), NOW).unwrap();
        let b = add(&conn, "Buy 100% juice", d("2026-12-10"), NOW).unwrap();
        complete(&conn, a.id, "2026-12-10T09:00:00+01:00").unwrap();
        complete(&conn, b.id, "2026-12-10T10:00:00+01:00").unwrap();

        assert_eq!(history(&conn, "bank", 50).unwrap().len(), 1);
        assert_eq!(history(&conn, "100%", 50).unwrap().len(), 1);
        assert_eq!(
            history(&conn, "", 50).unwrap()[0].id,
            b.id,
            "most recent first"
        );

        let copy = redo(&conn, a.id, d("2026-12-15"), NOW).unwrap();
        assert_eq!(copy.title, "Call the bank");
        assert_eq!(copy.due_date, "2026-12-15");
        assert_eq!(history(&conn, "", 50).unwrap().len(), 2, "history kept");
    }

    #[test]
    fn reorder_and_reschedule() {
        let db = Db::memory();
        let mut conn = db.lock();
        let a = add(&conn, "a", d("2026-12-15"), NOW).unwrap();
        let b = add(&conn, "b", d("2026-12-15"), NOW).unwrap();
        let c = add(&conn, "c", d("2026-12-15"), NOW).unwrap();
        reorder(&mut conn, &[c.id, a.id, b.id]).unwrap();
        let titles: Vec<_> = today(&conn, d("2026-12-15"))
            .unwrap()
            .into_iter()
            .map(|t| t.title)
            .collect();
        assert_eq!(titles, ["c", "a", "b"]);

        reschedule(&conn, c.id, d("2026-12-16")).unwrap();
        assert_eq!(count_today(&conn, d("2026-12-15")).unwrap(), 2);
        assert_eq!(upcoming(&conn, d("2026-12-15")).unwrap()[0].id, c.id);
    }

    #[test]
    fn rejects_empty_titles_and_bad_dates() {
        let db = Db::memory();
        let conn = db.lock();
        assert!(add(&conn, "   ", d("2026-12-15"), NOW).is_err());
        assert!(parse_day("15/12/2026").is_err());
    }
}
