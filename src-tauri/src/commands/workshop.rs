use tauri::{AppHandle, Manager, State};

use crate::db::queries::settings;
use crate::error::AppResult;
use crate::models::workshop::{
    DesktopIntegrationStatus, InkHuntOverview, ThemeDefinition, WorkshopOverview,
};
use crate::services::{desktop, ink_hunt, workshop};
use crate::state::AppState;

#[tauri::command]
pub fn get_workshop_overview(state: State<'_, AppState>) -> AppResult<WorkshopOverview> {
    state
        .db
        .with_conn(|conn| workshop::get_workshop_overview(conn, &state.paths.data_dir))
}

#[tauri::command]
pub fn set_active_theme(
    state: State<'_, AppState>,
    theme_id: String,
) -> AppResult<ThemeDefinition> {
    state
        .db
        .with_conn(|conn| workshop::set_active_theme(conn, &state.paths.data_dir, &theme_id))
}

#[tauri::command]
pub fn install_custom_theme(
    state: State<'_, AppState>,
    theme_json: String,
) -> AppResult<ThemeDefinition> {
    state.db.with_conn(|conn| {
        workshop::install_custom_theme_json(conn, &state.paths.data_dir, &theme_json)
    })
}

#[tauri::command]
pub fn delete_custom_theme(state: State<'_, AppState>, theme_id: String) -> AppResult<()> {
    state
        .db
        .with_conn(|conn| workshop::delete_custom_theme(conn, &state.paths.data_dir, &theme_id))
}

#[tauri::command]
pub fn get_ink_hunt_overview(state: State<'_, AppState>) -> AppResult<InkHuntOverview> {
    state.db.with_conn(ink_hunt::get_ink_hunt_overview)
}

#[tauri::command]
pub fn claim_ink_hunt_challenge(
    state: State<'_, AppState>,
    challenge_id: String,
) -> AppResult<InkHuntOverview> {
    state
        .db
        .with_conn(|conn| ink_hunt::claim_weekly_challenge(conn, &challenge_id))
}

#[tauri::command]
pub fn get_desktop_status(state: State<'_, AppState>) -> AppResult<DesktopIntegrationStatus> {
    let app_settings = state.db.with_conn(settings::get_settings)?;
    Ok(DesktopIntegrationStatus {
        auto_start_enabled: desktop::get_os_auto_start_enabled(),
        portable_active: desktop::is_portable_mode_active(),
        portable_flag_path: desktop::portable_flag_path().to_string_lossy().to_string(),
        discord_rpc_enabled: app_settings.discord_rpc_enabled,
        discord_connected: state.discord_rpc.is_connected(),
        minimize_to_tray: app_settings.minimize_to_tray,
        tray_active: true,
    })
}

#[tauri::command]
pub fn update_discord_presence(
    state: State<'_, AppState>,
    game_title: Option<String>,
    state_text: Option<String>,
) -> AppResult<bool> {
    let app_settings = state.db.with_conn(settings::get_settings)?;
    let status = state_text.as_deref().unwrap_or("All Your Games. One Flow.");
    Ok(state.discord_rpc.update_activity(
        app_settings.discord_rpc_enabled,
        game_title.as_deref(),
        status,
    ))
}

#[tauri::command]
pub fn hide_window_to_tray(app: AppHandle) -> AppResult<()> {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    Ok(())
}
