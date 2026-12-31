use tauri::{AppHandle, Emitter, State};

use crate::db::queries::downloads;
use crate::error::AppResult;
use crate::models::game::GameDetail;
use crate::models::metadata::{
    ApplyManualMatchInput, DownloadJobRecord, DownloadsOverview, EnqueueBatchResult,
    MetadataProvidersConfig, MetadataSearchCandidate, SaveMetadataProvidersInput,
};
use crate::services::metadata::{self, artwork_cache};
use crate::state::AppState;

#[tauri::command]
pub fn get_metadata_providers_config(
    state: State<'_, AppState>,
) -> AppResult<MetadataProvidersConfig> {
    state
        .db
        .with_conn(|conn| metadata::get_providers_config(conn, &state.paths.cache_dir))
}

#[tauri::command]
pub fn save_metadata_providers_config(
    state: State<'_, AppState>,
    input: SaveMetadataProvidersInput,
) -> AppResult<MetadataProvidersConfig> {
    state
        .db
        .with_conn(|conn| metadata::save_providers_config(conn, &state.paths.cache_dir, &input))
}

#[tauri::command]
pub fn clear_artwork_cache(state: State<'_, AppState>) -> AppResult<usize> {
    artwork_cache::clear_artwork_cache(&state.paths.cache_dir)
}

#[tauri::command]
pub async fn search_metadata(
    state: State<'_, AppState>,
    query: String,
    provider: Option<String>,
) -> AppResult<Vec<MetadataSearchCandidate>> {
    metadata::search_metadata_candidates(&state.db, &query, provider.as_deref()).await
}

#[tauri::command]
pub async fn apply_manual_match(
    state: State<'_, AppState>,
    input: ApplyManualMatchInput,
) -> AppResult<GameDetail> {
    metadata::apply_manual_match(&state.db, &state.paths.cache_dir, &input).await
}

#[tauri::command]
pub fn get_downloads_overview(state: State<'_, AppState>) -> AppResult<DownloadsOverview> {
    state.download_manager.overview(&state.db)
}

#[tauri::command]
pub fn enqueue_game_metadata_download(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    provider: Option<String>,
) -> AppResult<bool> {
    let prov = provider.unwrap_or_else(|| "auto".to_string());
    state
        .download_manager
        .enqueue_game_metadata(&state.db, &game_id, &prov, Some(&app_handle))
}

#[tauri::command]
pub fn enqueue_missing_metadata_batch(
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<EnqueueBatchResult> {
    state
        .download_manager
        .enqueue_missing_metadata_batch(&state.db, Some(&app_handle))
}

#[tauri::command]
pub fn pause_downloads_queue(app_handle: AppHandle, state: State<'_, AppState>) {
    state.download_manager.pause_queue(Some(&app_handle));
}

#[tauri::command]
pub fn resume_downloads_queue(app_handle: AppHandle, state: State<'_, AppState>) {
    state.download_manager.resume_queue(Some(&app_handle));
}

#[tauri::command]
pub fn pause_download_job(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> AppResult<DownloadJobRecord> {
    let res = state
        .db
        .with_conn(|conn| downloads::set_job_status(conn, &id, "paused"))?;
    let _ = app_handle.emit("liquora://downloads-updated", ());
    Ok(res)
}

#[tauri::command]
pub fn resume_download_job(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> AppResult<DownloadJobRecord> {
    let res = state
        .db
        .with_conn(|conn| downloads::set_job_status(conn, &id, "queued"))?;
    state.download_manager.notify_worker();
    let _ = app_handle.emit("liquora://downloads-updated", ());
    Ok(res)
}

#[tauri::command]
pub fn cancel_download_job(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> AppResult<DownloadJobRecord> {
    let res = state
        .db
        .with_conn(|conn| downloads::set_job_status(conn, &id, "cancelled"))?;
    let _ = app_handle.emit("liquora://downloads-updated", ());
    Ok(res)
}

#[tauri::command]
pub fn retry_download_job(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> AppResult<DownloadJobRecord> {
    let res = state
        .db
        .with_conn(|conn| downloads::set_job_status(conn, &id, "queued"))?;
    state.download_manager.notify_worker();
    let _ = app_handle.emit("liquora://downloads-updated", ());
    Ok(res)
}

#[tauri::command]
pub fn clear_download_history(
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<usize> {
    let removed = state.db.with_conn(downloads::clear_download_history)?;
    let _ = app_handle.emit("liquora://downloads-updated", ());
    Ok(removed)
}
