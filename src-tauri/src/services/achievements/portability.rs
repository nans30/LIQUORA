use chrono::Utc;
use rusqlite::{params, Connection};

use crate::db::queries::achievements::{
    check_and_award_inko_perfect, record_unlock, set_locked_progress,
    upsert_achievement_definition, UpsertAchievementDef,
};
use crate::error::{AppError, AppResult};
use crate::models::achievement::{
    AchievementExportBundle, AchievementImportReport, ExportedAchievementItem,
};
use crate::services::achievements::rarity::INKO_PERFECT_EXTERNAL_KEY;

pub const EXPORT_FORMAT_NAME: &str = "liquora-ink-trophy";
pub const EXPORT_SCHEMA_VERSION: u32 = 1;

pub fn export_achievements_json(conn: &Connection) -> AppResult<String> {
    let mut stmt = conn.prepare(
        "SELECT
            a.game_id, g.title, g.platform, g.platform_app_id,
            a.external_key, a.source, a.name, a.description,
            a.global_unlock_percent, a.rarity_tier, a.xp_value,
            a.is_hidden, a.max_progress,
            COALESCE(u.current_progress, p.current_progress, 0),
            CASE WHEN u.id IS NOT NULL THEN 1 ELSE 0 END,
            u.unlocked_at, COALESCE(u.is_showcased, 0)
         FROM achievements a
         INNER JOIN games g ON g.id = a.game_id
         LEFT JOIN achievement_unlocks u ON u.achievement_id = a.id
         LEFT JOIN achievement_progress p ON p.achievement_id = a.id
         WHERE a.external_key != ?1
         ORDER BY g.title COLLATE NOCASE ASC, a.name COLLATE NOCASE ASC",
    )?;

    let items: Vec<ExportedAchievementItem> = stmt
        .query_map(params![INKO_PERFECT_EXTERNAL_KEY], |row| {
            Ok(ExportedAchievementItem {
                game_id: row.get(0)?,
                game_title: row.get(1)?,
                game_platform: row.get(2)?,
                platform_app_id: row.get(3)?,
                external_key: row.get(4)?,
                source: row.get(5)?,
                name: row.get(6)?,
                description: row.get(7)?,
                global_unlock_percent: row.get(8)?,
                rarity_tier: row.get(9)?,
                xp_value: row.get(10)?,
                is_hidden: row.get::<_, i64>(11)? != 0,
                max_progress: row.get(12)?,
                current_progress: row.get(13)?,
                unlocked: row.get::<_, i64>(14)? != 0,
                unlocked_at: row.get(15)?,
                is_showcased: row.get::<_, i64>(16)? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let bundle = AchievementExportBundle {
        format: EXPORT_FORMAT_NAME.to_string(),
        schema_version: EXPORT_SCHEMA_VERSION,
        exported_at: Utc::now().to_rfc3339(),
        items,
    };

    Ok(serde_json::to_string_pretty(&bundle)?)
}

pub fn import_achievements_json(
    conn: &Connection,
    raw_json: &str,
) -> AppResult<AchievementImportReport> {
    let bundle: AchievementExportBundle = serde_json::from_str(raw_json)
        .map_err(|e| AppError::Validation(format!("Invalid INK Trophy export JSON: {e}")))?;

    if bundle.format != EXPORT_FORMAT_NAME {
        return Err(AppError::Validation(format!(
            "Unsupported achievement bundle format '{}'; expected '{}'",
            bundle.format, EXPORT_FORMAT_NAME
        )));
    }

    let mut imported_definitions = 0usize;
    let mut imported_unlocks = 0usize;
    let mut skipped_duplicates = 0usize;
    let mut unmatched_games = 0usize;
    let mut touched_games = std::collections::HashSet::new();

    for item in &bundle.items {
        let Some(target_game_id) = resolve_local_game_id(conn, item)? else {
            unmatched_games += 1;
            continue;
        };

        // Integrity rule: never forge official_steam entries via arbitrary file import.
        let safe_source = match item.source.as_str() {
            "local_plugin" => "local_plugin",
            _ => "custom",
        };

        let ach_id = upsert_achievement_definition(
            conn,
            &UpsertAchievementDef {
                game_id: target_game_id.clone(),
                external_key: item.external_key.clone(),
                source: safe_source.to_string(),
                name: item.name.clone(),
                description: item.description.clone(),
                icon_unlocked_path: None,
                icon_locked_path: None,
                global_unlock_percent: item.global_unlock_percent,
                is_hidden: item.is_hidden,
                max_progress: item.max_progress.max(1),
            },
        )?;
        imported_definitions += 1;
        touched_games.insert(target_game_id.clone());

        if item.unlocked {
            match record_unlock(conn, &ach_id, item.unlocked_at.as_deref(), None)? {
                Some(_) => {
                    imported_unlocks += 1;
                    if item.is_showcased {
                        let _ = conn.execute(
                            "UPDATE achievement_unlocks SET is_showcased = 1 WHERE achievement_id = ?1",
                            params![ach_id],
                        );
                    }
                }
                None => {
                    skipped_duplicates += 1;
                }
            }
        } else if item.current_progress > 0 {
            set_locked_progress(conn, &ach_id, item.current_progress)?;
        }
    }

    for gid in touched_games {
        let _ = check_and_award_inko_perfect(conn, &gid, None)?;
    }

    Ok(AchievementImportReport {
        imported_definitions,
        imported_unlocks,
        skipped_duplicates,
        unmatched_games,
    })
}

fn resolve_local_game_id(
    conn: &Connection,
    item: &ExportedAchievementItem,
) -> AppResult<Option<String>> {
    // 1. Direct game_id match
    let direct: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT id FROM games WHERE id = ?1",
        params![item.game_id],
        |row| row.get(0),
    );
    if let Ok(id) = direct {
        return Ok(Some(id));
    }

    // 2. Platform + platform_app_id match
    if let Some(ref app_id) = item.platform_app_id {
        if !app_id.trim().is_empty() {
            let by_app: Result<String, rusqlite::Error> = conn.query_row(
                "SELECT id FROM games WHERE platform = ?1 AND platform_app_id = ?2",
                params![item.game_platform, app_id.trim()],
                |row| row.get(0),
            );
            if let Ok(id) = by_app {
                return Ok(Some(id));
            }
        }
    }

    // 3. Case-insensitive title match
    let by_title: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT id FROM games WHERE LOWER(title) = LOWER(?1) LIMIT 1",
        params![item.game_title],
        |row| row.get(0),
    );
    match by_title {
        Ok(id) => Ok(Some(id)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(err) => Err(AppError::Database(err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::achievements::{create_local_achievement, list_achievements};
    use crate::db::queries::games::insert_game;
    use crate::db::Database;
    use crate::models::achievement::{AchievementQueryInput, CreateLocalAchievementInput};
    use crate::models::game::NewGameInput;

    fn add_game(db: &Database, title: &str) -> String {
        db.with_conn(|conn| {
            let g = insert_game(
                conn,
                &NewGameInput {
                    title: title.to_string(),
                    platform: "local".to_string(),
                    platform_app_id: None,
                    executable_path: None,
                    install_dir: None,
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
                    save_game_dir: None,
                    cover_path: None,
                    banner_path: None,
                    logo_path: None,
                },
            )?;
            Ok(g.id)
        })
        .expect("insert")
    }

    #[test]
    fn round_trips_export_import_with_dedupe_and_source_integrity() {
        let db1 = Database::open_in_memory().expect("db1");
        let gid1 = add_game(&db1, "Hollow Knight");

        db1.with_conn(|conn| {
            create_local_achievement(
                conn,
                &CreateLocalAchievementInput {
                    game_id: gid1.clone(),
                    external_key: Some("hk_charm".to_string()),
                    name: "Charmed".to_string(),
                    description: Some("Acquire your first Charm".to_string()),
                    is_hidden: Some(false),
                    max_progress: Some(1),
                    unlock_now: Some(true),
                },
                None,
            )
        })
        .expect("create ach");

        let json = db1
            .with_conn(export_achievements_json)
            .expect("export json");

        // Import into a brand new database matching by game title
        let db2 = Database::open_in_memory().expect("db2");
        let gid2 = add_game(&db2, "Hollow Knight");

        let rep1 = db2
            .with_conn(|conn| import_achievements_json(conn, &json))
            .expect("import 1");
        assert_eq!(rep1.imported_definitions, 1);
        assert_eq!(rep1.imported_unlocks, 1);
        assert_eq!(rep1.skipped_duplicates, 0);

        // Re-importing same bundle prevents duplicates
        let rep2 = db2
            .with_conn(|conn| import_achievements_json(conn, &json))
            .expect("import 2");
        assert_eq!(rep2.imported_unlocks, 0);
        assert_eq!(rep2.skipped_duplicates, 1);

        let imported = db2
            .with_conn(|conn| {
                list_achievements(
                    conn,
                    &AchievementQueryInput {
                        game_id: Some(gid2.clone()),
                        ..Default::default()
                    },
                )
            })
            .expect("list");
        assert!(imported
            .iter()
            .any(|a| a.external_key == "hk_charm" && a.unlocked && a.source == "custom"));
    }
}
