use tauri::State;

use crate::db::queries::collections;
use crate::error::AppResult;
use crate::models::collection::{
    CollectionSummary, CreateCollectionInput, RenameCollectionInput, SetGameCollectionsInput,
};
use crate::state::AppState;

#[tauri::command]
pub fn list_collections(state: State<'_, AppState>) -> AppResult<Vec<CollectionSummary>> {
    state.db.with_conn(collections::list_collections)
}

#[tauri::command]
pub fn create_collection(
    state: State<'_, AppState>,
    input: CreateCollectionInput,
) -> AppResult<CollectionSummary> {
    state
        .db
        .with_conn(|conn| collections::create_collection(conn, &input))
}

#[tauri::command]
pub fn rename_collection(
    state: State<'_, AppState>,
    input: RenameCollectionInput,
) -> AppResult<CollectionSummary> {
    state
        .db
        .with_conn(|conn| collections::rename_collection(conn, &input))
}

#[tauri::command]
pub fn delete_collection(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state
        .db
        .with_conn(|conn| collections::delete_collection(conn, &id))
}

#[tauri::command]
pub fn set_game_collections(
    state: State<'_, AppState>,
    input: SetGameCollectionsInput,
) -> AppResult<Vec<String>> {
    state
        .db
        .with_conn(|conn| collections::set_game_collections(conn, &input))
}
