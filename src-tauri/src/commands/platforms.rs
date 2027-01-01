use tauri::State;

use crate::error::AppResult;
use crate::models::platform::{
    ImportPlatformGameInput, PlatformDetectionReport, SaveSteamIntegrationInput,
    SteamIntegrationConfig, SteamPlaytimeSyncReport,
};
use crate::models::scanner::ImportSummary;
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
    state: State<'_, AppState>,
    items: Vec<ImportPlatformGameInput>,
) -> AppResult<ImportSummary> {
    state
        .db
        .with_conn(|conn| platforms::import_platform_games(conn, &items))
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
