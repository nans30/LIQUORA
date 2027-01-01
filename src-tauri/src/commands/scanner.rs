use std::path::Path;
use std::sync::Arc;

use tauri::{AppHandle, Emitter, State};

use crate::db::queries::scan_dirs;
use crate::error::AppResult;
use crate::models::scanner::{
    AddScanDirectoryInput, DetectedGameCandidate, ImportCandidateInput, ImportSummary,
    ScanDirectory, VerificationReport,
};
use crate::services::achievements::steam;
use crate::services::{scanner, verifier};
use crate::state::AppState;

fn spawn_auto_identify_trophies(
    app: AppHandle,
    state: &State<'_, AppState>,
    game_ids: Vec<String>,
) {
    if game_ids.is_empty() {
        return;
    }
    let db = Arc::clone(&state.db);
    let cache_dir = state.paths.cache_dir.clone();
    tauri::async_runtime::spawn(async move {
        let mut updated_since_emit = 0usize;
        for gid in game_ids {
            let synced_steam =
                steam::sync_steam_game_achievements(&db, Some(&cache_dir), &gid, false)
                    .await
                    .is_ok();
            if !synced_steam {
                let _ =
                    crate::services::metadata::auto_fetch_and_apply_metadata(&db, &cache_dir, &gid)
                        .await;
            }
            updated_since_emit += 1;
            if updated_since_emit >= 2 {
                let _ = app.emit("liquora://downloads-updated", true);
                updated_since_emit = 0;
            }
        }
        if updated_since_emit > 0 {
            let _ = app.emit("liquora://downloads-updated", true);
        }
    });
}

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
    app_handle: AppHandle,
    state: State<'_, AppState>,
    items: Vec<ImportCandidateInput>,
) -> AppResult<ImportSummary> {
    let summary = state
        .db
        .with_conn(|conn| scanner::import_candidates(conn, &items))?;
    spawn_auto_identify_trophies(app_handle, &state, summary.imported_game_ids.clone());
    Ok(summary)
}

#[tauri::command]
pub fn import_executable_paths(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    platform: Option<String>,
) -> AppResult<ImportSummary> {
    let plat = platform.unwrap_or_else(|| "local".to_string());
    let summary = state
        .db
        .with_conn(|conn| scanner::import_executable_paths(conn, &paths, &plat))?;
    spawn_auto_identify_trophies(app_handle, &state, summary.imported_game_ids.clone());
    Ok(summary)
}

#[tauri::command]
pub fn verify_library_installations(state: State<'_, AppState>) -> AppResult<VerificationReport> {
    state.db.with_conn(verifier::verify_library_installations)
}
