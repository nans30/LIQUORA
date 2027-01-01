use chrono::Utc;
use rusqlite::{params, Connection};
use serde_json::{json, Value};

use crate::error::{AppError, AppResult};
use crate::models::settings::AppSettings;

const VALID_LANGUAGES: &[&str] = &["en", "id"];
const VALID_NOTIFICATION_POSITIONS: &[&str] =
    &["top-left", "top-right", "bottom-left", "bottom-right"];

pub fn ensure_default_settings(conn: &Connection) -> AppResult<()> {
    let defaults = AppSettings::default();
    let entries: &[(&str, Value)] = &[
        ("language", json!(defaults.language)),
        ("sidebarCollapsed", json!(defaults.sidebar_collapsed)),
        ("reducedMotion", json!(defaults.reduced_motion)),
        (
            "notificationPosition",
            json!(defaults.notification_position),
        ),
        ("achievementSound", json!(defaults.achievement_sound)),
        ("inkMemoryEnabled", json!(defaults.ink_memory_enabled)),
        ("autoBackupSaves", json!(defaults.auto_backup_saves)),
        ("autoStartWindows", json!(defaults.auto_start_windows)),
        ("backgroundTracking", json!(defaults.background_tracking)),
        ("minimizeToTray", json!(defaults.minimize_to_tray)),
        ("discordRpcEnabled", json!(defaults.discord_rpc_enabled)),
        ("portableMode", json!(defaults.portable_mode)),
    ];

    let now = Utc::now().to_rfc3339();
    for (key, value) in entries {
        conn.execute(
            "INSERT OR IGNORE INTO app_settings (key, value_json, updated_at) VALUES (?1, ?2, ?3)",
            params![key, serde_json::to_string(value)?, now],
        )?;
    }

    Ok(())
}

pub fn get_settings(conn: &Connection) -> AppResult<AppSettings> {
    let mut settings = AppSettings::default();
    let mut stmt = conn.prepare("SELECT key, value_json FROM app_settings")?;
    let rows = stmt.query_map([], |row| {
        let key: String = row.get(0)?;
        let raw: String = row.get(1)?;
        Ok((key, raw))
    })?;

    for row in rows {
        let (key, raw) = row?;
        let val: Value = serde_json::from_str(&raw)?;
        match key.as_str() {
            "language" => {
                if let Some(s) = val.as_str() {
                    settings.language = s.to_string();
                }
            }
            "sidebarCollapsed" => {
                if let Some(b) = val.as_bool() {
                    settings.sidebar_collapsed = b;
                }
            }
            "reducedMotion" => {
                if let Some(b) = val.as_bool() {
                    settings.reduced_motion = b;
                }
            }
            "notificationPosition" => {
                if let Some(s) = val.as_str() {
                    settings.notification_position = s.to_string();
                }
            }
            "achievementSound" => {
                if let Some(b) = val.as_bool() {
                    settings.achievement_sound = b;
                }
            }
            "inkMemoryEnabled" => {
                if let Some(b) = val.as_bool() {
                    settings.ink_memory_enabled = b;
                }
            }
            "autoBackupSaves" => {
                if let Some(b) = val.as_bool() {
                    settings.auto_backup_saves = b;
                }
            }
            "autoStartWindows" => {
                if let Some(b) = val.as_bool() {
                    settings.auto_start_windows = b;
                }
            }
            "backgroundTracking" => {
                if let Some(b) = val.as_bool() {
                    settings.background_tracking = b;
                }
            }
            "minimizeToTray" => {
                if let Some(b) = val.as_bool() {
                    settings.minimize_to_tray = b;
                }
            }
            "discordRpcEnabled" => {
                if let Some(b) = val.as_bool() {
                    settings.discord_rpc_enabled = b;
                }
            }
            "portableMode" => {
                if let Some(b) = val.as_bool() {
                    settings.portable_mode = b;
                }
            }
            _ => {}
        }
    }

    Ok(settings)
}

pub fn update_setting(conn: &Connection, key: &str, value: &Value) -> AppResult<AppSettings> {
    validate_setting(key, value)?;

    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO app_settings (key, value_json, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        params![key, serde_json::to_string(value)?, now],
    )?;

    get_settings(conn)
}

fn validate_setting(key: &str, value: &Value) -> AppResult<()> {
    match key {
        "language" => {
            let lang = value
                .as_str()
                .ok_or_else(|| AppError::Validation("language must be a string".to_string()))?;
            if !VALID_LANGUAGES.contains(&lang) {
                return Err(AppError::Validation(format!(
                    "unsupported language '{lang}'; expected one of: en, id"
                )));
            }
        }
        "notificationPosition" => {
            let pos = value.as_str().ok_or_else(|| {
                AppError::Validation("notificationPosition must be a string".to_string())
            })?;
            if !VALID_NOTIFICATION_POSITIONS.contains(&pos) {
                return Err(AppError::Validation(format!(
                    "unsupported notificationPosition '{pos}'"
                )));
            }
        }
        "sidebarCollapsed" | "reducedMotion" | "achievementSound" | "inkMemoryEnabled"
        | "autoBackupSaves" | "autoStartWindows" | "backgroundTracking" | "minimizeToTray"
        | "discordRpcEnabled" | "portableMode" => {
            if !value.is_boolean() {
                return Err(AppError::Validation(format!("{key} must be a boolean")));
            }
        }
        _ => {
            return Err(AppError::Validation(format!("unknown setting key '{key}'")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    #[test]
    fn settings_persist_and_reject_invalid_values() {
        let db = Database::open_in_memory().expect("db");

        let updated = db
            .with_conn(|conn| update_setting(conn, "language", &json!("id")))
            .expect("update language");
        assert_eq!(updated.language, "id");

        let updated = db
            .with_conn(|conn| update_setting(conn, "sidebarCollapsed", &json!(true)))
            .expect("update sidebar");
        assert!(updated.sidebar_collapsed);

        let err = db
            .with_conn(|conn| update_setting(conn, "language", &json!("xx")))
            .expect_err("invalid language must fail");
        assert_eq!(err.code(), "VALIDATION_ERROR");

        let err = db
            .with_conn(|conn| update_setting(conn, "unknownKey", &json!(true)))
            .expect_err("unknown key must fail");
        assert_eq!(err.code(), "VALIDATION_ERROR");
    }
}
