use tauri::{AppHandle, State};

use crate::db::queries::{playtime_analytics, sessions};
use crate::error::AppResult;
use crate::models::playtime::{
    ActiveSessionSnapshot, ImportPlatformPlaytimeInput, PlaySessionRecord, PlaytimeAnalytics,
    RecoveredSessionsReport,
};
use crate::state::AppState;

#[tauri::command]
pub fn get_active_sessions(state: State<'_, AppState>) -> Vec<ActiveSessionSnapshot> {
    state.playtime_tracker.active_snapshots()
}

#[tauri::command]
pub fn get_boot_recovery_report(state: State<'_, AppState>) -> RecoveredSessionsReport {
    state.recovered_on_boot.clone()
}

#[tauri::command]
pub fn list_game_sessions(
    state: State<'_, AppState>,
    game_id: String,
    limit: Option<i64>,
) -> AppResult<Vec<PlaySessionRecord>> {
    state
        .db
        .with_conn(|conn| sessions::list_game_sessions(conn, &game_id, limit.unwrap_or(50)))
}

#[tauri::command]
pub fn list_recent_sessions(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> AppResult<Vec<PlaySessionRecord>> {
    state
        .db
        .with_conn(|conn| sessions::list_recent_sessions(conn, limit.unwrap_or(50)))
}

#[tauri::command]
pub fn get_playtime_analytics(
    state: State<'_, AppState>,
    period: String,
) -> AppResult<PlaytimeAnalytics> {
    state
        .db
        .with_conn(|conn| playtime_analytics::get_playtime_analytics(conn, &period))
}

#[tauri::command]
pub fn import_platform_playtime(
    state: State<'_, AppState>,
    input: ImportPlatformPlaytimeInput,
) -> AppResult<i64> {
    state
        .db
        .with_conn(|conn| playtime_analytics::import_platform_playtime(conn, &input))
}

#[tauri::command]
pub fn stop_tracked_session(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<i64> {
    state
        .playtime_tracker
        .stop_session_manually(&state.db, &game_id, Some(&app_handle))
}
