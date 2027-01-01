use std::path::Path;

use tauri::State;

use crate::db::queries::vault as vault_repo;
use crate::error::AppResult;
use crate::models::vault::{
    BackupVerifyResult, LibraryBackupExportReport, LibraryBackupImportReport,
    ResolvedSavePathCandidate, RestoreBackupReport, SaveBackupRecord, VaultOverview,
};
use crate::services::vault::{archiver, library_backup, resolver};
use crate::state::AppState;

#[tauri::command]
pub fn get_vault_overview(state: State<'_, AppState>) -> AppResult<VaultOverview> {
    let vault_dir = archiver::vault_dir_from_data_dir(&state.paths.data_dir);
    state
        .db
        .with_conn(|conn| vault_repo::get_vault_overview(conn, &vault_dir))
}

#[tauri::command]
pub async fn resolve_game_save_paths(
    state: State<'_, AppState>,
    game_id: String,
    include_pcgamingwiki: Option<bool>,
) -> AppResult<Vec<ResolvedSavePathCandidate>> {
    resolver::resolve_save_paths_for_game(&state.db, &game_id, include_pcgamingwiki.unwrap_or(true))
        .await
}

#[tauri::command]
pub fn set_game_save_dir(
    state: State<'_, AppState>,
    game_id: String,
    save_dir: String,
) -> AppResult<()> {
    state
        .db
        .with_conn(|conn| vault_repo::set_game_save_dir(conn, &game_id, &save_dir))
}

#[tauri::command]
pub fn create_save_backup(
    state: State<'_, AppState>,
    game_id: String,
    label: Option<String>,
) -> AppResult<SaveBackupRecord> {
    state.db.with_conn(|conn| {
        archiver::create_save_backup(conn, &state.paths.data_dir, &game_id, label.as_deref())
    })
}

#[tauri::command]
pub fn verify_save_backup(
    state: State<'_, AppState>,
    backup_id: String,
) -> AppResult<BackupVerifyResult> {
    state
        .db
        .with_conn(|conn| archiver::verify_backup_integrity(conn, &backup_id))
}

#[tauri::command]
pub fn restore_save_backup(
    state: State<'_, AppState>,
    backup_id: String,
) -> AppResult<RestoreBackupReport> {
    state
        .db
        .with_conn(|conn| archiver::restore_save_backup(conn, &state.paths.data_dir, &backup_id))
}

#[tauri::command]
pub fn delete_save_backup(state: State<'_, AppState>, backup_id: String) -> AppResult<()> {
    state
        .db
        .with_conn(|conn| archiver::delete_save_backup(conn, &state.paths.data_dir, &backup_id))
}

#[tauri::command]
pub fn export_full_library(
    state: State<'_, AppState>,
    file_path: String,
) -> AppResult<LibraryBackupExportReport> {
    state.db.with_conn(|conn| {
        library_backup::export_full_library_to_file(conn, Path::new(file_path.trim()))
    })
}

#[tauri::command]
pub fn import_full_library(
    state: State<'_, AppState>,
    file_path: String,
) -> AppResult<LibraryBackupImportReport> {
    state.db.with_conn(|conn| {
        library_backup::import_full_library_from_file(conn, Path::new(file_path.trim()))
    })
}
