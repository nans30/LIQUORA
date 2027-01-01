use rusqlite::Connection;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::db::migrations::current_schema_version;
use crate::error::AppResult;
use crate::models::system::{LibrarySummary, SystemHealth};
use crate::state::AppState;

pub fn get_library_summary(conn: &Connection) -> AppResult<LibrarySummary> {
    let total_games: i64 =
        conn.query_row("SELECT COUNT(*) FROM games WHERE is_hidden = 0", [], |r| {
            r.get(0)
        })?;
    let installed_games: i64 = conn.query_row(
        "SELECT COUNT(*) FROM games WHERE is_hidden = 0 AND status = 'installed'",
        [],
        |r| r.get(0),
    )?;
    let favorite_games: i64 = conn.query_row(
        "SELECT COUNT(*) FROM games WHERE is_hidden = 0 AND is_favorite = 1",
        [],
        |r| r.get(0),
    )?;
    let total_collections: i64 =
        conn.query_row("SELECT COUNT(*) FROM collections", [], |r| r.get(0))?;
    let total_playtime_seconds: i64 = conn.query_row(
        "SELECT COALESCE(SUM(local_playtime_seconds + platform_playtime_seconds), 0) FROM games",
        [],
        |r| r.get(0),
    )?;
    let total_achievements_unlocked: i64 =
        conn.query_row("SELECT COUNT(*) FROM achievement_unlocks", [], |r| r.get(0))?;
    let total_save_backups: i64 =
        conn.query_row("SELECT COUNT(*) FROM save_backups", [], |r| r.get(0))?;
    let scan_directory_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM scan_directories WHERE enabled = 1",
        [],
        |r| r.get(0),
    )?;

    Ok(LibrarySummary {
        total_games,
        installed_games,
        favorite_games,
        total_collections,
        total_playtime_seconds,
        total_achievements_unlocked,
        total_save_backups,
        scan_directory_count,
    })
}

pub fn get_system_health(conn: &Connection, state: &AppState) -> AppResult<SystemHealth> {
    let schema_version = current_schema_version(conn)?;
    let journal_mode: String = conn.query_row("PRAGMA journal_mode;", [], |r| r.get(0))?;
    let table_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%';",
        [],
        |r| r.get(0),
    )?;

    let database_size_bytes = std::fs::metadata(&state.paths.database_file)
        .map(|m| m.len())
        .unwrap_or(0);

    let pid = Pid::from_u32(std::process::id());
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    let process_memory_bytes = sys.process(pid).map(|p| p.memory()).unwrap_or(0);

    Ok(SystemHealth {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        database_path: state.paths.database_file.display().to_string(),
        database_size_bytes,
        schema_version,
        journal_mode: journal_mode.to_uppercase(),
        startup_ms: state.startup_ms,
        uptime_ms: state.uptime_ms(),
        process_memory_bytes,
        table_count,
        platform_os: std::env::consts::OS.to_string(),
        offline_mode: true,
    })
}
