use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::emulator::{
    CreateEmulatorProfileInput, EmulatorProfile, UpdateEmulatorProfileInput,
};

fn normalize_extensions(exts: &[String]) -> Vec<String> {
    exts.iter()
        .map(|ext| ext.trim().to_lowercase())
        .filter(|ext| !ext.is_empty())
        .map(|ext| {
            if ext.starts_with('.') {
                ext
            } else {
                format!(".{ext}")
            }
        })
        .collect()
}

pub fn list_emulator_profiles(conn: &Connection) -> AppResult<Vec<EmulatorProfile>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, executable_path, default_args_template, rom_extensions_json, working_dir, created_at, updated_at
         FROM emulator_profiles
         ORDER BY name COLLATE NOCASE ASC",
    )?;

    let rows = stmt.query_map([], |row| {
        let exts_raw: String = row.get(4)?;
        Ok(EmulatorProfile {
            id: row.get(0)?,
            name: row.get(1)?,
            executable_path: row.get(2)?,
            default_args_template: row.get(3)?,
            rom_extensions: serde_json::from_str(&exts_raw).unwrap_or_default(),
            working_dir: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn get_emulator_profile(conn: &Connection, id: &str) -> AppResult<EmulatorProfile> {
    conn.query_row(
        "SELECT id, name, executable_path, default_args_template, rom_extensions_json, working_dir, created_at, updated_at
         FROM emulator_profiles
         WHERE id = ?1",
        params![id],
        |row| {
            let exts_raw: String = row.get(4)?;
            Ok(EmulatorProfile {
                id: row.get(0)?,
                name: row.get(1)?,
                executable_path: row.get(2)?,
                default_args_template: row.get(3)?,
                rom_extensions: serde_json::from_str(&exts_raw).unwrap_or_default(),
                working_dir: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        },
    )
    .map_err(|err| match err {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("emulator profile '{id}' not found"))
        }
        other => AppError::Database(other),
    })
}

pub fn create_emulator_profile(
    conn: &Connection,
    input: &CreateEmulatorProfileInput,
) -> AppResult<EmulatorProfile> {
    let name = input.name.trim();
    let exe = input.executable_path.trim();
    if name.is_empty() {
        return Err(AppError::Validation(
            "emulator name cannot be empty".to_string(),
        ));
    }
    if exe.is_empty() {
        return Err(AppError::Validation(
            "emulator executable path cannot be empty".to_string(),
        ));
    }

    let dup: i64 = conn.query_row(
        "SELECT COUNT(*) FROM emulator_profiles WHERE name = ?1 COLLATE NOCASE",
        params![name],
        |r| r.get(0),
    )?;
    if dup > 0 {
        return Err(AppError::Validation(format!(
            "emulator profile '{name}' already exists"
        )));
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let template = input
        .default_args_template
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("\"{rom}\"")
        .to_string();
    let exts = normalize_extensions(&input.rom_extensions);
    let exts_json = serde_json::to_string(&exts)?;
    let working_dir = input
        .working_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    conn.execute(
        "INSERT INTO emulator_profiles (
            id, name, executable_path, default_args_template, rom_extensions_json, working_dir, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![id, name, exe, template, exts_json, working_dir, now],
    )?;

    get_emulator_profile(conn, &id)
}

pub fn update_emulator_profile(
    conn: &Connection,
    input: &UpdateEmulatorProfileInput,
) -> AppResult<EmulatorProfile> {
    let name = input.name.trim();
    let exe = input.executable_path.trim();
    if name.is_empty() || exe.is_empty() {
        return Err(AppError::Validation(
            "emulator name and executable path are required".to_string(),
        ));
    }

    let conflict: i64 = conn.query_row(
        "SELECT COUNT(*) FROM emulator_profiles WHERE name = ?1 COLLATE NOCASE AND id != ?2",
        params![name, input.id],
        |r| r.get(0),
    )?;
    if conflict > 0 {
        return Err(AppError::Validation(format!(
            "emulator profile '{name}' already exists"
        )));
    }

    let exts = normalize_extensions(&input.rom_extensions);
    let exts_json = serde_json::to_string(&exts)?;
    let template = if input.default_args_template.trim().is_empty() {
        "\"{rom}\"".to_string()
    } else {
        input.default_args_template.trim().to_string()
    };
    let working_dir = input
        .working_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let now = Utc::now().to_rfc3339();

    let affected = conn.execute(
        "UPDATE emulator_profiles
         SET name = ?1, executable_path = ?2, default_args_template = ?3,
             rom_extensions_json = ?4, working_dir = ?5, updated_at = ?6
         WHERE id = ?7",
        params![name, exe, template, exts_json, working_dir, now, input.id],
    )?;

    if affected == 0 {
        return Err(AppError::NotFound(format!(
            "emulator profile '{}' not found",
            input.id
        )));
    }

    get_emulator_profile(conn, &input.id)
}

pub fn delete_emulator_profile(conn: &Connection, id: &str) -> AppResult<()> {
    let affected = conn.execute("DELETE FROM emulator_profiles WHERE id = ?1", params![id])?;
    if affected == 0 {
        return Err(AppError::NotFound(format!(
            "emulator profile '{id}' not found"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    #[test]
    fn emulator_profiles_crud_normalizes_extensions() {
        let db = Database::open_in_memory().expect("db");

        let created = db
            .with_conn(|conn| {
                create_emulator_profile(
                    conn,
                    &CreateEmulatorProfileInput {
                        name: "PCSX2".to_string(),
                        executable_path: "D:\\Emulators\\PCSX2\\pcsx2-qt.exe".to_string(),
                        default_args_template: Some("-fullscreen -- \"{rom}\"".to_string()),
                        rom_extensions: vec!["iso".to_string(), ".CHD".to_string()],
                        working_dir: None,
                    },
                )
            })
            .expect("create emulator");

        assert_eq!(created.rom_extensions, vec![".iso", ".chd"]);

        let updated = db
            .with_conn(|conn| {
                update_emulator_profile(
                    conn,
                    &UpdateEmulatorProfileInput {
                        id: created.id.clone(),
                        name: "PCSX2 Nightly".to_string(),
                        executable_path: created.executable_path.clone(),
                        default_args_template: "\"{rom}\"".to_string(),
                        rom_extensions: vec!["iso".to_string()],
                        working_dir: Some("D:\\Emulators\\PCSX2".to_string()),
                    },
                )
            })
            .expect("update emulator");
        assert_eq!(updated.name, "PCSX2 Nightly");

        db.with_conn(|conn| delete_emulator_profile(conn, &created.id))
            .expect("delete emulator");
        assert!(db
            .with_conn(list_emulator_profiles)
            .expect("list")
            .is_empty());
    }
}
