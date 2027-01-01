use std::path::PathBuf;

use tauri::{AppHandle, State};

use crate::error::{AppError, AppResult};
use crate::models::sync::{
    CloudSaveEntry, CloudSyncConfigInput, CloudSyncStatus, InkOverlayStatus, SyncPullReport,
    SyncPushReport,
};
use crate::services::cloud_sync;
use crate::services::overlay;
use crate::state::AppState;

#[tauri::command]
pub fn get_cloud_sync_status(state: State<'_, AppState>) -> AppResult<CloudSyncStatus> {
    state.db.with_conn(cloud_sync::get_cloud_sync_status)
}

#[tauri::command]
pub fn save_cloud_sync_config(
    state: State<'_, AppState>,
    input: CloudSyncConfigInput,
) -> AppResult<CloudSyncStatus> {
    state
        .db
        .with_conn(|conn| cloud_sync::save_cloud_sync_config(conn, &input))
}

#[tauri::command]
pub async fn cloud_sync_sign_in(
    state: State<'_, AppState>,
    email: String,
    password: String,
) -> AppResult<CloudSyncStatus> {
    let status = state.db.with_conn(cloud_sync::get_cloud_sync_status)?;
    let anon_key = state.db.with_conn(|conn| {
        let (_, anon) = {
            let s = cloud_sync::get_cloud_sync_status(conn)?;
            let raw: Option<String> = conn
                .query_row(
                    "SELECT value_json FROM app_settings WHERE key = 'cloud_sync_supabase_anon_key'",
                    [],
                    |row| row.get(0),
                )
                .ok()
                .and_then(|v: String| serde_json::from_str(&v).ok());
            let key = raw
                .filter(|k| !k.trim().is_empty())
                .or_else(|| std::env::var("SUPABASE_ANON_KEY").ok())
                .unwrap_or_default();
            (s.supabase_url, key)
        };
        Ok(anon)
    })?;

    let (token, user_id, user_email) = cloud_sync::supabase_auth_request(
        &status.supabase_url,
        &anon_key,
        &email,
        &password,
        false,
    )
    .await?;

    state
        .db
        .with_conn(|conn| cloud_sync::persist_auth_session(conn, &token, &user_id, &user_email))
}

#[tauri::command]
pub async fn cloud_sync_sign_up(
    state: State<'_, AppState>,
    email: String,
    password: String,
) -> AppResult<CloudSyncStatus> {
    let status = state.db.with_conn(cloud_sync::get_cloud_sync_status)?;
    let anon_key = state.db.with_conn(|conn| {
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM app_settings WHERE key = 'cloud_sync_supabase_anon_key'",
                [],
                |row| row.get(0),
            )
            .ok()
            .and_then(|v: String| serde_json::from_str(&v).ok());
        Ok(raw
            .filter(|k| !k.trim().is_empty())
            .or_else(|| std::env::var("SUPABASE_ANON_KEY").ok())
            .unwrap_or_default())
    })?;

    let (token, user_id, user_email) =
        cloud_sync::supabase_auth_request(&status.supabase_url, &anon_key, &email, &password, true)
            .await?;

    state
        .db
        .with_conn(|conn| cloud_sync::persist_auth_session(conn, &token, &user_id, &user_email))
}

#[tauri::command]
pub fn cloud_sync_sign_out(state: State<'_, AppState>) -> AppResult<CloudSyncStatus> {
    state.db.with_conn(cloud_sync::clear_auth_session)
}

#[tauri::command]
pub async fn cloud_sync_push(
    state: State<'_, AppState>,
    passphrase: String,
) -> AppResult<SyncPushReport> {
    let (url, anon, token, user_id) = state.db.with_conn(cloud_sync::load_auth_context)?;
    let (envelope, payload_bytes) = state
        .db
        .with_conn(|conn| cloud_sync::build_encrypted_snapshot(conn, &passphrase))?;

    let encrypted_bytes =
        cloud_sync::push_envelope_to_supabase(&url, &anon, &token, &user_id, &envelope).await?;
    let synced_at = state.db.with_conn(|conn| {
        cloud_sync::record_push_metadata(
            conn,
            &format!("Pushed encrypted snapshot ({encrypted_bytes} bytes)"),
        )
    })?;

    Ok(SyncPushReport {
        synced_at,
        payload_bytes,
        encrypted_bytes,
        payload_sha256: envelope.payload_sha256,
        destination: "supabase".to_string(),
    })
}

#[tauri::command]
pub async fn cloud_sync_pull(
    state: State<'_, AppState>,
    passphrase: String,
) -> AppResult<SyncPullReport> {
    let (url, anon, token, user_id) = state.db.with_conn(cloud_sync::load_auth_context)?;
    let envelope = cloud_sync::pull_envelope_from_supabase(&url, &anon, &token, &user_id).await?;
    state
        .db
        .with_conn(|conn| cloud_sync::apply_encrypted_snapshot(conn, &envelope, &passphrase))
}

#[tauri::command]
pub fn export_encrypted_sync_file(
    state: State<'_, AppState>,
    passphrase: String,
    file_path: String,
) -> AppResult<SyncPushReport> {
    if file_path.trim().is_empty() {
        return Err(AppError::Validation("Target file path is required".into()));
    }
    let path = PathBuf::from(file_path.trim());
    state
        .db
        .with_conn(|conn| cloud_sync::export_encrypted_sync_file(conn, &passphrase, &path))
}

#[tauri::command]
pub fn import_encrypted_sync_file(
    state: State<'_, AppState>,
    passphrase: String,
    file_path: String,
) -> AppResult<SyncPullReport> {
    if file_path.trim().is_empty() {
        return Err(AppError::Validation("Source file path is required".into()));
    }
    let path = PathBuf::from(file_path.trim());
    state
        .db
        .with_conn(|conn| cloud_sync::import_encrypted_sync_file(conn, &passphrase, &path))
}

#[tauri::command]
pub async fn cloud_save_upload(
    state: State<'_, AppState>,
    backup_id: String,
    passphrase: String,
) -> AppResult<String> {
    let (url, anon, token, user_id) = state.db.with_conn(cloud_sync::load_auth_context)?;
    let (game_id, bid, encrypted_bytes) = state
        .db
        .with_conn(|conn| cloud_sync::read_encrypted_vault_backup(conn, &backup_id, &passphrase))?;
    cloud_sync::upload_cloud_save(
        &url,
        &anon,
        &token,
        &user_id,
        &game_id,
        &bid,
        encrypted_bytes,
    )
    .await
}

#[tauri::command]
pub async fn cloud_save_list(
    state: State<'_, AppState>,
    game_id: Option<String>,
) -> AppResult<Vec<CloudSaveEntry>> {
    let (url, anon, token, user_id) = state.db.with_conn(cloud_sync::load_auth_context)?;
    cloud_sync::list_cloud_saves(&url, &anon, &token, &user_id, game_id.as_deref()).await
}

#[tauri::command]
pub async fn cloud_save_download(
    state: State<'_, AppState>,
    object_path: String,
    passphrase: String,
    target_zip_path: String,
) -> AppResult<usize> {
    let (url, anon, token, _) = state.db.with_conn(cloud_sync::load_auth_context)?;
    let target = PathBuf::from(target_zip_path.trim());
    cloud_sync::download_and_decrypt_cloud_save(
        &url,
        &anon,
        &token,
        &object_path,
        &passphrase,
        &target,
    )
    .await
}

#[tauri::command]
pub fn toggle_ink_overlay(app: AppHandle) -> AppResult<InkOverlayStatus> {
    overlay::toggle_overlay(&app)
}

#[tauri::command]
pub fn get_ink_overlay_status(app: AppHandle) -> InkOverlayStatus {
    overlay::get_overlay_status(&app)
}
