use tauri::State;

use crate::db::queries::settings;
use crate::error::AppResult;
use crate::models::settings::{AppSettings, UpdateSettingInput};
use crate::services::desktop;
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
    if let Some(enabled) = input.value.as_bool() {
        match input.key.as_str() {
            "autoStartWindows" => {
                desktop::apply_os_auto_start(enabled)?;
            }
            "portableMode" => {
                desktop::set_portable_mode_flag(enabled)?;
            }
            "discordRpcEnabled" => {
                state
                    .discord_rpc
                    .update_activity(enabled, None, "Browsing Library");
            }
            _ => {}
        }
    }

    state
        .db
        .with_conn(|conn| settings::update_setting(conn, &input.key, &input.value))
}
