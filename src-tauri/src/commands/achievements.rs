use std::fs;
use std::path::Path;

use tauri::{AppHandle, Emitter, State};

use crate::db::queries::{achievements as ach_repo, settings as settings_repo};
use crate::error::AppResult;
use crate::models::achievement::{
    AchievementImportReport, AchievementOverview, AchievementQueryInput, AchievementRecord,
    AchievementUnlockedEvent, CreateLocalAchievementInput, GameAchievementSummary, LocalPluginInfo,
    LocalPluginScanReport, SteamAchievementSyncReport, UpdateAchievementProgressInput,
};
use crate::services::achievements::{ink_memory, local_plugins, portability, steam};
use crate::state::AppState;

const EVENT_ACHIEVEMENT_UNLOCKED: &str = "liquora://achievement-unlocked";

fn emit_unlock_events(app: &AppHandle, events: &[AchievementUnlockedEvent]) {
    for ev in events {
        let _ = app.emit(EVENT_ACHIEVEMENT_UNLOCKED, ev);
    }
}

fn is_ink_memory_enabled(state: &AppState) -> bool {
    state
        .db
        .with_conn(settings_repo::get_settings)
        .map(|s| s.ink_memory_enabled)
        .unwrap_or(true)
}

#[tauri::command]
pub fn get_achievement_overview(state: State<'_, AppState>) -> AppResult<AchievementOverview> {
    state.db.with_conn(ach_repo::get_achievement_overview)
}

#[tauri::command]
pub fn list_achievements(
    state: State<'_, AppState>,
    query: Option<AchievementQueryInput>,
) -> AppResult<Vec<AchievementRecord>> {
    let q = query.unwrap_or_default();
    state
        .db
        .with_conn(|conn| ach_repo::list_achievements(conn, &q))
}

#[tauri::command]
pub fn get_game_achievement_summary(
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<GameAchievementSummary> {
    state
        .db
        .with_conn(|conn| ach_repo::get_game_achievement_summary(conn, &game_id))
}

#[tauri::command]
pub fn create_local_achievement(
    app: AppHandle,
    state: State<'_, AppState>,
    input: CreateLocalAchievementInput,
) -> AppResult<AchievementRecord> {
    let shot = if input.unlock_now.unwrap_or(false) && is_ink_memory_enabled(&state) {
        let key_hint = input.external_key.as_deref().unwrap_or(&input.name);
        ink_memory::capture_trophy_screenshot(&state.paths.data_dir, &input.game_id, key_hint)
    } else {
        None
    };

    let (record, events) = state
        .db
        .with_conn(|conn| ach_repo::create_local_achievement(conn, &input, shot.as_deref()))?;
    emit_unlock_events(&app, &events);
    Ok(record)
}

#[tauri::command]
pub fn update_achievement_progress(
    app: AppHandle,
    state: State<'_, AppState>,
    input: UpdateAchievementProgressInput,
) -> AppResult<AchievementRecord> {
    let existing = state
        .db
        .with_conn(|conn| ach_repo::get_achievement_by_id(conn, &input.achievement_id))?;

    let will_unlock = !existing.unlocked
        && (input.unlock.unwrap_or(false) || input.current_progress >= existing.max_progress);

    let shot =
        if will_unlock && existing.source != "official_steam" && is_ink_memory_enabled(&state) {
            ink_memory::capture_trophy_screenshot(
                &state.paths.data_dir,
                &existing.game_id,
                &existing.external_key,
            )
        } else {
            None
        };

    let (record, events) = state.db.with_conn(|conn| {
        ach_repo::update_local_achievement_progress(
            conn,
            &input.achievement_id,
            input.current_progress,
            input.unlock,
            shot.as_deref(),
        )
    })?;
    emit_unlock_events(&app, &events);
    Ok(record)
}

#[tauri::command]
pub fn delete_local_achievement(
    state: State<'_, AppState>,
    achievement_id: String,
) -> AppResult<()> {
    state
        .db
        .with_conn(|conn| ach_repo::delete_local_achievement(conn, &achievement_id))
}

#[tauri::command]
pub fn toggle_achievement_showcase(
    state: State<'_, AppState>,
    achievement_id: String,
) -> AppResult<bool> {
    state
        .db
        .with_conn(|conn| ach_repo::toggle_showcase(conn, &achievement_id))
}

#[tauri::command]
pub async fn sync_steam_achievements(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    force_refresh: Option<bool>,
) -> AppResult<SteamAchievementSyncReport> {
    let report = steam::sync_steam_game_achievements(
        &state.db,
        Some(&state.paths.cache_dir),
        &game_id,
        force_refresh.unwrap_or(false),
    )
    .await?;
    emit_unlock_events(&app, &report.unlocked_events);
    let _ = app.emit("liquora://downloads-updated", true);
    Ok(report)
}

#[tauri::command]
pub fn list_local_achievement_plugins(
    state: State<'_, AppState>,
) -> AppResult<Vec<LocalPluginInfo>> {
    let dir = local_plugins::plugins_dir_from_data_dir(&state.paths.data_dir);
    state
        .db
        .with_conn(|conn| local_plugins::list_local_plugins(conn, &dir))
}

#[tauri::command]
pub fn install_local_achievement_plugin(
    state: State<'_, AppState>,
    manifest_json: String,
) -> AppResult<LocalPluginInfo> {
    let dir = local_plugins::plugins_dir_from_data_dir(&state.paths.data_dir);
    state
        .db
        .with_conn(|conn| local_plugins::install_local_plugin_json(conn, &dir, &manifest_json))
}

#[tauri::command]
pub fn toggle_local_achievement_plugin(
    state: State<'_, AppState>,
    plugin_id: String,
    enabled: bool,
) -> AppResult<bool> {
    state
        .db
        .with_conn(|conn| local_plugins::toggle_local_plugin(conn, &plugin_id, enabled))
}

#[tauri::command]
pub fn delete_local_achievement_plugin(
    state: State<'_, AppState>,
    plugin_id: String,
) -> AppResult<()> {
    let dir = local_plugins::plugins_dir_from_data_dir(&state.paths.data_dir);
    state
        .db
        .with_conn(|conn| local_plugins::delete_local_plugin(conn, &dir, &plugin_id))
}

#[tauri::command]
pub fn scan_local_achievements(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: Option<String>,
) -> AppResult<LocalPluginScanReport> {
    let dir = local_plugins::plugins_dir_from_data_dir(&state.paths.data_dir);
    let capture_enabled = is_ink_memory_enabled(&state);
    let data_dir = state.paths.data_dir.clone();

    let report = state.db.with_conn(|conn| {
        local_plugins::evaluate_local_plugins(conn, &dir, game_id.as_deref(), |gid, key| {
            if capture_enabled {
                ink_memory::capture_trophy_screenshot(&data_dir, gid, key)
            } else {
                None
            }
        })
    })?;

    emit_unlock_events(&app, &report.unlocked_events);
    Ok(report)
}

#[tauri::command]
pub fn export_achievements_json(state: State<'_, AppState>) -> AppResult<String> {
    state.db.with_conn(portability::export_achievements_json)
}

#[tauri::command]
pub fn export_achievements_to_file(
    state: State<'_, AppState>,
    file_path: String,
) -> AppResult<usize> {
    let json = state.db.with_conn(portability::export_achievements_json)?;
    let path = Path::new(file_path.trim());
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(path, json.as_bytes())?;
    Ok(json.len())
}

#[tauri::command]
pub fn import_achievements_json(
    state: State<'_, AppState>,
    raw_json: String,
) -> AppResult<AchievementImportReport> {
    state
        .db
        .with_conn(|conn| portability::import_achievements_json(conn, &raw_json))
}

#[tauri::command]
pub fn import_achievements_from_file(
    state: State<'_, AppState>,
    file_path: String,
) -> AppResult<AchievementImportReport> {
    let raw = fs::read_to_string(file_path.trim())?;
    state
        .db
        .with_conn(|conn| portability::import_achievements_json(conn, &raw))
}
