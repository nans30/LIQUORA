use std::collections::HashMap;
use std::fs;
use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::queries::collections::{create_collection, list_collections, set_game_collections};
use crate::db::queries::emulators::{create_emulator_profile, list_emulator_profiles};
use crate::db::queries::games::{get_game_detail, insert_game};
use crate::db::queries::profile::{get_profile, update_profile};
use crate::db::queries::scan_dirs::{add_scan_directory, list_scan_directories};
use crate::error::{AppError, AppResult};
use crate::models::collection::{CreateCollectionInput, SetGameCollectionsInput};
use crate::models::emulator::{CreateEmulatorProfileInput, EmulatorProfile};
use crate::models::game::{GameDetail, NewGameInput};
use crate::models::profile::{UpdateProfileInput, UserProfile};
use crate::models::scanner::{AddScanDirectoryInput, ScanDirectory};
use crate::models::vault::{LibraryBackupExportReport, LibraryBackupImportReport};
use crate::services::achievements::portability::{
    export_achievements_json, import_achievements_json,
};

const LIBRARY_BACKUP_FORMAT: &str = "liquora-library-backup";
const LIBRARY_BACKUP_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExportedCollection {
    id: String,
    name: String,
    description: String,
    accent_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LibraryBackupBundle {
    format: String,
    schema_version: u32,
    exported_at: String,
    profile: UserProfile,
    games: Vec<GameDetail>,
    collections: Vec<ExportedCollection>,
    emulators: Vec<EmulatorProfile>,
    scan_directories: Vec<ScanDirectory>,
    achievements_json: String,
}

pub fn export_full_library_json(
    conn: &Connection,
) -> AppResult<(String, usize, usize, usize, usize)> {
    let profile = get_profile(conn)?;
    let collections: Vec<ExportedCollection> = list_collections(conn)?
        .into_iter()
        .map(|c| ExportedCollection {
            id: c.id,
            name: c.name,
            description: c.description,
            accent_color: c.accent_color,
        })
        .collect();
    let emulators = list_emulator_profiles(conn)?;
    let scan_directories = list_scan_directories(conn)?;

    let mut id_stmt =
        conn.prepare("SELECT id FROM games ORDER BY sort_title COLLATE NOCASE ASC")?;
    let game_ids: Vec<String> = id_stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    drop(id_stmt);

    let mut games = Vec::with_capacity(game_ids.len());
    for gid in game_ids {
        games.push(get_game_detail(conn, &gid)?);
    }

    let achievements_json = export_achievements_json(conn)?;
    let achievements_count: usize = serde_json::from_str::<serde_json::Value>(&achievements_json)
        .ok()
        .and_then(|v| v.get("items")?.as_array().map(Vec::len))
        .unwrap_or(0);

    let games_count = games.len();
    let collections_count = collections.len();
    let emulators_count = emulators.len();

    let bundle = LibraryBackupBundle {
        format: LIBRARY_BACKUP_FORMAT.to_string(),
        schema_version: LIBRARY_BACKUP_VERSION,
        exported_at: Utc::now().to_rfc3339(),
        profile,
        games,
        collections,
        emulators,
        scan_directories,
        achievements_json,
    };

    let serialized = serde_json::to_string_pretty(&bundle)?;
    Ok((
        serialized,
        games_count,
        collections_count,
        emulators_count,
        achievements_count,
    ))
}

pub fn export_full_library_to_file(
    conn: &Connection,
    file_path: &Path,
) -> AppResult<LibraryBackupExportReport> {
    let (serialized, games_count, collections_count, emulators_count, achievements_count) =
        export_full_library_json(conn)?;

    if let Some(parent) = file_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(file_path, serialized.as_bytes())?;

    Ok(LibraryBackupExportReport {
        file_path: file_path.to_string_lossy().to_string(),
        games_count,
        collections_count,
        emulators_count,
        achievements_count,
        bytes_written: serialized.len(),
    })
}

pub fn import_full_library_from_file(
    conn: &Connection,
    file_path: &Path,
) -> AppResult<LibraryBackupImportReport> {
    let raw = fs::read_to_string(file_path)?;
    import_full_library_json(conn, &raw)
}

pub fn import_full_library_json(
    conn: &Connection,
    raw_json: &str,
) -> AppResult<LibraryBackupImportReport> {
    let bundle: LibraryBackupBundle = serde_json::from_str(raw_json)
        .map_err(|e| AppError::Validation(format!("Invalid LIQUORA library backup JSON: {e}")))?;

    if bundle.format != LIBRARY_BACKUP_FORMAT {
        return Err(AppError::Validation(format!(
            "Unsupported backup format '{}'; expected '{}'",
            bundle.format, LIBRARY_BACKUP_FORMAT
        )));
    }

    // 1. Restore profile if current profile is still default "Player"
    if let Ok(current_profile) = get_profile(conn) {
        if current_profile.username == "Player"
            && current_profile.bio.is_empty()
            && !bundle.profile.username.trim().is_empty()
        {
            let _ = update_profile(
                conn,
                &UpdateProfileInput {
                    username: bundle.profile.username.clone(),
                    bio: bundle.profile.bio.clone(),
                    avatar_path: bundle.profile.avatar_path.clone(),
                    banner_path: bundle.profile.banner_path.clone(),
                },
            );
        }
    }

    // 2. Restore emulators (deduplicated by name)
    let mut existing_emus: HashMap<String, String> = list_emulator_profiles(conn)?
        .into_iter()
        .map(|e| (e.name.to_lowercase(), e.id))
        .collect();
    let mut emu_id_map: HashMap<String, String> = HashMap::new();
    let mut emulators_imported = 0usize;

    for emu in &bundle.emulators {
        if let Some(existing_id) = existing_emus.get(&emu.name.to_lowercase()) {
            emu_id_map.insert(emu.id.clone(), existing_id.clone());
            continue;
        }
        if let Ok(created) = create_emulator_profile(
            conn,
            &CreateEmulatorProfileInput {
                name: emu.name.clone(),
                executable_path: emu.executable_path.clone(),
                default_args_template: Some(emu.default_args_template.clone()),
                rom_extensions: emu.rom_extensions.clone(),
                working_dir: emu.working_dir.clone(),
            },
        ) {
            existing_emus.insert(created.name.to_lowercase(), created.id.clone());
            emu_id_map.insert(emu.id.clone(), created.id);
            emulators_imported += 1;
        }
    }

    // 3. Restore collections (deduplicated by name)
    let mut existing_cols: HashMap<String, String> = list_collections(conn)?
        .into_iter()
        .map(|c| (c.name.to_lowercase(), c.id))
        .collect();
    let mut col_id_map: HashMap<String, String> = HashMap::new();
    let mut collections_imported = 0usize;

    for col in &bundle.collections {
        if let Some(existing_id) = existing_cols.get(&col.name.to_lowercase()) {
            col_id_map.insert(col.id.clone(), existing_id.clone());
            continue;
        }
        if let Ok(created) = create_collection(
            conn,
            &CreateCollectionInput {
                name: col.name.clone(),
                description: Some(col.description.clone()),
                accent_color: col.accent_color.clone(),
            },
        ) {
            existing_cols.insert(created.name.to_lowercase(), created.id.clone());
            col_id_map.insert(col.id.clone(), created.id);
            collections_imported += 1;
        }
    }

    // 4. Restore scan directories
    let mut scan_dirs_imported = 0usize;
    for dir in &bundle.scan_directories {
        if add_scan_directory(
            conn,
            &AddScanDirectoryInput {
                path: dir.path.clone(),
                platform_hint: Some(dir.platform_hint.clone()),
                recursive: Some(dir.recursive),
            },
        )
        .is_ok()
        {
            scan_dirs_imported += 1;
        }
    }

    // 5. Restore games with full notes, favorite/hidden flags, playtime, and collection links
    let mut games_imported = 0usize;
    let mut games_skipped = 0usize;

    for g in &bundle.games {
        let mapped_emu = g
            .emulator_profile_id
            .as_ref()
            .and_then(|old_id| emu_id_map.get(old_id).cloned());

        let inserted = insert_game(
            conn,
            &NewGameInput {
                title: g.title.clone(),
                platform: g.platform.clone(),
                platform_app_id: g.platform_app_id.clone(),
                executable_path: g.executable_path.clone(),
                install_dir: g.install_dir.clone(),
                launch_args: g.launch_args.clone(),
                emulator_profile_id: mapped_emu,
                rom_path: g.rom_path.clone(),
                launch_uri: g.launch_uri.clone(),
                game_size_bytes: Some(g.game_size_bytes),
                description: g.description.clone(),
                developer: g.developer.clone(),
                publisher: g.publisher.clone(),
                release_date: g.release_date.clone(),
                release_year: g.release_year,
                genres: Some(g.genres.clone()),
                game_version: g.game_version.clone(),
                save_game_dir: g.save_game_dir.clone(),
                cover_path: g.cover_path.clone(),
                banner_path: g.banner_path.clone(),
                logo_path: g.logo_path.clone(),
            },
        );

        let Ok(created) = inserted else {
            games_skipped += 1;
            continue;
        };

        // Preserve user flags, notes, playtime, and system requirements
        let req_json = g
            .system_requirements
            .as_ref()
            .and_then(|r| serde_json::to_string(r).ok());
        let _ = conn.execute(
            "UPDATE games
             SET personal_notes = ?1,
                 local_playtime_seconds = ?2,
                 platform_playtime_seconds = ?3,
                 last_played_at = ?4,
                 is_favorite = ?5,
                 is_hidden = ?6,
                 system_requirements_json = COALESCE(?7, system_requirements_json),
                 working_dir = COALESCE(?8, working_dir)
             WHERE id = ?9",
            params![
                g.personal_notes,
                g.local_playtime_seconds,
                g.platform_playtime_seconds,
                g.last_played_at,
                if g.is_favorite { 1 } else { 0 },
                if g.is_hidden { 1 } else { 0 },
                req_json,
                g.working_dir,
                created.id
            ],
        );

        // Restore extra screenshots/trailers
        let now = Utc::now().to_rfc3339();
        for m in &g.media {
            if matches!(m.kind.as_str(), "screenshot" | "trailer") {
                let _ = conn.execute(
                    "INSERT INTO game_media (id, game_id, kind, source, file_path, remote_url, is_primary, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)",
                    params![
                        Uuid::new_v4().to_string(),
                        created.id,
                        m.kind,
                        m.source,
                        m.file_path,
                        m.remote_url,
                        now
                    ],
                );
            }
        }

        // Restore collection assignments
        let mapped_cols: Vec<String> = g
            .collection_ids
            .iter()
            .filter_map(|old_cid| col_id_map.get(old_cid).cloned())
            .collect();
        if !mapped_cols.is_empty() {
            let _ = set_game_collections(
                conn,
                &SetGameCollectionsInput {
                    game_id: created.id.clone(),
                    collection_ids: mapped_cols,
                },
            );
        }

        games_imported += 1;
    }

    // 6. Import achievements with deduplication & source integrity
    let ach_report = if !bundle.achievements_json.trim().is_empty() {
        import_achievements_json(conn, &bundle.achievements_json)?
    } else {
        crate::models::achievement::AchievementImportReport {
            imported_definitions: 0,
            imported_unlocks: 0,
            skipped_duplicates: 0,
            unmatched_games: 0,
        }
    };

    Ok(LibraryBackupImportReport {
        games_imported,
        games_skipped,
        collections_imported,
        emulators_imported,
        scan_dirs_imported,
        achievements_imported: ach_report.imported_definitions,
        unlocks_imported: ach_report.imported_unlocks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::achievements::create_local_achievement;
    use crate::db::queries::games::toggle_game_favorite;
    use crate::db::Database;
    use crate::models::achievement::CreateLocalAchievementInput;
    use tempfile::tempdir;

    #[test]
    fn exports_and_restores_full_library_with_collections_notes_and_trophies() {
        let tmp = tempdir().expect("tmp");
        let backup_file = tmp.path().join("liquora-library.json");

        let db1 = Database::open_in_memory().expect("db1");
        let col = db1
            .with_conn(|conn| {
                create_collection(
                    conn,
                    &CreateCollectionInput {
                        name: "Indie Gems".to_string(),
                        description: Some("Handcrafted favorites".to_string()),
                        accent_color: None,
                    },
                )
            })
            .expect("col");

        let game = db1
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Celeste".to_string(),
                        platform: "local".to_string(),
                        platform_app_id: None,
                        executable_path: Some(r"D:\Games\Celeste\Celeste.exe".to_string()),
                        install_dir: Some(r"D:\Games\Celeste".to_string()),
                        launch_args: None,
                        emulator_profile_id: None,
                        rom_path: None,
                        launch_uri: None,
                        game_size_bytes: Some(1_200_000_000),
                        description: Some("Climb Celeste Mountain".to_string()),
                        developer: Some("Maddy Makes Games".to_string()),
                        publisher: None,
                        release_date: Some("2018-01-25".to_string()),
                        release_year: Some(2018),
                        genres: Some(vec!["Platformer".to_string()]),
                        game_version: Some("1.4.0.0".to_string()),
                        save_game_dir: Some(r"D:\Games\Celeste\Saves".to_string()),
                        cover_path: None,
                        banner_path: None,
                        logo_path: None,
                    },
                )
            })
            .expect("game");

        db1.with_conn(|conn| toggle_game_favorite(conn, &game.id))
            .expect("fav");
        db1.with_conn(|conn| {
            set_game_collections(
                conn,
                &SetGameCollectionsInput {
                    game_id: game.id.clone(),
                    collection_ids: vec![col.id.clone()],
                },
            )
        })
        .expect("assign col");
        db1.with_conn(|conn| {
            create_local_achievement(
                conn,
                &CreateLocalAchievementInput {
                    game_id: game.id.clone(),
                    external_key: Some("summit".to_string()),
                    name: "Reach the Summit".to_string(),
                    description: Some("Finish Chapter 7".to_string()),
                    is_hidden: Some(false),
                    max_progress: Some(1),
                    unlock_now: Some(true),
                },
                None,
            )
        })
        .expect("ach");

        let export_rep = db1
            .with_conn(|conn| export_full_library_to_file(conn, &backup_file))
            .expect("export");
        assert_eq!(export_rep.games_count, 1);
        assert_eq!(export_rep.collections_count, 1);
        assert_eq!(export_rep.achievements_count, 1);
        assert!(backup_file.exists());

        // Restore into a completely fresh SQLite database
        let db2 = Database::open_in_memory().expect("db2");
        let import_rep = db2
            .with_conn(|conn| import_full_library_from_file(conn, &backup_file))
            .expect("import");
        assert_eq!(import_rep.games_imported, 1);
        assert_eq!(import_rep.collections_imported, 1);
        assert_eq!(import_rep.achievements_imported, 1);
        assert_eq!(import_rep.unlocks_imported, 1);

        // Re-importing same file skips duplicates cleanly
        let import_rep2 = db2
            .with_conn(|conn| import_full_library_from_file(conn, &backup_file))
            .expect("import 2");
        assert_eq!(import_rep2.games_imported, 0);
        assert_eq!(import_rep2.games_skipped, 1);
    }
}
