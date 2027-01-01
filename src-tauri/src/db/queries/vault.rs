use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::vault::{SaveBackupRecord, VaultGameEntry, VaultOverview};

pub fn insert_backup_record(
    conn: &Connection,
    game_id: &str,
    label: &str,
    archive_path: &str,
    sha256: &str,
    size_bytes: i64,
) -> AppResult<SaveBackupRecord> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO save_backups (id, game_id, label, archive_path, sha256, size_bytes, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![id, game_id, label.trim(), archive_path, sha256, size_bytes, now],
    )?;
    get_backup_by_id(conn, &id)
}

pub fn get_backup_by_id(conn: &Connection, id: &str) -> AppResult<SaveBackupRecord> {
    let res = conn.query_row(
        "SELECT b.id, b.game_id, g.title, g.platform, b.label, b.archive_path, b.sha256, b.size_bytes, b.created_at
         FROM save_backups b
         INNER JOIN games g ON g.id = b.game_id
         WHERE b.id = ?1",
        params![id],
        map_backup_row,
    );
    match res {
        Ok(rec) => Ok(rec),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            Err(AppError::NotFound(format!("save backup '{id}' not found")))
        }
        Err(err) => Err(AppError::Database(err)),
    }
}

pub fn list_backups(
    conn: &Connection,
    game_id: Option<&str>,
) -> AppResult<Vec<SaveBackupRecord>> {
    let map_all = |stmt: &mut rusqlite::Statement<'_>,
                   p: &[&dyn rusqlite::ToSql]|
     -> AppResult<Vec<SaveBackupRecord>> {
        let rows = stmt.query_map(p, map_backup_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    };

    if let Some(gid) = game_id.filter(|s| !s.trim().is_empty() && *s != "all") {
        let mut stmt = conn.prepare(
            "SELECT b.id, b.game_id, g.title, g.platform, b.label, b.archive_path, b.sha256, b.size_bytes, b.created_at
             FROM save_backups b
             INNER JOIN games g ON g.id = b.game_id
             WHERE b.game_id = ?1
             ORDER BY b.created_at DESC",
        )?;
        map_all(&mut stmt, &[&gid])
    } else {
        let mut stmt = conn.prepare(
            "SELECT b.id, b.game_id, g.title, g.platform, b.label, b.archive_path, b.sha256, b.size_bytes, b.created_at
             FROM save_backups b
             INNER JOIN games g ON g.id = b.game_id
             ORDER BY b.created_at DESC
             LIMIT 200",
        )?;
        map_all(&mut stmt, &[])
    }
}

pub fn delete_backup_record(conn: &Connection, id: &str) -> AppResult<SaveBackupRecord> {
    let rec = get_backup_by_id(conn, id)?;
    conn.execute("DELETE FROM save_backups WHERE id = ?1", params![id])?;
    Ok(rec)
}

pub fn set_game_save_dir(conn: &Connection, game_id: &str, save_dir: &str) -> AppResult<()> {
    let trimmed = save_dir.trim();
    let val = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    };
    let now = Utc::now().to_rfc3339();
    let affected = conn.execute(
        "UPDATE games SET save_game_dir = ?1, updated_at = ?2 WHERE id = ?3",
        params![val, now, game_id],
    )?;
    if affected == 0 {
        return Err(AppError::NotFound(format!("game '{game_id}' not found")));
    }
    Ok(())
}

pub fn get_vault_overview(conn: &Connection, vault_dir: &Path) -> AppResult<VaultOverview> {
    let (total_backups, total_size_bytes, protected_games_count): (i64, i64, i64) = conn
        .query_row(
            "SELECT COUNT(*), COALESCE(SUM(size_bytes), 0), COUNT(DISTINCT game_id)
             FROM save_backups",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;

    let mut game_stmt = conn.prepare(
        "SELECT
            g.id,
            g.title,
            g.platform,
            g.save_game_dir,
            COUNT(b.id) AS backup_count,
            COALESCE(SUM(b.size_bytes), 0) AS total_bytes,
            MAX(b.created_at) AS latest_at
         FROM games g
         LEFT JOIN save_backups b ON b.game_id = g.id
         WHERE g.is_hidden = 0
         GROUP BY g.id
         ORDER BY backup_count DESC, (g.save_game_dir IS NOT NULL AND g.save_game_dir != '') DESC, g.sort_title COLLATE NOCASE ASC",
    )?;
    let games = game_stmt
        .query_map([], |row| {
            Ok(VaultGameEntry {
                game_id: row.get(0)?,
                title: row.get(1)?,
                platform: row.get(2)?,
                save_game_dir: row.get(3)?,
                backup_count: row.get(4)?,
                total_backup_bytes: row.get(5)?,
                latest_backup_at: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    drop(game_stmt);

    let backups = list_backups(conn, None)?;

    Ok(VaultOverview {
        vault_dir: vault_dir.to_string_lossy().to_string(),
        total_backups,
        total_size_bytes,
        protected_games_count,
        games,
        backups,
    })
}

fn map_backup_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SaveBackupRecord> {
    let archive_path: String = row.get(5)?;
    let archive_exists = Path::new(&archive_path).exists();
    Ok(SaveBackupRecord {
        id: row.get(0)?,
        game_id: row.get(1)?,
        game_title: row.get(2)?,
        platform: row.get(3)?,
        label: row.get(4)?,
        archive_path,
        sha256: row.get(6)?,
        size_bytes: row.get(7)?,
        created_at: row.get(8)?,
        archive_exists,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::insert_game;
    use crate::db::Database;
    use crate::models::game::NewGameInput;
    use tempfile::tempdir;

    #[test]
    fn save_backups_ledger_crud_and_overview_work() {
        let dir = tempdir().expect("tmp");
        let db = Database::open_in_memory().expect("db");

        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Subnautica".to_string(),
                        platform: "steam".to_string(),
                        platform_app_id: Some("264710".to_string()),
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
            .expect("insert game");

        db.with_conn(|conn| set_game_save_dir(conn, &game.id, "C:\\Saves\\Subnautica"))
            .expect("set save dir");

        let rec = db
            .with_conn(|conn| {
                insert_backup_record(
                    conn,
                    &game.id,
                    "Pre-Boss Save",
                    "D:\\vault\\sub.zip",
                    "deadbeef",
                    2048,
                )
            })
            .expect("insert backup");
        assert_eq!(rec.label, "Pre-Boss Save");

        let overview = db
            .with_conn(|conn| get_vault_overview(conn, dir.path()))
            .expect("overview");
        assert_eq!(overview.total_backups, 1);
        assert_eq!(overview.total_size_bytes, 2048);
        assert_eq!(overview.protected_games_count, 1);
        assert_eq!(
            overview.games[0].save_game_dir.as_deref(),
            Some("C:\\Saves\\Subnautica")
        );

        db.with_conn(|conn| delete_backup_record(conn, &rec.id))
            .expect("delete");
        assert!(db
            .with_conn(|conn| list_backups(conn, Some(&game.id)))
            .expect("list")
            .is_empty());
    }
}
