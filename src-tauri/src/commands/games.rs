use std::path::Path;
use std::process::Command;

use tauri::State;
use tracing::info;

use crate::db::queries::games;
use crate::error::{AppError, AppResult};
use crate::models::game::{
    GameCardItem, GameDetail, GameMediaItem, LaunchResult, LibraryFilterOptions, LibraryQueryInput,
    NewGameInput, UpdateGameInput, UpsertMediaInput,
};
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
pub fn create_game(state: State<'_, AppState>, input: NewGameInput) -> AppResult<GameDetail> {
    let record = state
        .db
        .with_conn(|conn| games::insert_game(conn, &input))?;
    state
        .db
        .with_conn(|conn| games::get_game_detail(conn, &record.id))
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
    let detail = state
        .db
        .with_conn(|conn| games::get_game_detail(conn, &id))?;

    let exe_str = detail.executable_path.as_deref().ok_or_else(|| {
        AppError::Validation(
            "No executable path configured for this game. Edit Game Details to attach an executable."
                .to_string(),
        )
    })?;

    let exe_path = Path::new(exe_str);
    if !exe_path.exists() {
        return Err(AppError::NotFound(format!(
            "Executable not found on disk: {exe_str}"
        )));
    }

    let mut cmd = Command::new(exe_path);
    if let Some(args_str) = detail.launch_args.as_deref() {
        for arg in split_launch_args(args_str) {
            cmd.arg(arg);
        }
    }

    if let Some(work_dir) = detail
        .working_dir
        .as_deref()
        .or(detail.install_dir.as_deref())
    {
        let dir_path = Path::new(work_dir);
        if dir_path.is_dir() {
            cmd.current_dir(dir_path);
        }
    } else if let Some(parent) = exe_path.parent() {
        if parent.is_dir() {
            cmd.current_dir(parent);
        }
    }

    let child = cmd.spawn()?;
    let pid = child.id();

    state
        .db
        .with_conn(|conn| games::touch_game_last_played(conn, &id))?;

    info!(game_id = %id, title = %detail.title, pid = pid, "Launched game process");

    Ok(LaunchResult {
        game_id: id,
        launched: true,
        process_id: Some(pid),
        message: format!("Launched {}", detail.title),
    })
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

fn split_launch_args(raw: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for ch in raw.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            other => current.push(other),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

#[cfg(test)]
mod tests {
    use super::split_launch_args;

    #[test]
    fn splits_launch_args_preserving_quoted_values() {
        let parsed = split_launch_args("-windowed -dx12 --save-dir \"D:\\My Games\\Saves\"");
        assert_eq!(
            parsed,
            vec!["-windowed", "-dx12", "--save-dir", "D:\\My Games\\Saves"]
        );
    }
}
