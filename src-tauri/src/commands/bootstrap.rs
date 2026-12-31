use tauri::State;

use crate::db::queries::{profile, settings, system};
use crate::error::AppResult;
use crate::models::system::{AppBootstrap, LibrarySummary, SystemHealth};
use crate::state::AppState;

#[tauri::command]
pub fn get_app_bootstrap(state: State<'_, AppState>) -> AppResult<AppBootstrap> {
    state.db.with_conn(|conn| {
        let health = system::get_system_health(conn, &state)?;
        let app_settings = settings::get_settings(conn)?;
        let user_profile = profile::get_profile(conn)?;
        let summary = system::get_library_summary(conn)?;

        Ok(AppBootstrap {
            health,
            settings: app_settings,
            profile: user_profile,
            summary,
        })
    })
}

#[tauri::command]
pub fn get_system_health(state: State<'_, AppState>) -> AppResult<SystemHealth> {
    state
        .db
        .with_conn(|conn| system::get_system_health(conn, &state))
}

#[tauri::command]
pub fn get_library_summary(state: State<'_, AppState>) -> AppResult<LibrarySummary> {
    state.db.with_conn(system::get_library_summary)
}
