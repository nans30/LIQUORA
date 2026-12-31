use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::db::queries::games::VALID_PLATFORMS;
use crate::error::{AppError, AppResult};
use crate::models::scanner::{AddScanDirectoryInput, ScanDirectory};

pub fn list_scan_directories(conn: &Connection) -> AppResult<Vec<ScanDirectory>> {
    let mut stmt = conn.prepare(
        "SELECT id, path, platform_hint, recursive, enabled, last_scanned_at, created_at
         FROM scan_directories
         ORDER BY created_at ASC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(ScanDirectory {
            id: row.get(0)?,
            path: row.get(1)?,
            platform_hint: row.get(2)?,
            recursive: row.get::<_, i64>(3)? == 1,
            enabled: row.get::<_, i64>(4)? == 1,
            last_scanned_at: row.get(5)?,
            created_at: row.get(6)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn add_scan_directory(
    conn: &Connection,
    input: &AddScanDirectoryInput,
) -> AppResult<ScanDirectory> {
    let path = input.path.trim();
    if path.is_empty() {
        return Err(AppError::Validation(
            "directory path cannot be empty".to_string(),
        ));
    }

    let platform_hint = input.platform_hint.as_deref().unwrap_or("local").trim();
    if !VALID_PLATFORMS.contains(&platform_hint) {
        return Err(AppError::Validation(format!(
            "unsupported platform hint '{platform_hint}'"
        )));
    }

    let exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM scan_directories WHERE LOWER(path) = LOWER(?1)",
        params![path],
        |r| r.get(0),
    )?;
    if exists > 0 {
        return Err(AppError::Validation(format!(
            "directory '{path}' is already configured"
        )));
    }

    let id = Uuid::new_v4().to_string();
    let recursive = input.recursive.unwrap_or(true);
    let now = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO scan_directories (id, path, platform_hint, recursive, enabled, created_at)
         VALUES (?1, ?2, ?3, ?4, 1, ?5)",
        params![id, path, platform_hint, if recursive { 1 } else { 0 }, now],
    )?;

    Ok(ScanDirectory {
        id,
        path: path.to_string(),
        platform_hint: platform_hint.to_string(),
        recursive,
        enabled: true,
        last_scanned_at: None,
        created_at: now,
    })
}

pub fn toggle_scan_directory(
    conn: &Connection,
    id: &str,
    enabled: bool,
) -> AppResult<ScanDirectory> {
    let affected = conn.execute(
        "UPDATE scan_directories SET enabled = ?1 WHERE id = ?2",
        params![if enabled { 1 } else { 0 }, id],
    )?;
    if affected == 0 {
        return Err(AppError::NotFound(format!(
            "scan directory '{id}' not found"
        )));
    }
    get_scan_directory(conn, id)
}

pub fn touch_directory_scanned(conn: &Connection, id: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE scan_directories SET last_scanned_at = ?1 WHERE id = ?2",
        params![now, id],
    )?;
    Ok(())
}

pub fn delete_scan_directory(conn: &Connection, id: &str) -> AppResult<()> {
    let affected = conn.execute("DELETE FROM scan_directories WHERE id = ?1", params![id])?;
    if affected == 0 {
        return Err(AppError::NotFound(format!(
            "scan directory '{id}' not found"
        )));
    }
    Ok(())
}

fn get_scan_directory(conn: &Connection, id: &str) -> AppResult<ScanDirectory> {
    conn.query_row(
        "SELECT id, path, platform_hint, recursive, enabled, last_scanned_at, created_at
         FROM scan_directories
         WHERE id = ?1",
        params![id],
        |row| {
            Ok(ScanDirectory {
                id: row.get(0)?,
                path: row.get(1)?,
                platform_hint: row.get(2)?,
                recursive: row.get::<_, i64>(3)? == 1,
                enabled: row.get::<_, i64>(4)? == 1,
                last_scanned_at: row.get(5)?,
                created_at: row.get(6)?,
            })
        },
    )
    .map_err(|err| match err {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("scan directory '{id}' not found"))
        }
        other => AppError::Database(other),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    #[test]
    fn scan_directories_crud_and_dedupe_work() {
        let db = Database::open_in_memory().expect("db");

        let dir = db
            .with_conn(|conn| {
                add_scan_directory(
                    conn,
                    &AddScanDirectoryInput {
                        path: "D:\\Games".to_string(),
                        platform_hint: Some("local".to_string()),
                        recursive: Some(true),
                    },
                )
            })
            .expect("add dir");
        assert!(dir.enabled);

        let dup = db
            .with_conn(|conn| {
                add_scan_directory(
                    conn,
                    &AddScanDirectoryInput {
                        path: "d:\\games".to_string(),
                        platform_hint: None,
                        recursive: None,
                    },
                )
            })
            .expect_err("duplicate path must fail");
        assert_eq!(dup.code(), "VALIDATION_ERROR");

        let toggled = db
            .with_conn(|conn| toggle_scan_directory(conn, &dir.id, false))
            .expect("toggle");
        assert!(!toggled.enabled);

        db.with_conn(|conn| delete_scan_directory(conn, &dir.id))
            .expect("delete");
        assert!(db
            .with_conn(list_scan_directories)
            .expect("list")
            .is_empty());
    }
}
