pub mod migrations;
pub mod queries;

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;
use tracing::info;

use crate::error::{AppError, AppResult};

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open_file(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(path)?;
        configure_connection(&conn)?;
        migrations::run_migrations(&conn)?;
        queries::profile::ensure_default_profile(&conn)?;
        queries::settings::ensure_default_settings(&conn)?;

        info!(db_path = %path.display(), "SQLite database initialized");
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    #[cfg(test)]
    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        configure_connection(&conn)?;
        migrations::run_migrations(&conn)?;
        queries::profile::ensure_default_profile(&conn)?;
        queries::settings::ensure_default_settings(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn with_conn<T, F>(&self, f: F) -> AppResult<T>
    where
        F: FnOnce(&Connection) -> AppResult<T>,
    {
        let guard = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("database mutex poisoned".to_string()))?;
        f(&guard)
    }
}

fn configure_connection(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA foreign_keys = ON;
        PRAGMA temp_store = MEMORY;
        PRAGMA cache_size = -16000;
        PRAGMA busy_timeout = 5000;
        ",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn opens_file_database_and_persists_wal_and_defaults() {
        let dir = tempdir().expect("tempdir");
        let db_path = dir.path().join("liquora.db");

        let db = Database::open_file(&db_path).expect("open file db");
        let (schema_ver, journal_mode, tables) = db
            .with_conn(|conn| {
                let version = migrations::current_schema_version(conn)?;
                let mode: String =
                    conn.query_row("PRAGMA journal_mode;", [], |row| row.get(0))?;
                let count: i64 = conn.query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%';",
                    [],
                    |row| row.get(0),
                )?;
                Ok((version, mode, count))
            })
            .expect("inspect db");

        assert_eq!(schema_ver, 2);
        assert_eq!(journal_mode.to_lowercase(), "wal");
        assert!(tables >= 14);
        assert!(db_path.exists());
    }
}
