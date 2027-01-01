pub mod crypto;

use std::fs;
use std::path::Path;

use chrono::Utc;
use reqwest::Client;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

use crate::db::queries::vault::get_backup_by_id;
use crate::error::{AppError, AppResult};
use crate::models::sync::{
    CloudSaveEntry, CloudSyncConfigInput, CloudSyncStatus, EncryptedSyncEnvelope, SyncPullReport,
    SyncPushReport,
};
use crate::services::cloud_sync::crypto::{decrypt_bytes, encrypt_bytes};
use crate::services::vault::library_backup::{export_full_library_json, import_full_library_json};

const KEY_ENABLED: &str = "cloud_sync_enabled";
const KEY_SUPABASE_URL: &str = "cloud_sync_supabase_url";
const KEY_SUPABASE_ANON: &str = "cloud_sync_supabase_anon_key";
const KEY_ACCESS_TOKEN: &str = "cloud_sync_access_token";
const KEY_USER_EMAIL: &str = "cloud_sync_user_email";
const KEY_USER_ID: &str = "cloud_sync_user_id";
const KEY_LAST_SYNC_AT: &str = "cloud_sync_last_at";
const KEY_LAST_SYNC_DIR: &str = "cloud_sync_last_dir";
const KEY_LAST_SYNC_SUMMARY: &str = "cloud_sync_last_summary";

const SYNC_TABLE: &str = "liquora_sync_snapshots";
const SAVES_BUCKET: &str = "liquora-saves";

fn read_raw_setting(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    let raw: Option<String> = conn
        .query_row(
            "SELECT value_json FROM app_settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?;
    Ok(raw.and_then(|s| serde_json::from_str::<String>(&s).ok()))
}

fn read_bool_setting(conn: &Connection, key: &str) -> AppResult<bool> {
    let raw: Option<String> = conn
        .query_row(
            "SELECT value_json FROM app_settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?;
    Ok(raw
        .and_then(|s| serde_json::from_str::<bool>(&s).ok())
        .unwrap_or(false))
}

fn write_setting_str(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let json_val = serde_json::to_string(value)?;
    conn.execute(
        "INSERT INTO app_settings (key, value_json, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        params![key, json_val, now],
    )?;
    Ok(())
}

fn write_setting_bool(conn: &Connection, key: &str, value: bool) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let json_val = serde_json::to_string(&value)?;
    conn.execute(
        "INSERT INTO app_settings (key, value_json, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        params![key, json_val, now],
    )?;
    Ok(())
}

fn delete_setting(conn: &Connection, key: &str) -> AppResult<()> {
    conn.execute("DELETE FROM app_settings WHERE key = ?1", params![key])?;
    Ok(())
}

fn resolved_credentials(conn: &Connection) -> AppResult<(String, String)> {
    let db_url = read_raw_setting(conn, KEY_SUPABASE_URL)?.unwrap_or_default();
    let db_anon = read_raw_setting(conn, KEY_SUPABASE_ANON)?.unwrap_or_default();

    let url = if !db_url.trim().is_empty() {
        db_url.trim().trim_end_matches('/').to_string()
    } else {
        std::env::var("SUPABASE_URL")
            .unwrap_or_default()
            .trim()
            .trim_end_matches('/')
            .to_string()
    };

    let anon = if !db_anon.trim().is_empty() {
        db_anon.trim().to_string()
    } else {
        std::env::var("SUPABASE_ANON_KEY")
            .unwrap_or_default()
            .trim()
            .to_string()
    };

    Ok((url, anon))
}

pub fn get_cloud_sync_status(conn: &Connection) -> AppResult<CloudSyncStatus> {
    let enabled = read_bool_setting(conn, KEY_ENABLED)?;
    let (url, anon) = resolved_credentials(conn)?;
    let token = read_raw_setting(conn, KEY_ACCESS_TOKEN)?;
    let user_email = read_raw_setting(conn, KEY_USER_EMAIL)?;
    let user_id = read_raw_setting(conn, KEY_USER_ID)?;
    let last_sync_at = read_raw_setting(conn, KEY_LAST_SYNC_AT)?;
    let last_sync_direction = read_raw_setting(conn, KEY_LAST_SYNC_DIR)?;
    let last_sync_summary = read_raw_setting(conn, KEY_LAST_SYNC_SUMMARY)?;

    Ok(CloudSyncStatus {
        enabled,
        configured: !url.is_empty() && !anon.is_empty(),
        supabase_url: url,
        has_anon_key: !anon.is_empty(),
        authenticated: token.as_deref().map(|t| !t.is_empty()).unwrap_or(false)
            && user_id.as_deref().map(|u| !u.is_empty()).unwrap_or(false),
        user_email,
        user_id,
        last_sync_at,
        last_sync_direction,
        last_sync_summary,
    })
}

pub fn save_cloud_sync_config(
    conn: &Connection,
    input: &CloudSyncConfigInput,
) -> AppResult<CloudSyncStatus> {
    let clean_url = input.supabase_url.trim().trim_end_matches('/');
    if !clean_url.is_empty()
        && !clean_url.starts_with("https://")
        && !clean_url.starts_with("http://localhost")
        && !clean_url.starts_with("http://127.0.0.1")
    {
        return Err(AppError::Validation(
            "Supabase URL must start with https:// (or localhost for local development)".into(),
        ));
    }

    write_setting_bool(conn, KEY_ENABLED, input.enabled)?;
    write_setting_str(conn, KEY_SUPABASE_URL, clean_url)?;
    if !input.supabase_anon_key.trim().is_empty() {
        write_setting_str(conn, KEY_SUPABASE_ANON, input.supabase_anon_key.trim())?;
    }
    get_cloud_sync_status(conn)
}

pub fn clear_auth_session(conn: &Connection) -> AppResult<CloudSyncStatus> {
    delete_setting(conn, KEY_ACCESS_TOKEN)?;
    delete_setting(conn, KEY_USER_EMAIL)?;
    delete_setting(conn, KEY_USER_ID)?;
    get_cloud_sync_status(conn)
}

fn build_http_client() -> AppResult<Client> {
    Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("LIQUORA-INK-Sync/1.0")
        .build()
        .map_err(|e| AppError::Internal(format!("HTTP client init failed: {e}")))
}

fn extract_supabase_error(body: &str, status: u16) -> String {
    if let Ok(v) = serde_json::from_str::<Value>(body) {
        for key in ["error_description", "msg", "message", "error"] {
            if let Some(s) = v.get(key).and_then(Value::as_str) {
                if !s.is_empty() {
                    return format!("Supabase ({status}): {s}");
                }
            }
        }
    }
    format!("Supabase request failed with HTTP {status}")
}

pub async fn supabase_auth_request(
    supabase_url: &str,
    anon_key: &str,
    email: &str,
    password: &str,
    is_signup: bool,
) -> AppResult<(String, String, String)> {
    if supabase_url.is_empty() || anon_key.is_empty() {
        return Err(AppError::Validation(
            "Configure Supabase URL and Anon Key first before signing in".into(),
        ));
    }
    if !email.contains('@') || password.len() < 6 {
        return Err(AppError::Validation(
            "Enter a valid email address and password (min 6 characters)".into(),
        ));
    }

    let endpoint = if is_signup {
        format!("{supabase_url}/auth/v1/signup")
    } else {
        format!("{supabase_url}/auth/v1/token?grant_type=password")
    };

    let client = build_http_client()?;
    let resp = client
        .post(&endpoint)
        .header("apikey", anon_key)
        .header("Content-Type", "application/json")
        .json(&json!({ "email": email.trim(), "password": password }))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Unable to reach Supabase Auth: {e}")))?;

    let status = resp.status().as_u16();
    let body = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to read Supabase response: {e}")))?;

    if status >= 400 {
        return Err(AppError::Validation(extract_supabase_error(&body, status)));
    }

    let parsed: Value = serde_json::from_str(&body)
        .map_err(|e| AppError::Internal(format!("Invalid Supabase Auth JSON: {e}")))?;

    let access_token = parsed
        .get("access_token")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    if access_token.is_empty() {
        return Err(AppError::Validation(
            "Account created. Please confirm your email in Supabase before signing in.".into(),
        ));
    }

    let user_id = parsed
        .pointer("/user/id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let user_email = parsed
        .pointer("/user/email")
        .and_then(Value::as_str)
        .unwrap_or(email.trim())
        .to_string();

    if user_id.is_empty() {
        return Err(AppError::Internal(
            "Supabase Auth response did not include a user ID".into(),
        ));
    }

    Ok((access_token, user_id, user_email))
}

pub fn persist_auth_session(
    conn: &Connection,
    access_token: &str,
    user_id: &str,
    user_email: &str,
) -> AppResult<CloudSyncStatus> {
    write_setting_str(conn, KEY_ACCESS_TOKEN, access_token)?;
    write_setting_str(conn, KEY_USER_ID, user_id)?;
    write_setting_str(conn, KEY_USER_EMAIL, user_email)?;
    write_setting_bool(conn, KEY_ENABLED, true)?;
    get_cloud_sync_status(conn)
}

pub fn load_auth_context(conn: &Connection) -> AppResult<(String, String, String, String)> {
    let (url, anon) = resolved_credentials(conn)?;
    if url.is_empty() || anon.is_empty() {
        return Err(AppError::Validation(
            "Supabase URL and Anon Key are not configured".into(),
        ));
    }
    let token = read_raw_setting(conn, KEY_ACCESS_TOKEN)?.unwrap_or_default();
    let user_id = read_raw_setting(conn, KEY_USER_ID)?.unwrap_or_default();
    if token.is_empty() || user_id.is_empty() {
        return Err(AppError::Validation(
            "Sign in to Supabase first to run cloud sync".into(),
        ));
    }
    Ok((url, anon, token, user_id))
}

pub fn build_encrypted_snapshot(
    conn: &Connection,
    passphrase: &str,
) -> AppResult<(EncryptedSyncEnvelope, usize)> {
    let (raw_json, _, _, _, _) = export_full_library_json(conn)?;
    let payload_bytes = raw_json.len();
    let envelope = encrypt_bytes(raw_json.as_bytes(), passphrase)?;
    Ok((envelope, payload_bytes))
}

pub fn apply_encrypted_snapshot(
    conn: &Connection,
    envelope: &EncryptedSyncEnvelope,
    passphrase: &str,
) -> AppResult<SyncPullReport> {
    let plaintext = decrypt_bytes(envelope, passphrase)?;
    let raw_json = String::from_utf8(plaintext)
        .map_err(|e| AppError::Validation(format!("Decrypted sync payload is not UTF-8: {e}")))?;
    let imported = import_full_library_json(conn, &raw_json)?;
    let now = Utc::now().to_rfc3339();
    let summary = format!(
        "Pulled {} game(s), {} trophy(s)",
        imported.games_imported, imported.achievements_imported
    );
    write_setting_str(conn, KEY_LAST_SYNC_AT, &now)?;
    write_setting_str(conn, KEY_LAST_SYNC_DIR, "pull")?;
    write_setting_str(conn, KEY_LAST_SYNC_SUMMARY, &summary)?;

    Ok(SyncPullReport {
        synced_at: now,
        payload_sha256: envelope.payload_sha256.clone(),
        games_imported: imported.games_imported,
        games_skipped: imported.games_skipped,
        collections_imported: imported.collections_imported,
        achievements_imported: imported.achievements_imported,
        unlocks_imported: imported.unlocks_imported,
    })
}

pub fn record_push_metadata(conn: &Connection, summary: &str) -> AppResult<String> {
    let now = Utc::now().to_rfc3339();
    write_setting_str(conn, KEY_LAST_SYNC_AT, &now)?;
    write_setting_str(conn, KEY_LAST_SYNC_DIR, "push")?;
    write_setting_str(conn, KEY_LAST_SYNC_SUMMARY, summary)?;
    Ok(now)
}

pub async fn push_envelope_to_supabase(
    supabase_url: &str,
    anon_key: &str,
    access_token: &str,
    user_id: &str,
    envelope: &EncryptedSyncEnvelope,
) -> AppResult<usize> {
    let serialized = serde_json::to_string(envelope)?;
    let encrypted_bytes = serialized.len();
    let endpoint = format!("{supabase_url}/rest/v1/{SYNC_TABLE}?on_conflict=user_id");

    let client = build_http_client()?;
    let resp = client
        .post(&endpoint)
        .header("apikey", anon_key)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Content-Type", "application/json")
        .header("Prefer", "resolution=merge-duplicates,return=minimal")
        .json(&json!({
            "user_id": user_id,
            "envelope_json": envelope,
            "payload_sha256": envelope.payload_sha256,
            "updated_at": envelope.updated_at,
        }))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Unable to upload INK Sync snapshot: {e}")))?;

    let status = resp.status().as_u16();
    if status >= 400 {
        let body = resp.text().await.unwrap_or_default();
        return Err(AppError::Validation(extract_supabase_error(&body, status)));
    }
    Ok(encrypted_bytes)
}

pub async fn pull_envelope_from_supabase(
    supabase_url: &str,
    anon_key: &str,
    access_token: &str,
    user_id: &str,
) -> AppResult<EncryptedSyncEnvelope> {
    let endpoint = format!(
        "{supabase_url}/rest/v1/{SYNC_TABLE}?user_id=eq.{user_id}&select=envelope_json&limit=1"
    );

    let client = build_http_client()?;
    let resp = client
        .get(&endpoint)
        .header("apikey", anon_key)
        .header("Authorization", format!("Bearer {access_token}"))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Unable to fetch INK Sync snapshot: {e}")))?;

    let status = resp.status().as_u16();
    let body = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to read sync snapshot: {e}")))?;

    if status >= 400 {
        return Err(AppError::Validation(extract_supabase_error(&body, status)));
    }

    let rows: Vec<Value> = serde_json::from_str(&body)
        .map_err(|e| AppError::Internal(format!("Invalid sync table response: {e}")))?;
    let first = rows.first().ok_or_else(|| {
        AppError::NotFound("No encrypted INK Sync snapshot exists in Supabase yet".into())
    })?;
    let env_val = first
        .get("envelope_json")
        .cloned()
        .ok_or_else(|| AppError::Internal("Missing envelope_json column".into()))?;
    let envelope: EncryptedSyncEnvelope = serde_json::from_value(env_val)?;
    Ok(envelope)
}

pub fn export_encrypted_sync_file(
    conn: &Connection,
    passphrase: &str,
    file_path: &Path,
) -> AppResult<SyncPushReport> {
    let (envelope, payload_bytes) = build_encrypted_snapshot(conn, passphrase)?;
    let serialized = serde_json::to_string_pretty(&envelope)?;
    if let Some(parent) = file_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(file_path, serialized.as_bytes())?;
    let now = record_push_metadata(
        conn,
        &format!("Exported encrypted bundle ({} bytes)", serialized.len()),
    )?;
    Ok(SyncPushReport {
        synced_at: now,
        payload_bytes,
        encrypted_bytes: serialized.len(),
        payload_sha256: envelope.payload_sha256,
        destination: file_path.to_string_lossy().to_string(),
    })
}

pub fn import_encrypted_sync_file(
    conn: &Connection,
    passphrase: &str,
    file_path: &Path,
) -> AppResult<SyncPullReport> {
    let raw = fs::read_to_string(file_path)?;
    let envelope: EncryptedSyncEnvelope = serde_json::from_str(&raw)
        .map_err(|e| AppError::Validation(format!("Invalid encrypted .liquora.enc file: {e}")))?;
    apply_encrypted_snapshot(conn, &envelope, passphrase)
}

pub fn read_encrypted_vault_backup(
    conn: &Connection,
    backup_id: &str,
    passphrase: &str,
) -> AppResult<(String, String, Vec<u8>)> {
    let backup = get_backup_by_id(conn, backup_id)?;
    let bytes = fs::read(&backup.archive_path).map_err(|e| {
        AppError::Internal(format!(
            "Unable to read INK Vault archive '{}': {e}",
            backup.archive_path
        ))
    })?;
    let envelope = encrypt_bytes(&bytes, passphrase)?;
    let encoded = serde_json::to_vec(&envelope)?;
    Ok((backup.game_id, backup.id, encoded))
}

pub async fn upload_cloud_save(
    supabase_url: &str,
    anon_key: &str,
    access_token: &str,
    user_id: &str,
    game_id: &str,
    backup_id: &str,
    encrypted_bytes: Vec<u8>,
) -> AppResult<String> {
    let object_path = format!("{user_id}/{game_id}/{backup_id}.zip.enc");
    let endpoint = format!("{supabase_url}/storage/v1/object/{SAVES_BUCKET}/{object_path}");

    let client = build_http_client()?;
    let resp = client
        .post(&endpoint)
        .header("apikey", anon_key)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Content-Type", "application/json")
        .header("x-upsert", "true")
        .body(encrypted_bytes)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Unable to upload encrypted cloud save: {e}")))?;

    let status = resp.status().as_u16();
    if status >= 400 {
        let body = resp.text().await.unwrap_or_default();
        return Err(AppError::Validation(extract_supabase_error(&body, status)));
    }
    Ok(object_path)
}

pub async fn list_cloud_saves(
    supabase_url: &str,
    anon_key: &str,
    access_token: &str,
    user_id: &str,
    game_id: Option<&str>,
) -> AppResult<Vec<CloudSaveEntry>> {
    let prefix = match game_id {
        Some(gid) if !gid.trim().is_empty() => format!("{user_id}/{}", gid.trim()),
        _ => user_id.to_string(),
    };
    let endpoint = format!("{supabase_url}/storage/v1/object/list/{SAVES_BUCKET}");

    let client = build_http_client()?;
    let resp = client
        .post(&endpoint)
        .header("apikey", anon_key)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Content-Type", "application/json")
        .json(&json!({
            "prefix": prefix,
            "limit": 100,
            "offset": 0,
            "sortBy": { "column": "updated_at", "order": "desc" }
        }))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Unable to list cloud saves: {e}")))?;

    let status = resp.status().as_u16();
    let body = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to read cloud save list: {e}")))?;

    if status >= 400 {
        return Err(AppError::Validation(extract_supabase_error(&body, status)));
    }

    let items: Vec<Value> = serde_json::from_str(&body).unwrap_or_default();
    let mut out = Vec::new();
    for item in items {
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if name.is_empty() {
            continue;
        }
        let size_bytes = item
            .pointer("/metadata/size")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let updated_at = item
            .get("updated_at")
            .and_then(Value::as_str)
            .map(ToString::to_string);
        out.push(CloudSaveEntry {
            object_path: format!("{prefix}/{name}"),
            name,
            size_bytes,
            updated_at,
        });
    }
    Ok(out)
}

pub async fn download_and_decrypt_cloud_save(
    supabase_url: &str,
    anon_key: &str,
    access_token: &str,
    object_path: &str,
    passphrase: &str,
    target_zip_path: &Path,
) -> AppResult<usize> {
    let clean_path = object_path.trim_start_matches('/');
    let endpoint = format!("{supabase_url}/storage/v1/object/{SAVES_BUCKET}/{clean_path}");

    let client = build_http_client()?;
    let resp = client
        .get(&endpoint)
        .header("apikey", anon_key)
        .header("Authorization", format!("Bearer {access_token}"))
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Unable to download cloud save: {e}")))?;

    let status = resp.status().as_u16();
    if status >= 400 {
        let body = resp.text().await.unwrap_or_default();
        return Err(AppError::Validation(extract_supabase_error(&body, status)));
    }
    let raw = resp
        .bytes()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to read cloud save bytes: {e}")))?;
    let envelope: EncryptedSyncEnvelope = serde_json::from_slice(&raw)?;
    let decrypted_zip = decrypt_bytes(&envelope, passphrase)?;
    if let Some(parent) = target_zip_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(target_zip_path, &decrypted_zip)?;
    Ok(decrypted_zip.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::insert_game;
    use crate::db::Database;
    use crate::models::game::NewGameInput;
    use tempfile::tempdir;

    #[test]
    fn encrypted_offline_sync_round_trips_full_library() {
        let dir = tempdir().unwrap();
        let sync_file = dir.path().join("ink-sync-test.liquora.enc");

        let db_a = Database::open_in_memory().unwrap();
        db_a.with_conn(|conn_a| {
            insert_game(
                conn_a,
                &NewGameInput {
                    title: "Celeste".into(),
                    platform: "local".into(),
                    platform_app_id: None,
                    executable_path: Some("C:\\Games\\Celeste\\Celeste.exe".into()),
                    install_dir: Some("C:\\Games\\Celeste".into()),
                    launch_args: None,
                    emulator_profile_id: None,
                    rom_path: None,
                    launch_uri: None,
                    description: Some("Precision platformer".into()),
                    developer: Some("Maddy Makes Games".into()),
                    publisher: None,
                    release_date: Some("2018-01-25".into()),
                    release_year: Some(2018),
                    genres: Some(vec!["Platformer".into()]),
                    cover_path: None,
                    banner_path: None,
                    logo_path: None,
                    save_game_dir: None,
                    game_version: None,
                    game_size_bytes: None,
                },
            )?;
            Ok(())
        })
        .unwrap();

        let push = db_a
            .with_conn(|conn_a| {
                export_encrypted_sync_file(conn_a, "ink-passphrase-123", &sync_file)
            })
            .unwrap();
        assert!(push.encrypted_bytes > 0);
        assert!(sync_file.exists());

        // Import into a brand new database
        let db_b = Database::open_in_memory().unwrap();
        let pull = db_b
            .with_conn(|conn_b| {
                import_encrypted_sync_file(conn_b, "ink-passphrase-123", &sync_file)
            })
            .unwrap();
        assert_eq!(pull.games_imported, 1);
        assert_eq!(pull.payload_sha256, push.payload_sha256);

        // Wrong passphrase must fail cleanly
        let db_c = Database::open_in_memory().unwrap();
        assert!(db_c
            .with_conn(|conn_c| import_encrypted_sync_file(conn_c, "wrong-passphrase", &sync_file))
            .is_err());
    }
}
