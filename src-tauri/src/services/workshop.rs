use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::{params, Connection};

use crate::error::{AppError, AppResult};
use crate::models::workshop::{
    ThemeDefinition, ThemePalette, WorkshopOverview, WorkshopPluginRecord,
};

const KEY_ACTIVE_THEME: &str = "appearance.activeTheme";
pub const DEFAULT_THEME_ID: &str = "liquora-obsidian";

pub fn plugins_root_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("plugins")
}

pub fn themes_dir(data_dir: &Path) -> PathBuf {
    plugins_root_dir(data_dir).join("themes")
}

pub fn builtin_themes() -> Vec<ThemeDefinition> {
    vec![
        ThemeDefinition {
            id: DEFAULT_THEME_ID.to_string(),
            name: "LIQUORA Obsidian".to_string(),
            author: "LIQUORA Core".to_string(),
            description: "Official dark obsidian palette with Ink Cyan and Electric Violet cues."
                .to_string(),
            built_in: true,
            palette: ThemePalette {
                bg_main: "#0A0A0C".to_string(),
                bg_secondary: "#121216".to_string(),
                bg_card: "#1A1A20".to_string(),
                text_primary: "#F5F5F5".to_string(),
                text_secondary: "#92929D".to_string(),
                accent_cyan: "#00E5FF".to_string(),
                accent_purple: "#8B5CF6".to_string(),
            },
        },
        ThemeDefinition {
            id: "ink-violet".to_string(),
            name: "INKO Violet".to_string(),
            author: "LIQUORA Core".to_string(),
            description: "Deep amethyst charcoal surfaces led by Electric Violet focus rings."
                .to_string(),
            built_in: true,
            palette: ThemePalette {
                bg_main: "#09080E".to_string(),
                bg_secondary: "#110F1A".to_string(),
                bg_card: "#191626".to_string(),
                text_primary: "#F5F5F7".to_string(),
                text_secondary: "#9A96AD".to_string(),
                accent_cyan: "#A855F7".to_string(),
                accent_purple: "#38BDF8".to_string(),
            },
        },
        ThemeDefinition {
            id: "midnight-slate".to_string(),
            name: "Midnight Slate".to_string(),
            author: "LIQUORA Core".to_string(),
            description: "Tactical blue-black steel surfaces with ice-cyan telemetry highlights."
                .to_string(),
            built_in: true,
            palette: ThemePalette {
                bg_main: "#0B0E14".to_string(),
                bg_secondary: "#111622".to_string(),
                bg_card: "#192130".to_string(),
                text_primary: "#F1F5F9".to_string(),
                text_secondary: "#94A3B8".to_string(),
                accent_cyan: "#22D3EE".to_string(),
                accent_purple: "#818CF8".to_string(),
            },
        },
        ThemeDefinition {
            id: "ember-grunge".to_string(),
            name: "Ember Grunge".to_string(),
            author: "LIQUORA Core".to_string(),
            description: "Warm soot dark base with high-contrast amber-copper highlights."
                .to_string(),
            built_in: true,
            palette: ThemePalette {
                bg_main: "#0C0A0A".to_string(),
                bg_secondary: "#151212".to_string(),
                bg_card: "#201B1B".to_string(),
                text_primary: "#F5F5F4".to_string(),
                text_secondary: "#A8A29E".to_string(),
                accent_cyan: "#FB923C".to_string(),
                accent_purple: "#F43F5E".to_string(),
            },
        },
    ]
}

pub fn list_all_themes(data_dir: &Path) -> AppResult<Vec<ThemeDefinition>> {
    let mut themes = builtin_themes();
    let dir = themes_dir(data_dir);
    if dir.exists() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok(mut parsed) = serde_json::from_str::<ThemeDefinition>(&raw) {
                    parsed.built_in = false;
                    if validate_theme(&parsed).is_ok()
                        && !themes.iter().any(|t| t.id == parsed.id)
                    {
                        themes.push(parsed);
                    }
                }
            }
        }
    }
    Ok(themes)
}

pub fn get_active_theme_id(conn: &Connection) -> AppResult<String> {
    let result: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT value_json FROM app_settings WHERE key = ?1",
        params![KEY_ACTIVE_THEME],
        |row| row.get(0),
    );
    match result {
        Ok(raw) => {
            let parsed: serde_json::Value = serde_json::from_str(&raw)?;
            Ok(parsed
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(DEFAULT_THEME_ID)
                .to_string())
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(DEFAULT_THEME_ID.to_string()),
        Err(err) => Err(AppError::Database(err)),
    }
}

pub fn set_active_theme(
    conn: &Connection,
    data_dir: &Path,
    theme_id: &str,
) -> AppResult<ThemeDefinition> {
    let themes = list_all_themes(data_dir)?;
    let chosen = themes
        .into_iter()
        .find(|t| t.id == theme_id.trim())
        .ok_or_else(|| AppError::NotFound(format!("theme '{theme_id}' not found")))?;

    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO app_settings (key, value_json, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        params![KEY_ACTIVE_THEME, serde_json::to_string(&chosen.id)?, now],
    )?;

    Ok(chosen)
}

pub fn install_custom_theme_json(
    conn: &Connection,
    data_dir: &Path,
    raw_json: &str,
) -> AppResult<ThemeDefinition> {
    let mut theme: ThemeDefinition = serde_json::from_str(raw_json)
        .map_err(|e| AppError::Validation(format!("Invalid theme JSON: {e}")))?;
    theme.built_in = false;
    validate_theme(&theme)?;

    if builtin_themes().iter().any(|b| b.id == theme.id) {
        return Err(AppError::Validation(format!(
            "Theme id '{}' is reserved for a built-in LIQUORA preset.",
            theme.id
        )));
    }

    let dir = themes_dir(data_dir);
    fs::create_dir_all(&dir)?;
    let safe_id: String = theme
        .id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let file_path = dir.join(format!("{safe_id}.json"));
    fs::write(&file_path, serde_json::to_string_pretty(&theme)?)?;

    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO plugins (id, name, version, author, kind, entry_path, enabled, config_json, installed_at)
         VALUES (?1, ?2, '1.0.0', ?3, 'theme', ?4, 1, '{}', ?5)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            author = excluded.author,
            entry_path = excluded.entry_path",
        params![
            theme.id,
            theme.name,
            theme.author,
            file_path.to_string_lossy().to_string(),
            now
        ],
    )?;

    Ok(theme)
}

pub fn delete_custom_theme(conn: &Connection, data_dir: &Path, theme_id: &str) -> AppResult<()> {
    if builtin_themes().iter().any(|b| b.id == theme_id) {
        return Err(AppError::Validation(
            "Built-in LIQUORA themes cannot be deleted.".to_string(),
        ));
    }

    let dir = themes_dir(data_dir);
    let safe_id: String = theme_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let file_path = dir.join(format!("{safe_id}.json"));
    if file_path.exists() {
        let _ = fs::remove_file(file_path);
    }

    conn.execute(
        "DELETE FROM plugins WHERE id = ?1 AND kind = 'theme'",
        params![theme_id],
    )?;

    if get_active_theme_id(conn)? == theme_id {
        let _ = set_active_theme(conn, data_dir, DEFAULT_THEME_ID);
    }
    Ok(())
}

pub fn get_workshop_overview(conn: &Connection, data_dir: &Path) -> AppResult<WorkshopOverview> {
    let root = plugins_root_dir(data_dir);
    fs::create_dir_all(&root)?;
    let themes = list_all_themes(data_dir)?;
    let active_theme_id = get_active_theme_id(conn)?;

    let mut stmt = conn.prepare(
        "SELECT id, name, version, author, kind, entry_path, enabled, installed_at
         FROM plugins
         ORDER BY kind ASC, name COLLATE NOCASE ASC",
    )?;
    let plugins = stmt
        .query_map([], |row| {
            Ok(WorkshopPluginRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                version: row.get(2)?,
                author: row.get(3)?,
                kind: row.get(4)?,
                entry_path: row.get(5)?,
                enabled: row.get::<_, i64>(6)? != 0,
                sandbox_mode: "Declarative JSON Sandbox (No Native Code)".to_string(),
                installed_at: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(WorkshopOverview {
        plugins_dir: root.to_string_lossy().to_string(),
        active_theme_id,
        themes,
        plugins,
    })
}

fn validate_theme(t: &ThemeDefinition) -> AppResult<()> {
    if t.id.trim().is_empty() || t.name.trim().is_empty() {
        return Err(AppError::Validation(
            "Theme id and name cannot be empty.".to_string(),
        ));
    }
    for (field, hex) in [
        ("bgMain", &t.palette.bg_main),
        ("bgSecondary", &t.palette.bg_secondary),
        ("bgCard", &t.palette.bg_card),
        ("textPrimary", &t.palette.text_primary),
        ("textSecondary", &t.palette.text_secondary),
        ("accentCyan", &t.palette.accent_cyan),
        ("accentPurple", &t.palette.accent_purple),
    ] {
        if !is_valid_hex_color(hex) {
            return Err(AppError::Validation(format!(
                "Theme palette field '{field}' must be a valid #RRGGBB hex color (got '{hex}')."
            )));
        }
    }
    Ok(())
}

fn is_valid_hex_color(raw: &str) -> bool {
    let bytes = raw.trim().as_bytes();
    bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use tempfile::tempdir;

    #[test]
    fn installs_activates_and_validates_sandboxed_custom_themes() {
        let tmp = tempdir().expect("tmp");
        let db = Database::open_in_memory().expect("db");

        let custom_json = r##"{
            "id": "neon-acid-test",
            "name": "Acid Ink",
            "author": "Tester",
            "description": "Custom dark lime theme",
            "builtIn": false,
            "palette": {
                "bgMain": "#080B09",
                "bgSecondary": "#101613",
                "bgCard": "#18211C",
                "textPrimary": "#F5F5F5",
                "textSecondary": "#93A39A",
                "accentCyan": "#34D399",
                "accentPurple": "#A78BFA"
            }
        }"##;

        let installed = db
            .with_conn(|conn| install_custom_theme_json(conn, tmp.path(), custom_json))
            .expect("install");
        assert_eq!(installed.id, "neon-acid-test");

        let active = db
            .with_conn(|conn| set_active_theme(conn, tmp.path(), "neon-acid-test"))
            .expect("activate");
        assert_eq!(active.name, "Acid Ink");

        let overview = db
            .with_conn(|conn| get_workshop_overview(conn, tmp.path()))
            .expect("overview");
        assert_eq!(overview.active_theme_id, "neon-acid-test");
        assert_eq!(overview.themes.len(), 5);
        assert_eq!(overview.plugins.len(), 1);

        // Invalid CSS injection attempt rejected by hex validator
        let bad = db
            .with_conn(|conn| {
                install_custom_theme_json(
                    conn,
                    tmp.path(),
                    &custom_json.replace("#080B09", "red; background: url(evil)"),
                )
            })
            .expect_err("must reject non-hex");
        assert_eq!(bad.code(), "VALIDATION_ERROR");

        // Deleting active theme safely resets back to liquora-obsidian
        db.with_conn(|conn| delete_custom_theme(conn, tmp.path(), "neon-acid-test"))
            .expect("delete");
        let after = db.with_conn(get_active_theme_id).expect("active");
        assert_eq!(after, DEFAULT_THEME_ID);
    }
}
