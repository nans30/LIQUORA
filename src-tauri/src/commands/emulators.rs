use tauri::State;

use crate::db::queries::emulators;
use crate::error::AppResult;
use crate::models::emulator::{
    CreateEmulatorProfileInput, EmulatorProfile, UpdateEmulatorProfileInput,
};
use crate::state::AppState;

#[tauri::command]
pub fn list_emulator_profiles(state: State<'_, AppState>) -> AppResult<Vec<EmulatorProfile>> {
    state.db.with_conn(emulators::list_emulator_profiles)
}

#[tauri::command]
pub fn create_emulator_profile(
    state: State<'_, AppState>,
    input: CreateEmulatorProfileInput,
) -> AppResult<EmulatorProfile> {
    state
        .db
        .with_conn(|conn| emulators::create_emulator_profile(conn, &input))
}

#[tauri::command]
pub fn update_emulator_profile(
    state: State<'_, AppState>,
    input: UpdateEmulatorProfileInput,
) -> AppResult<EmulatorProfile> {
    state
        .db
        .with_conn(|conn| emulators::update_emulator_profile(conn, &input))
}

#[tauri::command]
pub fn delete_emulator_profile(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state
        .db
        .with_conn(|conn| emulators::delete_emulator_profile(conn, &id))
}
