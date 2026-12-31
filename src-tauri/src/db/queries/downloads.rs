use chrono::{Duration, Utc};
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::metadata::{DownloadJobRecord, DownloadsOverview};

pub fn enqueue_job(
    conn: &Connection,
    game_id: Option<&str>,
    job_type: &str,
    provider: &str,
) -> AppResult<Option<DownloadJobRecord>> {
    if let Some(gid) = game_id {
        let active_exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM download_jobs
             WHERE game_id = ?1 AND job_type = ?2 AND status IN ('queued', 'running', 'paused')",
            params![gid, job_type],
            |r| r.get(0),
        )?;
        if active_exists > 0 {
            return Ok(None);
        }
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO download_jobs (id, game_id, job_type, provider, status, progress, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'queued', 0.0, ?5, ?5)",
        params![id, game_id, job_type, provider, now],
    )?;

    get_job_by_id(conn, &id).map(Some)
}

pub fn reset_interrupted_running_jobs(conn: &Connection) -> AppResult<usize> {
    let now = Utc::now().to_rfc3339();
    let affected = conn.execute(
        "UPDATE download_jobs SET status = 'queued', progress = 0.0, updated_at = ?1 WHERE status = 'running'",
        params![now],
    )?;
    Ok(affected)
}

pub fn claim_next_queued_job(conn: &Connection) -> AppResult<Option<DownloadJobRecord>> {
    let next_id: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT id FROM download_jobs WHERE status = 'queued' ORDER BY created_at ASC LIMIT 1",
        [],
        |r| r.get(0),
    );

    let id = match next_id {
        Ok(id) => id,
        Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None),
        Err(err) => return Err(AppError::Database(err)),
    };

    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE download_jobs SET status = 'running', progress = 0.1, error_message = NULL, updated_at = ?1 WHERE id = ?2",
        params![now, id],
    )?;

    get_job_by_id(conn, &id).map(Some)
}

pub fn update_job_progress(conn: &Connection, id: &str, progress: f64) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE download_jobs SET progress = ?1, updated_at = ?2 WHERE id = ?3 AND status = 'running'",
        params![progress.clamp(0.0, 1.0), now, id],
    )?;
    Ok(())
}

pub fn complete_job(conn: &Connection, id: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE download_jobs SET status = 'completed', progress = 1.0, error_message = NULL, updated_at = ?1 WHERE id = ?2",
        params![now, id],
    )?;
    Ok(())
}

pub fn fail_job(conn: &Connection, id: &str, error_message: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE download_jobs SET status = 'failed', error_message = ?1, updated_at = ?2 WHERE id = ?3",
        params![error_message, now, id],
    )?;
    Ok(())
}

pub fn set_job_status(conn: &Connection, id: &str, status: &str) -> AppResult<DownloadJobRecord> {
    let now = Utc::now().to_rfc3339();
    let affected = conn.execute(
        "UPDATE download_jobs
         SET status = ?1,
             progress = CASE WHEN ?1 = 'queued' THEN 0.0 ELSE progress END,
             error_message = CASE WHEN ?1 = 'queued' THEN NULL ELSE error_message END,
             updated_at = ?2
         WHERE id = ?3",
        params![status, now, id],
    )?;
    if affected == 0 {
        return Err(AppError::NotFound(format!("download job '{id}' not found")));
    }
    get_job_by_id(conn, id)
}

pub fn clear_download_history(conn: &Connection) -> AppResult<usize> {
    let affected = conn.execute(
        "DELETE FROM download_jobs WHERE status IN ('completed', 'failed', 'cancelled')",
        [],
    )?;
    Ok(affected)
}

pub fn list_downloads_overview(
    conn: &Connection,
    queue_paused: bool,
) -> AppResult<DownloadsOverview> {
    let mut active_stmt = conn.prepare(
        "SELECT j.id, j.game_id, g.title, j.job_type, j.provider, j.status, j.progress, j.error_message, j.created_at, j.updated_at
         FROM download_jobs j
         LEFT JOIN games g ON g.id = j.game_id
         WHERE j.status IN ('running', 'queued', 'paused')
         ORDER BY CASE j.status WHEN 'running' THEN 0 WHEN 'queued' THEN 1 ELSE 2 END, j.created_at ASC",
    )?;
    let active_jobs = active_stmt
        .query_map([], map_job_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut history_stmt = conn.prepare(
        "SELECT j.id, j.game_id, g.title, j.job_type, j.provider, j.status, j.progress, j.error_message, j.created_at, j.updated_at
         FROM download_jobs j
         LEFT JOIN games g ON g.id = j.game_id
         WHERE j.status IN ('completed', 'failed', 'cancelled')
         ORDER BY j.updated_at DESC
         LIMIT 80",
    )?;
    let history_jobs = history_stmt
        .query_map([], map_job_row)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(DownloadsOverview {
        queue_paused,
        active_jobs,
        history_jobs,
    })
}

pub fn get_cached_payload(conn: &Connection, cache_key: &str) -> AppResult<Option<String>> {
    let now = Utc::now().to_rfc3339();
    let result: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT payload_json FROM metadata_cache WHERE cache_key = ?1 AND expires_at > ?2",
        params![cache_key, now],
        |row| row.get(0),
    );

    match result {
        Ok(payload) => Ok(Some(payload)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(err) => Err(AppError::Database(err)),
    }
}

pub fn put_cached_payload(
    conn: &Connection,
    cache_key: &str,
    provider: &str,
    payload_json: &str,
    ttl_hours: i64,
) -> AppResult<()> {
    let now = Utc::now();
    let expires = now + Duration::hours(ttl_hours.max(1));
    conn.execute(
        "INSERT INTO metadata_cache (cache_key, provider, payload_json, fetched_at, expires_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(cache_key) DO UPDATE SET
            payload_json = excluded.payload_json,
            fetched_at = excluded.fetched_at,
            expires_at = excluded.expires_at",
        params![
            cache_key,
            provider,
            payload_json,
            now.to_rfc3339(),
            expires.to_rfc3339()
        ],
    )?;
    Ok(())
}

fn get_job_by_id(conn: &Connection, id: &str) -> AppResult<DownloadJobRecord> {
    conn.query_row(
        "SELECT j.id, j.game_id, g.title, j.job_type, j.provider, j.status, j.progress, j.error_message, j.created_at, j.updated_at
         FROM download_jobs j
         LEFT JOIN games g ON g.id = j.game_id
         WHERE j.id = ?1",
        params![id],
        map_job_row,
    )
    .map_err(|err| match err {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("download job '{id}' not found"))
        }
        other => AppError::Database(other),
    })
}

fn map_job_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DownloadJobRecord> {
    Ok(DownloadJobRecord {
        id: row.get(0)?,
        game_id: row.get(1)?,
        game_title: row.get(2)?,
        job_type: row.get(3)?,
        provider: row.get(4)?,
        status: row.get(5)?,
        progress: row.get(6)?,
        error_message: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::insert_game;
    use crate::db::Database;
    use crate::models::game::NewGameInput;

    #[test]
    fn download_queue_lifecycle_and_metadata_cache_work() {
        let db = Database::open_in_memory().expect("db");
        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Ori".to_string(),
                        platform: "steam".to_string(),
                        platform_app_id: Some("261570".to_string()),
                        executable_path: None,
                        install_dir: None,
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
            .expect("insert");

        let j1 = db
            .with_conn(|conn| enqueue_job(conn, Some(&game.id), "metadata", "auto"))
            .expect("enqueue")
            .expect("created");
        // Duplicate active job for same game & type is skipped
        let j1_dup = db
            .with_conn(|conn| enqueue_job(conn, Some(&game.id), "metadata", "auto"))
            .expect("dup enqueue");
        assert!(j1_dup.is_none());

        let paused = db
            .with_conn(|conn| set_job_status(conn, &j1.id, "paused"))
            .expect("pause");
        assert_eq!(paused.status, "paused");

        db.with_conn(|conn| set_job_status(conn, &j1.id, "queued"))
            .expect("resume");

        let claimed = db
            .with_conn(claim_next_queued_job)
            .expect("claim")
            .expect("job");
        assert_eq!(claimed.status, "running");

        db.with_conn(|conn| complete_job(conn, &claimed.id))
            .expect("complete");
        let overview = db
            .with_conn(|conn| list_downloads_overview(conn, false))
            .expect("overview");
        assert!(overview.active_jobs.is_empty());
        assert_eq!(overview.history_jobs.len(), 1);
        assert_eq!(overview.history_jobs[0].status, "completed");

        db.with_conn(|conn| {
            put_cached_payload(conn, "steam:261570", "steam", r#"{"ok":true}"#, 24)
        })
        .expect("put cache");
        let hit = db
            .with_conn(|conn| get_cached_payload(conn, "steam:261570"))
            .expect("get cache");
        assert_eq!(hit.as_deref(), Some(r#"{"ok":true}"#));
    }
}
