use std::path::Path;

use tauri::{AppHandle, State};

use crate::db::queries::scan_dirs;
use crate::error::AppResult;
use crate::models::scanner::{
    AddScanDirectoryInput, DetectedGameCandidate, ImportCandidateInput, ImportSummary,
    ScanDirectory, VerificationReport,
};
use crate::services::{scanner, verifier};
use crate::state::AppState;

fn refresh_watcher(app_handle: &AppHandle, state: &State<'_, AppState>) {
    if let Ok(dirs) = state.db.with_conn(scan_dirs::list_scan_directories) {
        state.watcher.sync_watches(app_handle.clone(), &dirs);
    }
}

#[tauri::command]
pub fn list_scan_directories(state: State<'_, AppState>) -> AppResult<Vec<ScanDirectory>> {
    state.db.with_conn(scan_dirs::list_scan_directories)
}

#[tauri::command]
pub fn add_scan_directory(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    input: AddScanDirectoryInput,
) -> AppResult<ScanDirectory> {
    let created = state
        .db
        .with_conn(|conn| scan_dirs::add_scan_directory(conn, &input))?;
    refresh_watcher(&app_handle, &state);
    Ok(created)
}

#[tauri::command]
pub fn toggle_scan_directory(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> AppResult<ScanDirectory> {
    let updated = state
        .db
        .with_conn(|conn| scan_dirs::toggle_scan_directory(conn, &id, enabled))?;
    refresh_watcher(&app_handle, &state);
    Ok(updated)
}

#[tauri::command]
pub fn delete_scan_directory(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> AppResult<()> {
    state
        .db
        .with_conn(|conn| scan_dirs::delete_scan_directory(conn, &id))?;
    refresh_watcher(&app_handle, &state);
    Ok(())
}

#[tauri::command]
pub fn scan_single_directory(
    state: State<'_, AppState>,
    path: String,
    platform_hint: Option<String>,
    recursive: Option<bool>,
) -> AppResult<Vec<DetectedGameCandidate>> {
    let platform = platform_hint.unwrap_or_else(|| "local".to_string());
    let rec = recursive.unwrap_or(true);
    state
        .db
        .with_conn(|conn| scanner::scan_directory_for_games(conn, Path::new(&path), &platform, rec))
}

#[tauri::command]
pub fn scan_all_directories(state: State<'_, AppState>) -> AppResult<Vec<DetectedGameCandidate>> {
    let dirs = state.db.with_conn(scan_dirs::list_scan_directories)?;
    let mut all = Vec::new();
    for dir in dirs.into_iter().filter(|d| d.enabled) {
        let p = Path::new(&dir.path);
        if !p.exists() || !p.is_dir() {
            continue;
        }
        let mut found = state.db.with_conn(|conn| {
            let res =
                scanner::scan_directory_for_games(conn, p, &dir.platform_hint, dir.recursive)?;
            scan_dirs::touch_directory_scanned(conn, &dir.id)?;
            Ok(res)
        })?;
        all.append(&mut found);
    }

    all.sort_by(|a, b| {
        a.suggested_title
            .to_lowercase()
            .cmp(&b.suggested_title.to_lowercase())
    });
    Ok(all)
}

#[tauri::command]
pub fn import_detected_games(
    state: State<'_, AppState>,
    items: Vec<ImportCandidateInput>,
) -> AppResult<ImportSummary> {
    state
        .db
        .with_conn(|conn| scanner::import_candidates(conn, &items))
}

#[tauri::command]
pub fn import_executable_paths(
    state: State<'_, AppState>,
    paths: Vec<String>,
    platform: Option<String>,
) -> AppResult<ImportSummary> {
    let plat = platform.unwrap_or_else(|| "local".to_string());
    state
        .db
        .with_conn(|conn| scanner::import_executable_paths(conn, &paths, &plat))
}

#[tauri::command]
pub fn verify_library_installations(state: State<'_, AppState>) -> AppResult<VerificationReport> {
    state.db.with_conn(verifier::verify_library_installations)
}
