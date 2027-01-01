use chrono::Utc;
use rusqlite::{params, Connection};
use tracing::info;

use crate::error::AppResult;

struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_initial_schema",
        sql: include_str!("../../migrations/0001_initial_schema.sql"),
    },
    Migration {
        version: 2,
        name: "0002_emulator_profiles",
        sql: include_str!("../../migrations/0002_emulator_profiles.sql"),
    },
    Migration {
        version: 3,
        name: "0003_playtime_heartbeats",
        sql: include_str!("../../migrations/0003_playtime_heartbeats.sql"),
    },
    Migration {
        version: 4,
        name: "0004_metadata_cache",
        sql: include_str!("../../migrations/0004_metadata_cache.sql"),
    },
    Migration {
        version: 5,
        name: "0005_achievements_ink_memory",
        sql: include_str!("../../migrations/0005_achievements_ink_memory.sql"),
    },
    Migration {
        version: 6,
        name: "0006_ink_hunt",
        sql: include_str!("../../migrations/0006_ink_hunt.sql"),
    },
    Migration {
        version: 7,
        name: "0007_game_account_owner",
        sql: include_str!("../../migrations/0007_game_account_owner.sql"),
    },
];

pub fn run_migrations(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );
        ",
    )?;

    let current_version = current_schema_version(conn)?;

    for migration in MIGRATIONS {
        if migration.version > current_version {
            info!(
                version = migration.version,
                name = migration.name,
                "Applying SQLite migration"
            );

            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(migration.sql)?;
            tx.execute(
                "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
                params![migration.version, migration.name, Utc::now().to_rfc3339()],
            )?;
            tx.commit()?;
        }
    }

    Ok(())
}

pub fn current_schema_version(conn: &Connection) -> AppResult<i64> {
    let version: i64 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;
    Ok(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_idempotent() {
        let conn = Connection::open_in_memory().expect("in-memory sqlite");
        run_migrations(&conn).expect("first migration run");
        run_migrations(&conn).expect("second migration run");

        assert_eq!(current_schema_version(&conn).expect("version"), 7);

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))
            .expect("count");
        assert_eq!(count, 7);
    }
}
