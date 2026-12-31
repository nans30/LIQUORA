use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::playtime::{PlaySessionRecord, RecoveredSessionsReport};

pub fn start_session(
    conn: &Connection,
    game_id: &str,
    launch_origin: &str,
    process_name: &str,
    process_id: u32,
) -> AppResult<String> {
    // Anti-double-counting: reuse already-open session if present
    let existing: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT id FROM play_sessions WHERE game_id = ?1 AND ended_at IS NULL LIMIT 1",
        params![game_id],
        |row| row.get(0),
    );
    if let Ok(existing_id) = existing {
        return Ok(existing_id);
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO play_sessions (
            id, game_id, started_at, heartbeat_at, duration_seconds,
            launch_origin, source, process_name, process_id, crashed, recovered
        ) VALUES (?1, ?2, ?3, ?3, 0, ?4, 'local', ?5, ?6, 0, 0)",
        params![
            id,
            game_id,
            now,
            launch_origin,
            process_name,
            i64::from(process_id)
        ],
    )?;

    conn.execute(
        "UPDATE games SET last_played_at = ?1, updated_at = ?1 WHERE id = ?2",
        params![now, game_id],
    )?;

    Ok(id)
}

pub fn update_session_heartbeat(
    conn: &Connection,
    session_id: &str,
    elapsed_seconds: i64,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE play_sessions
         SET heartbeat_at = ?1, duration_seconds = ?2
         WHERE id = ?3 AND ended_at IS NULL",
        params![now, elapsed_seconds.max(0), session_id],
    )?;
    Ok(())
}

pub fn finish_session(
    conn: &Connection,
    session_id: &str,
    duration_seconds: i64,
    crashed: bool,
    exit_code: Option<i32>,
) -> AppResult<i64> {
    let tx = conn.unchecked_transaction()?;

    // Ensure session is still open to strictly prevent double counting
    let open_game: Result<String, rusqlite::Error> = tx.query_row(
        "SELECT game_id FROM play_sessions WHERE id = ?1 AND ended_at IS NULL",
        params![session_id],
        |row| row.get(0),
    );

    let game_id = match open_game {
        Ok(gid) => gid,
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            return Ok(0);
        }
        Err(err) => return Err(AppError::Database(err)),
    };

    let safe_duration = duration_seconds.max(0);
    let now = Utc::now().to_rfc3339();

    tx.execute(
        "UPDATE play_sessions
         SET ended_at = ?1,
             heartbeat_at = ?1,
             duration_seconds = ?2,
             crashed = ?3,
             exit_code = ?4
         WHERE id = ?5 AND ended_at IS NULL",
        params![
            now,
            safe_duration,
            if crashed { 1 } else { 0 },
            exit_code,
            session_id
        ],
    )?;

    tx.execute(
        "UPDATE games
         SET local_playtime_seconds = local_playtime_seconds + ?1,
             last_played_at = ?2,
             updated_at = ?2
         WHERE id = ?3",
        params![safe_duration, now, game_id],
    )?;

    tx.commit()?;
    Ok(safe_duration)
}

pub fn recover_orphaned_sessions(conn: &Connection) -> AppResult<RecoveredSessionsReport> {
    let mut stmt = conn.prepare(
        "SELECT id, game_id, started_at, heartbeat_at, duration_seconds
         FROM play_sessions
         WHERE ended_at IS NULL",
    )?;

    let orphans: Vec<(String, String, String, Option<String>, i64)> = stmt
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(stmt);

    let mut report = RecoveredSessionsReport {
        recovered_count: 0,
        total_recovered_seconds: 0,
    };

    if orphans.is_empty() {
        return Ok(report);
    }

    let tx = conn.unchecked_transaction()?;
    for (session_id, game_id, started_at, heartbeat_at, recorded_duration) in orphans {
        let ended_ts = heartbeat_at.unwrap_or_else(|| started_at.clone());
        let computed = compute_seconds_between(&started_at, &ended_ts);
        let final_duration = computed.max(recorded_duration).max(0);

        tx.execute(
            "UPDATE play_sessions
             SET ended_at = ?1,
                 duration_seconds = ?2,
                 recovered = 1
             WHERE id = ?3 AND ended_at IS NULL",
            params![ended_ts, final_duration, session_id],
        )?;

        tx.execute(
            "UPDATE games
             SET local_playtime_seconds = local_playtime_seconds + ?1,
                 updated_at = ?2
             WHERE id = ?3",
            params![final_duration, ended_ts, game_id],
        )?;

        report.recovered_count += 1;
        report.total_recovered_seconds += final_duration;
    }
    tx.commit()?;

    Ok(report)
}

pub fn list_game_sessions(
    conn: &Connection,
    game_id: &str,
    limit: i64,
) -> AppResult<Vec<PlaySessionRecord>> {
    let mut stmt = conn.prepare(
        "SELECT
            s.id, s.game_id, g.title, g.platform,
            s.started_at, s.ended_at, s.heartbeat_at, s.duration_seconds,
            s.launch_origin, s.source, s.process_name, s.process_id,
            s.crashed, s.recovered
         FROM play_sessions s
         INNER JOIN games g ON g.id = s.game_id
         WHERE s.game_id = ?1
         ORDER BY s.started_at DESC
         LIMIT ?2",
    )?;

    let rows = stmt.query_map(params![game_id, limit.clamp(1, 200)], map_session_row)?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn list_recent_sessions(conn: &Connection, limit: i64) -> AppResult<Vec<PlaySessionRecord>> {
    let mut stmt = conn.prepare(
        "SELECT
            s.id, s.game_id, g.title, g.platform,
            s.started_at, s.ended_at, s.heartbeat_at, s.duration_seconds,
            s.launch_origin, s.source, s.process_name, s.process_id,
            s.crashed, s.recovered
         FROM play_sessions s
         INNER JOIN games g ON g.id = s.game_id
         ORDER BY s.started_at DESC
         LIMIT ?1",
    )?;

    let rows = stmt.query_map(params![limit.clamp(1, 200)], map_session_row)?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

fn map_session_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PlaySessionRecord> {
    let pid_opt: Option<i64> = row.get(11)?;
    Ok(PlaySessionRecord {
        id: row.get(0)?,
        game_id: row.get(1)?,
        game_title: row.get(2)?,
        platform: row.get(3)?,
        started_at: row.get(4)?,
        ended_at: row.get(5)?,
        heartbeat_at: row.get(6)?,
        duration_seconds: row.get(7)?,
        launch_origin: row.get(8)?,
        source: row.get(9)?,
        process_name: row.get(10)?,
        process_id: pid_opt.and_then(|v| u32::try_from(v).ok()),
        crashed: row.get::<_, i64>(12)? == 1,
        recovered: row.get::<_, i64>(13)? == 1,
    })
}

fn compute_seconds_between(start_iso: &str, end_iso: &str) -> i64 {
    let Ok(start) = DateTime::parse_from_rfc3339(start_iso) else {
        return 0;
    };
    let Ok(end) = DateTime::parse_from_rfc3339(end_iso) else {
        return 0;
    };
    (end.timestamp() - start.timestamp()).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::{get_game_by_id, insert_game};
    use crate::db::Database;
    use crate::models::game::NewGameInput;

    fn add_test_game(db: &Database, title: &str) -> String {
        db.with_conn(|conn| {
            insert_game(
                conn,
                &NewGameInput {
                    title: title.to_string(),
                    platform: "local".to_string(),
                    platform_app_id: None,
                    executable_path: Some(format!("D:\\Games\\{title}\\game.exe")),
                    install_dir: Some(format!("D:\\Games\\{title}")),
                    launch_args: None,
                    emulator_profile_id: None,
                    rom_path: None,
                    launch_uri: None,
                    game_size_bytes: None,
                    description: None,
                    developer: None,
                    publisher: None,
                    release_date: None,
                    release_year: None,
                    genres: None,
                    game_version: None,
                    save_game_dir: None,
                    cover_path: None,
                    banner_path: None,
                    logo_path: None,
                },
            )
        })
        .expect("insert game")
        .id
    }

    #[test]
    fn session_lifecycle_prevents_double_counting_and_recovers_orphans() {
        let db = Database::open_in_memory().expect("db");
        let gid = add_test_game(&db, "KatanaZero");

        let s1 = db
            .with_conn(|conn| start_session(conn, &gid, "liquora", "KatanaZero.exe", 4242))
            .expect("start s1");
        // Calling start again while open returns the exact same session ID (anti-double-count)
        let s1_dup = db
            .with_conn(|conn| start_session(conn, &gid, "external", "KatanaZero.exe", 4242))
            .expect("start dup");
        assert_eq!(s1, s1_dup);

        db.with_conn(|conn| update_session_heartbeat(conn, &s1, 300))
            .expect("heartbeat");

        let added = db
            .with_conn(|conn| finish_session(conn, &s1, 360, false, Some(0)))
            .expect("finish");
        assert_eq!(added, 360);

        // Finishing again is a no-op (prevents double crediting)
        let second_finish = db
            .with_conn(|conn| finish_session(conn, &s1, 360, false, Some(0)))
            .expect("finish twice");
        assert_eq!(second_finish, 0);

        let game = db
            .with_conn(|conn| get_game_by_id(conn, &gid))
            .expect("get game");
        assert_eq!(game.local_playtime_seconds, 360);

        // Simulate app crash with an open session + heartbeat
        let s2 = db
            .with_conn(|conn| start_session(conn, &gid, "external", "KatanaZero.exe", 9999))
            .expect("start s2");
        db.with_conn(|conn| update_session_heartbeat(conn, &s2, 120))
            .expect("heartbeat s2");

        let report = db
            .with_conn(recover_orphaned_sessions)
            .expect("recover orphans");
        assert_eq!(report.recovered_count, 1);
        assert_eq!(report.total_recovered_seconds, 120);

        let after_recover = db
            .with_conn(|conn| get_game_by_id(conn, &gid))
            .expect("get game after recover");
        assert_eq!(after_recover.local_playtime_seconds, 480);

        let history = db
            .with_conn(|conn| list_game_sessions(conn, &gid, 10))
            .expect("history");
        assert_eq!(history.len(), 2);
        assert!(history.iter().any(|s| s.recovered));
    }
}
