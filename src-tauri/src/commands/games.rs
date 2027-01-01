use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use tauri::{AppHandle, Emitter, State};

use crate::db::queries::games;
use crate::error::{AppError, AppResult};
use crate::models::game::{
    GameCardItem, GameDetail, GameMediaItem, LaunchResult, LibraryFilterOptions, LibraryQueryInput,
    NewGameInput, UpdateGameInput, UpsertMediaInput,
};
use crate::services::achievements::steam;
use crate::services::launcher;
use crate::state::AppState;

#[tauri::command]
pub fn list_games(
    state: State<'_, AppState>,
    query: Option<LibraryQueryInput>,
) -> AppResult<Vec<GameCardItem>> {
    let q = query.unwrap_or_default();
    state.db.with_conn(|conn| games::list_games(conn, &q))
}

#[tauri::command]
pub fn get_library_filters(state: State<'_, AppState>) -> AppResult<LibraryFilterOptions> {
    state.db.with_conn(games::get_library_filters)
}

#[tauri::command]
pub fn get_game_detail(state: State<'_, AppState>, id: String) -> AppResult<GameDetail> {
    state.db.with_conn(|conn| games::get_game_detail(conn, &id))
}

#[tauri::command]
pub fn create_game(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    input: NewGameInput,
) -> AppResult<GameDetail> {
    let record = state
        .db
        .with_conn(|conn| games::insert_game(conn, &input))?;
    let detail = state
        .db
        .with_conn(|conn| games::get_game_detail(conn, &record.id))?;

    let db = Arc::clone(&state.db);
    let cache_dir = state.paths.cache_dir.clone();
    let gid = detail.id.clone();
    tauri::async_runtime::spawn(async move {
        let synced_steam = steam::sync_steam_game_achievements(&db, Some(&cache_dir), &gid, false)
            .await
            .is_ok();
        if !synced_steam {
            let _ = crate::services::metadata::auto_fetch_and_apply_metadata(&db, &cache_dir, &gid)
                .await;
        }
        let _ = app_handle.emit("liquora://downloads-updated", true);
    });

    Ok(detail)
}

#[tauri::command]
pub fn update_game(state: State<'_, AppState>, input: UpdateGameInput) -> AppResult<GameDetail> {
    state.db.with_conn(|conn| games::update_game(conn, &input))
}

#[tauri::command]
pub fn update_game_notes(
    state: State<'_, AppState>,
    id: String,
    notes: String,
) -> AppResult<GameDetail> {
    state
        .db
        .with_conn(|conn| games::update_game_notes(conn, &id, &notes))
}

#[tauri::command]
pub fn toggle_game_favorite(state: State<'_, AppState>, id: String) -> AppResult<bool> {
    state
        .db
        .with_conn(|conn| games::toggle_game_favorite(conn, &id))
}

#[tauri::command]
pub fn toggle_game_hidden(state: State<'_, AppState>, id: String) -> AppResult<bool> {
    state
        .db
        .with_conn(|conn| games::toggle_game_hidden(conn, &id))
}

#[tauri::command]
pub fn delete_game(state: State<'_, AppState>, id: String) -> AppResult<()> {
    state.db.with_conn(|conn| games::delete_game(conn, &id))
}

#[tauri::command]
pub fn upsert_game_media(
    state: State<'_, AppState>,
    input: UpsertMediaInput,
) -> AppResult<GameMediaItem> {
    state
        .db
        .with_conn(|conn| games::upsert_game_media(conn, &input))
}

#[tauri::command]
pub fn delete_game_media(state: State<'_, AppState>, media_id: String) -> AppResult<()> {
    state
        .db
        .with_conn(|conn| games::delete_game_media(conn, &media_id))
}

#[tauri::command]
pub fn launch_game(state: State<'_, AppState>, id: String) -> AppResult<LaunchResult> {
    state.playtime_tracker.register_liquora_launch(&id);
    state.db.with_conn(|conn| launcher::launch_game(conn, &id))
}

#[tauri::command]
pub fn open_path_in_explorer(path: String) -> AppResult<()> {
    let target = Path::new(path.trim());
    if !target.exists() {
        return Err(AppError::NotFound(format!(
            "Path does not exist on disk: {}",
            path.trim()
        )));
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer").arg(target).spawn()?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open").arg(target).spawn()?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(target).spawn()?;
    }

    Ok(())
}
