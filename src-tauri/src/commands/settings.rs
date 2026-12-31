use tauri::State;

use crate::db::queries::settings;
use crate::error::AppResult;
use crate::models::settings::{AppSettings, UpdateSettingInput};
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<AppSettings> {
    state.db.with_conn(settings::get_settings)
}

#[tauri::command]
pub fn update_setting(
    state: State<'_, AppState>,
    input: UpdateSettingInput,
) -> AppResult<AppSettings> {
    state
        .db
        .with_conn(|conn| settings::update_setting(conn, &input.key, &input.value))
}
