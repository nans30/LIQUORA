use std::sync::Arc;

use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
use crate::models::platform::{
    ImportPlatformGameInput, PlatformDetectionReport, SaveSteamIntegrationInput,
    SteamIntegrationConfig, SteamPlaytimeSyncReport,
};
use crate::models::scanner::ImportSummary;
use crate::services::achievements::steam;
use crate::services::metadata;
use crate::services::platforms::{self, steam_api};
use crate::state::AppState;

#[tauri::command]
pub fn detect_installed_platforms(
    state: State<'_, AppState>,
    platforms: Option<Vec<String>>,
) -> AppResult<PlatformDetectionReport> {
    state
        .db
        .with_conn(|conn| platforms::detect_installed_platforms(conn, platforms.as_deref()))
}

#[tauri::command]
pub async fn detect_owned_uninstalled_platforms(
    state: State<'_, AppState>,
) -> AppResult<PlatformDetectionReport> {
    platforms::detect_owned_uninstalled_platforms(&state.db).await
}

#[tauri::command]
pub fn import_platform_games(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    items: Vec<ImportPlatformGameInput>,
) -> AppResult<ImportSummary> {
    let summary = state
        .db
        .with_conn(|conn| platforms::import_platform_games(conn, &items))?;

    if !summary.imported_game_ids.is_empty() {
        let db = Arc::clone(&state.db);
        let cache_dir = state.paths.cache_dir.clone();
        let ids = summary.imported_game_ids.clone();

        tauri::async_runtime::spawn(async move {
            let mut updated_since_emit = 0usize;
            for gid in ids {
                let synced_steam =
                    steam::sync_steam_game_achievements(&db, Some(&cache_dir), &gid, false)
                        .await
                        .is_ok();
                if !synced_steam {
                    // Fallback for non-Steam exclusives (e.g. Epic-only titles): fetch metadata & artwork
                    let _ = metadata::auto_fetch_and_apply_metadata(&db, &cache_dir, &gid).await;
                }
                updated_since_emit += 1;
                if updated_since_emit >= 2 {
                    let _ = app_handle.emit("liquora://downloads-updated", true);
                    updated_since_emit = 0;
                }
            }
            if updated_since_emit > 0 {
                let _ = app_handle.emit("liquora://downloads-updated", true);
            }
        });
    }

    Ok(summary)
}

#[tauri::command]
pub fn get_steam_integration_config(
    state: State<'_, AppState>,
) -> AppResult<SteamIntegrationConfig> {
    state.db.with_conn(steam_api::get_steam_integration_config)
}

#[tauri::command]
pub fn save_steam_integration_config(
    state: State<'_, AppState>,
    input: SaveSteamIntegrationInput,
) -> AppResult<SteamIntegrationConfig> {
    state
        .db
        .with_conn(|conn| steam_api::save_steam_integration_config(conn, &input))
}

#[tauri::command]
pub async fn sync_official_steam_playtime(
    state: State<'_, AppState>,
) -> AppResult<SteamPlaytimeSyncReport> {
    steam_api::sync_official_steam_playtime(&state.db).await
}
