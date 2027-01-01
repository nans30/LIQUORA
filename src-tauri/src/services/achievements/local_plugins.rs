use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::{params, Connection};

use crate::db::queries::achievements::{
    check_and_award_inko_perfect, record_unlock, set_locked_progress,
    upsert_achievement_definition, UpsertAchievementDef,
};
use crate::error::{AppError, AppResult};
use crate::models::achievement::{
    AchievementUnlockedEvent, LocalPluginInfo, LocalPluginManifest, LocalPluginMatch,
    LocalPluginScanReport,
};

#[derive(Debug, Clone)]
struct GameTargetRow {
    id: String,
    title: String,
    executable_path: Option<String>,
    install_dir: Option<String>,
    save_game_dir: Option<String>,
}

pub fn plugins_dir_from_data_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("plugins").join("achievements")
}

pub fn list_local_plugins(
    conn: &Connection,
    plugins_dir: &Path,
) -> AppResult<Vec<LocalPluginInfo>> {
    fs::create_dir_all(plugins_dir)?;
    let mut enabled_map = load_plugin_enabled_map(conn)?;
    let mut items = Vec::new();

    for entry in fs::read_dir(plugins_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_str::<LocalPluginManifest>(&raw) else {
            continue;
        };
        let enabled = *enabled_map.entry(manifest.id.clone()).or_insert_with(|| {
            let _ = upsert_plugin_registry_row(conn, &manifest, &path, true);
            true
        });

        items.push(manifest_to_info(&manifest, &path, enabled));
    }

    items.sort_by_key(|a| a.name.to_lowercase());
    Ok(items)
}

pub fn install_local_plugin_json(
    conn: &Connection,
    plugins_dir: &Path,
    raw_json: &str,
) -> AppResult<LocalPluginInfo> {
    let manifest: LocalPluginManifest = serde_json::from_str(raw_json)
        .map_err(|e| AppError::Validation(format!("Invalid plugin manifest JSON: {e}")))?;

    validate_manifest(&manifest)?;
    fs::create_dir_all(plugins_dir)?;

    let safe_id: String = manifest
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
    let file_path = plugins_dir.join(format!("{safe_id}.json"));
    let formatted = serde_json::to_string_pretty(&manifest)?;
    fs::write(&file_path, formatted)?;

    upsert_plugin_registry_row(conn, &manifest, &file_path, true)?;
    Ok(manifest_to_info(&manifest, &file_path, true))
}

pub fn toggle_local_plugin(conn: &Connection, plugin_id: &str, enabled: bool) -> AppResult<bool> {
    let changed = conn.execute(
        "UPDATE plugins SET enabled = ?1 WHERE id = ?2 AND kind = 'achievement'",
        params![if enabled { 1 } else { 0 }, plugin_id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "achievement plugin '{plugin_id}' not found"
        )));
    }
    Ok(enabled)
}

pub fn delete_local_plugin(
    conn: &Connection,
    plugins_dir: &Path,
    plugin_id: &str,
) -> AppResult<()> {
    let entry_path: Option<String> = conn
        .query_row(
            "SELECT entry_path FROM plugins WHERE id = ?1 AND kind = 'achievement'",
            params![plugin_id],
            |row| row.get(0),
        )
        .ok();

    conn.execute(
        "DELETE FROM plugins WHERE id = ?1 AND kind = 'achievement'",
        params![plugin_id],
    )?;

    if let Some(path_str) = entry_path {
        let path = PathBuf::from(&path_str);
        if path.starts_with(plugins_dir) && path.exists() {
            let _ = fs::remove_file(path);
        }
    }
    Ok(())
}

pub fn evaluate_local_plugins<F>(
    conn: &Connection,
    plugins_dir: &Path,
    game_id_filter: Option<&str>,
    mut capture_memory: F,
) -> AppResult<LocalPluginScanReport>
where
    F: FnMut(&str, &str) -> Option<String>,
{
    fs::create_dir_all(plugins_dir)?;
    let enabled_map = load_plugin_enabled_map(conn)?;
    let games = load_games_for_plugins(conn, game_id_filter)?;

    let mut plugins_evaluated = 0usize;
    let mut achievements_registered = 0usize;
    let mut newly_unlocked = 0usize;
    let mut progress_updated = 0usize;
    let mut inko_awarded = 0usize;
    let mut unlocked_events: Vec<AchievementUnlockedEvent> = Vec::new();

    for entry in fs::read_dir(plugins_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_str::<LocalPluginManifest>(&raw) else {
            continue;
        };
        if validate_manifest(&manifest).is_err() {
            continue;
        }

        let enabled = enabled_map.get(&manifest.id).copied().unwrap_or(true);
        if !enabled {
            continue;
        }

        let matching_games: Vec<&GameTargetRow> = games
            .iter()
            .filter(|g| manifest_matches_game(&manifest, g))
            .collect();

        if matching_games.is_empty() {
            continue;
        }

        plugins_evaluated += 1;

        for game in matching_games {
            let resolved_target = resolve_target_path(&manifest.target_file, game);
            let cached_text = resolved_target
                .as_ref()
                .and_then(|p| fs::read_to_string(p).ok());
            let cached_json = cached_text
                .as_deref()
                .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok());
            let cached_ini = cached_text.as_deref().map(parse_ini_file);

            let mut game_had_unlock = false;

            for rule in &manifest.rules {
                let ach_id = upsert_achievement_definition(
                    conn,
                    &UpsertAchievementDef {
                        game_id: game.id.clone(),
                        external_key: rule.external_key.clone(),
                        source: "local_plugin".to_string(),
                        name: rule.name.clone(),
                        description: rule.description.clone(),
                        icon_unlocked_path: None,
                        icon_locked_path: None,
                        global_unlock_percent: None,
                        is_hidden: rule.is_hidden,
                        max_progress: rule.max_progress.max(1),
                    },
                )?;
                achievements_registered += 1;

                let (is_unlocked, progress) = evaluate_rule(
                    &rule.match_rule,
                    rule.max_progress.max(1),
                    resolved_target.as_deref(),
                    cached_text.as_deref(),
                    cached_json.as_ref(),
                    cached_ini.as_ref(),
                );

                if is_unlocked {
                    let shot = capture_memory(&game.id, &rule.external_key);
                    if let Some(ev) = record_unlock(conn, &ach_id, None, shot.as_deref())? {
                        newly_unlocked += 1;
                        game_had_unlock = true;
                        unlocked_events.push(ev);
                    }
                } else if progress > 0 {
                    set_locked_progress(conn, &ach_id, progress)?;
                    progress_updated += 1;
                }
            }

            if game_had_unlock {
                let inko_shot = capture_memory(&game.id, "inko_perfect");
                if let Some(inko_ev) =
                    check_and_award_inko_perfect(conn, &game.id, inko_shot.as_deref())?
                {
                    inko_awarded += 1;
                    unlocked_events.push(inko_ev);
                }
            }
        }
    }

    Ok(LocalPluginScanReport {
        plugins_evaluated,
        achievements_registered,
        newly_unlocked,
        progress_updated,
        inko_awarded,
        unlocked_events,
    })
}

fn validate_manifest(m: &LocalPluginManifest) -> AppResult<()> {
    if m.id.trim().is_empty() {
        return Err(AppError::Validation(
            "plugin id cannot be empty".to_string(),
        ));
    }
    if m.name.trim().is_empty() {
        return Err(AppError::Validation(
            "plugin name cannot be empty".to_string(),
        ));
    }
    if m.target_file.trim().is_empty() {
        return Err(AppError::Validation(
            "plugin targetFile cannot be empty".to_string(),
        ));
    }
    if m.rules.is_empty() {
        return Err(AppError::Validation(
            "plugin must define at least one achievement rule".to_string(),
        ));
    }
    for rule in &m.rules {
        if rule.external_key.trim().is_empty() || rule.name.trim().is_empty() {
            return Err(AppError::Validation(
                "every rule requires non-empty externalKey and name".to_string(),
            ));
        }
    }
    Ok(())
}

fn manifest_to_info(m: &LocalPluginManifest, path: &Path, enabled: bool) -> LocalPluginInfo {
    let game_match_label = if let Some(ref gid) = m.game_id {
        format!("Game ID: {gid}")
    } else if let Some(ref exe) = m.executable_name {
        format!("Executable: {exe}")
    } else if let Some(ref title) = m.game_title_contains {
        format!("Title contains: {title}")
    } else {
        "All matching paths".to_string()
    };

    LocalPluginInfo {
        id: m.id.clone(),
        name: m.name.clone(),
        version: m.version.clone(),
        author: m.author.clone(),
        entry_path: path.to_string_lossy().to_string(),
        enabled,
        rules_count: m.rules.len(),
        target_file: m.target_file.clone(),
        game_match_label,
    }
}

fn upsert_plugin_registry_row(
    conn: &Connection,
    manifest: &LocalPluginManifest,
    entry_path: &Path,
    enabled: bool,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO plugins (id, name, version, author, kind, entry_path, enabled, config_json, installed_at)
         VALUES (?1, ?2, ?3, ?4, 'achievement', ?5, ?6, '{}', ?7)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            version = excluded.version,
            author = excluded.author,
            entry_path = excluded.entry_path",
        params![
            manifest.id,
            manifest.name,
            manifest.version,
            manifest.author,
            entry_path.to_string_lossy().to_string(),
            if enabled { 1 } else { 0 },
            now
        ],
    )?;
    Ok(())
}

fn load_plugin_enabled_map(conn: &Connection) -> AppResult<HashMap<String, bool>> {
    let mut stmt = conn.prepare("SELECT id, enabled FROM plugins WHERE kind = 'achievement'")?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? != 0))
        })?
        .collect::<Result<HashMap<_, _>, _>>()?;
    Ok(rows)
}

fn load_games_for_plugins(
    conn: &Connection,
    game_id_filter: Option<&str>,
) -> AppResult<Vec<GameTargetRow>> {
    let (sql, filter_param) = if let Some(gid) = game_id_filter {
        (
            "SELECT id, title, executable_path, install_dir, save_game_dir FROM games WHERE id = ?1",
            Some(gid),
        )
    } else {
        (
            "SELECT id, title, executable_path, install_dir, save_game_dir FROM games",
            None,
        )
    };
    let mut stmt = conn.prepare(sql)?;
    let map_row = |row: &rusqlite::Row<'_>| {
        Ok(GameTargetRow {
            id: row.get(0)?,
            title: row.get(1)?,
            executable_path: row.get(2)?,
            install_dir: row.get(3)?,
            save_game_dir: row.get(4)?,
        })
    };
    let rows = if let Some(gid) = filter_param {
        stmt.query_map(params![gid], map_row)?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        stmt.query_map([], map_row)?
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(rows)
}

fn manifest_matches_game(m: &LocalPluginManifest, g: &GameTargetRow) -> bool {
    if let Some(ref gid) = m.game_id {
        if !gid.trim().is_empty() {
            return g.id == gid.trim();
        }
    }
    if let Some(ref exe_name) = m.executable_name {
        if !exe_name.trim().is_empty() {
            let Some(ref game_exe) = g.executable_path else {
                return false;
            };
            let actual = Path::new(game_exe)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            return actual.eq_ignore_ascii_case(exe_name.trim());
        }
    }
    if let Some(ref title_sub) = m.game_title_contains {
        if !title_sub.trim().is_empty() {
            return g
                .title
                .to_lowercase()
                .contains(&title_sub.trim().to_lowercase());
        }
    }
    false
}

fn resolve_target_path(template: &str, game: &GameTargetRow) -> Option<PathBuf> {
    let mut resolved = template.trim().to_string();
    if resolved.contains("{save_dir}") {
        let save_dir = game.save_game_dir.as_deref()?.trim();
        if save_dir.is_empty() {
            return None;
        }
        resolved = resolved.replace("{save_dir}", save_dir);
    }
    if resolved.contains("{install_dir}") {
        let install_dir = game.install_dir.as_deref()?.trim();
        if install_dir.is_empty() {
            return None;
        }
        resolved = resolved.replace("{install_dir}", install_dir);
    }
    Some(PathBuf::from(resolved))
}

fn evaluate_rule(
    rule: &LocalPluginMatch,
    max_progress: i64,
    target_path: Option<&Path>,
    raw_text: Option<&str>,
    parsed_json: Option<&serde_json::Value>,
    parsed_ini: Option<&HashMap<String, String>>,
) -> (bool, i64) {
    match rule.kind.trim().to_lowercase().as_str() {
        "json_value" => {
            let (Some(root), Some(path)) = (parsed_json, rule.json_path.as_deref()) else {
                return (false, 0);
            };
            let Some(val) = lookup_json_path(root, path) else {
                return (false, 0);
            };
            evaluate_value_condition(val, rule, max_progress)
        }
        "ini_key" => {
            let (Some(ini), Some(key)) = (parsed_ini, rule.ini_key.as_deref()) else {
                return (false, 0);
            };
            let lookup = match rule.ini_section.as_deref().map(str::trim) {
                Some(sec) if !sec.is_empty() => {
                    format!("{}.{}", sec.to_lowercase(), key.trim().to_lowercase())
                }
                _ => key.trim().to_lowercase(),
            };
            let Some(val_str) = ini.get(&lookup) else {
                return (false, 0);
            };
            if let Some(min_num) = rule.min_number {
                if let Ok(n) = val_str.parse::<f64>() {
                    let prog = (n.floor() as i64).clamp(0, max_progress);
                    return (n >= min_num, prog);
                }
                return (false, 0);
            }
            if let Some(ref eq) = rule.equals_value {
                let matched = val_str.eq_ignore_ascii_case(eq.trim());
                return (matched, if matched { max_progress } else { 0 });
            }
            let truthy = matches!(
                val_str.to_lowercase().as_str(),
                "1" | "true" | "yes" | "unlocked"
            );
            (truthy, if truthy { max_progress } else { 0 })
        }
        "log_contains" => {
            let (Some(text), Some(needle)) = (raw_text, rule.contains_text.as_deref()) else {
                return (false, 0);
            };
            let needle = needle.trim();
            if needle.is_empty() {
                return (false, 0);
            }
            let count = text.to_lowercase().matches(&needle.to_lowercase()).count() as i64;
            let needed = rule
                .min_number
                .map(|n| n.ceil() as i64)
                .unwrap_or(max_progress)
                .max(1);
            (count >= needed, count.clamp(0, max_progress))
        }
        "file_exists" => {
            let check_path = match (target_path, rule.relative_file.as_deref()) {
                (Some(base), Some(rel)) if !rel.trim().is_empty() => {
                    if base.is_dir() {
                        base.join(rel.trim())
                    } else {
                        base.parent()
                            .map(|p| p.join(rel.trim()))
                            .unwrap_or_else(|| PathBuf::from(rel.trim()))
                    }
                }
                (Some(base), _) => base.to_path_buf(),
                _ => return (false, 0),
            };
            let exists = check_path.exists();
            (exists, if exists { max_progress } else { 0 })
        }
        _ => (false, 0),
    }
}

fn lookup_json_path<'a>(
    root: &'a serde_json::Value,
    dot_path: &str,
) -> Option<&'a serde_json::Value> {
    let mut current = root;
    for segment in dot_path.split('.').filter(|s| !s.is_empty()) {
        current = current.get(segment)?;
    }
    Some(current)
}

fn evaluate_value_condition(
    val: &serde_json::Value,
    rule: &LocalPluginMatch,
    max_progress: i64,
) -> (bool, i64) {
    if let Some(min_num) = rule.min_number {
        let num = val
            .as_f64()
            .or_else(|| val.as_str().and_then(|s| s.parse::<f64>().ok()));
        if let Some(n) = num {
            let prog = (n.floor() as i64).clamp(0, max_progress);
            return (n >= min_num, prog);
        }
        return (false, 0);
    }

    if let Some(ref eq) = rule.equals_value {
        let as_str = match val {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Bool(b) => b.to_string(),
            serde_json::Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        let matched = as_str.eq_ignore_ascii_case(eq.trim());
        return (matched, if matched { max_progress } else { 0 });
    }

    let truthy = match val {
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0) > 0.0,
        serde_json::Value::String(s) => !s.trim().is_empty() && s != "0" && s != "false",
        serde_json::Value::Array(arr) => !arr.is_empty(),
        serde_json::Value::Object(map) => !map.is_empty(),
        serde_json::Value::Null => false,
    };
    (truthy, if truthy { max_progress } else { 0 })
}

fn parse_ini_file(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut section = String::new();

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_lowercase();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_lowercase();
            let val = v.trim().to_string();
            if section.is_empty() {
                map.insert(key, val);
            } else {
                map.insert(format!("{section}.{key}"), val.clone());
                map.entry(key).or_insert(val);
            }
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::achievements::list_achievements;
    use crate::db::queries::games::insert_game;
    use crate::db::Database;
    use crate::models::achievement::AchievementQueryInput;
    use crate::models::game::NewGameInput;
    use tempfile::tempdir;

    #[test]
    fn evaluates_json_ini_and_log_local_plugins_with_progress_and_dedupe() {
        let tmp = tempdir().expect("tmp");
        let plugins_dir = plugins_dir_from_data_dir(tmp.path());
        let save_dir = tmp.path().join("game_saves");
        fs::create_dir_all(&save_dir).expect("mkdir saves");

        fs::write(
            save_dir.join("save.json"),
            r#"{"stats": {"bossesDefeated": 1, "coins": 45}, "flags": {"tutorialDone": true}}"#,
        )
        .expect("write save.json");
        fs::write(save_dir.join("progress.ini"), "[Trophies]\nFIRST_WIN=1\n").expect("write ini");

        let db = Database::open_in_memory().expect("db");
        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Indie Dungeon".to_string(),
                        platform: "local".to_string(),
                        platform_app_id: None,
                        executable_path: Some(
                            tmp.path()
                                .join("indie_dungeon.exe")
                                .to_string_lossy()
                                .to_string(),
                        ),
                        install_dir: Some(tmp.path().to_string_lossy().to_string()),
                        launch_args: None,
                        emulator_profile_id: None,
                        rom_path: None,
                        launch_uri: None,
                        game_size_bytes: None,
                        description: None,
                        developer: None,
                        publisher: None,
                        release_date: None,
                        release_year: None,
                        genres: None,
                        game_version: None,
                        save_game_dir: Some(save_dir.to_string_lossy().to_string()),
                        cover_path: None,
                        banner_path: None,
                        logo_path: None,
                    },
                )
            })
            .expect("insert game");

        let manifest_json = r#"{
            "id": "indie-dungeon-save-plugin",
            "name": "Indie Dungeon Save Reader",
            "version": "1.0.0",
            "author": "Community",
            "gameTitleContains": "Indie Dungeon",
            "targetFile": "{save_dir}/save.json",
            "rules": [
                {
                    "externalKey": "tutorial_done",
                    "name": "First Steps",
                    "description": "Finish the tutorial",
                    "maxProgress": 1,
                    "matchRule": { "kind": "json_value", "jsonPath": "flags.tutorialDone" }
                },
                {
                    "externalKey": "coins_100",
                    "name": "Treasure Hunter",
                    "description": "Collect 100 coins",
                    "maxProgress": 100,
                    "matchRule": { "kind": "json_value", "jsonPath": "stats.coins", "minNumber": 100 }
                }
            ]
        }"#;

        let info = db
            .with_conn(|conn| install_local_plugin_json(conn, &plugins_dir, manifest_json))
            .expect("install plugin");
        assert_eq!(info.rules_count, 2);

        let report1 = db
            .with_conn(|conn| {
                evaluate_local_plugins(conn, &plugins_dir, Some(&game.id), |_, _| None)
            })
            .expect("eval 1");
        assert_eq!(report1.plugins_evaluated, 1);
        assert_eq!(report1.newly_unlocked, 1);
        assert_eq!(report1.progress_updated, 1);
        assert_eq!(report1.inko_awarded, 0);

        let achs = db
            .with_conn(|conn| {
                list_achievements(
                    conn,
                    &AchievementQueryInput {
                        game_id: Some(game.id.clone()),
                        ..Default::default()
                    },
                )
            })
            .expect("list");
        let coins = achs
            .iter()
            .find(|a| a.external_key == "coins_100")
            .expect("coins");
        assert!(!coins.unlocked);
        assert_eq!(coins.current_progress, 45);
        assert_eq!(coins.source, "local_plugin");

        // Re-running with same save yields zero duplicate unlocks
        let report2 = db
            .with_conn(|conn| {
                evaluate_local_plugins(conn, &plugins_dir, Some(&game.id), |_, _| None)
            })
            .expect("eval 2");
        assert_eq!(report2.newly_unlocked, 0);

        // Reaching 100 coins unlocks second trophy AND triggers INKO Perfect Mastery
        fs::write(
            save_dir.join("save.json"),
            r#"{"stats": {"bossesDefeated": 1, "coins": 120}, "flags": {"tutorialDone": true}}"#,
        )
        .expect("update save.json");
        let report3 = db
            .with_conn(|conn| {
                evaluate_local_plugins(conn, &plugins_dir, Some(&game.id), |_, _| None)
            })
            .expect("eval 3");
        assert_eq!(report3.newly_unlocked, 1);
        assert_eq!(report3.inko_awarded, 1);
    }
}
