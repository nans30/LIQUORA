use tauri::State;

use crate::db::queries::profile;
use crate::error::AppResult;
use crate::models::profile::{UpdateProfileInput, UserProfile};
use crate::state::AppState;

#[tauri::command]
pub fn get_profile(state: State<'_, AppState>) -> AppResult<UserProfile> {
    state.db.with_conn(profile::get_profile)
}

#[tauri::command]
pub fn update_profile(
    state: State<'_, AppState>,
    input: UpdateProfileInput,
) -> AppResult<UserProfile> {
    state
        .db
        .with_conn(|conn| profile::update_profile(conn, &input))
}
