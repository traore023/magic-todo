//! Break history: when each break started and how it ended.

use crate::models::{BreakOutcome, BreakRecord};
use chrono::{NaiveDate, NaiveDateTime};
use rusqlite::{params, Connection, Result};

const FMT: &str = "%Y-%m-%dT%H:%M:%S";

/// Records a break that just appeared on screen. Returns its id.
pub fn start(conn: &Connection, at: NaiveDateTime) -> Result<i64> {
    conn.execute(
        "INSERT INTO breaks (started_at) VALUES (?1)",
        params![at.format(FMT).to_string()],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Records how a break ended.
pub fn finish(conn: &Connection, id: i64, at: NaiveDateTime, outcome: BreakOutcome) -> Result<()> {
    conn.execute(
        "UPDATE breaks SET ended_at = ?2, outcome = ?3 WHERE id = ?1",
        params![id, at.format(FMT).to_string(), outcome.as_str()],
    )?;
    Ok(())
}

/// Every break of `day`, oldest first.
pub fn on_day(conn: &Connection, day: NaiveDate) -> Result<Vec<BreakRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, started_at, ended_at, outcome FROM breaks
         WHERE started_at >= ?1 AND started_at < ?2 ORDER BY started_at, id",
    )?;
    let from = day.format("%Y-%m-%d").to_string();
    let to = day.succ_opt().unwrap_or(day).format("%Y-%m-%d").to_string();
    let rows = stmt.query_map(params![from, to], |r| {
        let outcome: Option<String> = r.get(3)?;
        Ok(BreakRecord {
            id: r.get(0)?,
            started_at: r.get(1)?,
            ended_at: r.get(2)?,
            outcome: outcome.as_deref().and_then(BreakOutcome::parse),
        })
    })?;
    rows.collect()
}

/// Number of breaks skipped in a row, most recent first. Snoozes are
/// neutral: they neither break nor extend the streak.
pub fn skipped_streak(history: &[BreakRecord]) -> u32 {
    let mut streak = 0;
    for b in history.iter().rev() {
        match b.outcome {
            Some(BreakOutcome::Skipped) => streak += 1,
            Some(BreakOutcome::Taken) => break,
            Some(BreakOutcome::Snoozed) | None => {}
        }
    }
    streak
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn at(h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 15)
            .unwrap()
            .and_hms_opt(h, m, 0)
            .unwrap()
    }

    #[test]
    fn records_breaks_and_counts_skips() {
        let db = Db::memory();
        let conn = db.lock();
        let day = at(0, 0).date();

        let a = start(&conn, at(10, 0)).unwrap();
        finish(&conn, a, at(10, 5), BreakOutcome::Taken).unwrap();
        let b = start(&conn, at(12, 0)).unwrap();
        finish(&conn, b, at(12, 1), BreakOutcome::Skipped).unwrap();
        let c = start(&conn, at(14, 0)).unwrap();
        finish(&conn, c, at(14, 0), BreakOutcome::Snoozed).unwrap();
        let d = start(&conn, at(14, 5)).unwrap();
        finish(&conn, d, at(14, 6), BreakOutcome::Skipped).unwrap();
        start(&conn, at(16, 0)).unwrap(); // on screen right now

        // Another day is not mixed in.
        let other = NaiveDate::from_ymd_opt(2026, 12, 16)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        start(&conn, other).unwrap();

        let history = on_day(&conn, day).unwrap();
        assert_eq!(history.len(), 5);
        assert_eq!(history[0].outcome, Some(BreakOutcome::Taken));
        assert_eq!(history[0].started_at, "2026-12-15T10:00:00");
        assert_eq!(history[4].outcome, None);
        assert_eq!(skipped_streak(&history), 2);
    }
}
