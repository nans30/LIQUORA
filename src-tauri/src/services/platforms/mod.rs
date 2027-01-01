pub mod epic;
pub mod other_launchers;
pub mod steam;
pub mod steam_api;

use std::collections::{HashMap, HashSet};

use rusqlite::{params, Connection};

use crate::db::queries::games;
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::game::NewGameInput;
use crate::models::platform::{
    ImportPlatformGameInput, PlatformDetectedGame, PlatformDetectionReport, PlatformStatusSummary,
};
use crate::models::scanner::ImportSummary;
use crate::services::platforms::steam::RawPlatformGame;

type DetectorFn = fn() -> (bool, Vec<RawPlatformGame>, Option<String>);

const PLATFORM_DETECTORS: &[(&str, &str, DetectorFn)] = &[
    ("steam", "Steam", steam::detect_steam_games),
    ("epic", "Epic Games", epic::detect_epic_games),
    ("gog", "GOG", other_launchers::detect_gog_games),
    (
        "ubisoft",
        "Ubisoft Connect",
        other_launchers::detect_ubisoft_games,
    ),
    ("ea", "EA App", other_launchers::detect_ea_games),
    ("xbox", "Xbox Game Pass", other_launchers::detect_xbox_games),
];

pub fn detect_installed_platforms(
    conn: &Connection,
    filter_platforms: Option<&[String]>,
) -> AppResult<PlatformDetectionReport> {
    let existing = load_existing_platform_index(conn)?;
    let mut statuses = Vec::new();
    let mut detected_games = Vec::new();

    for &(platform_id, label, detector) in PLATFORM_DETECTORS {
        if let Some(allowed) = filter_platforms {
            if !allowed.is_empty() && !allowed.iter().any(|p| p == platform_id) {
                continue;
            }
        }

        let (detected_launcher, raw_games, note) = detector();
        let mut new_count = 0usize;

        for raw in raw_games {
            let enriched = enrich_with_duplicate_status(raw, "installed", 0, &existing);
            if !enriched.already_imported {
                new_count += 1;
            }
            detected_games.push(enriched);
        }

        let games_found = detected_games
            .iter()
            .filter(|g| g.platform == platform_id)
            .count();

        statuses.push(PlatformStatusSummary {
            platform: platform_id.to_string(),
            label: label.to_string(),
            detected_launcher,
            games_found,
            new_games: new_count,
            note,
        });
    }

    detected_games.sort_by_key(|a| a.title.to_lowercase());

    Ok(PlatformDetectionReport {
        platforms: statuses,
        games: detected_games,
    })
}

pub async fn detect_owned_uninstalled_platforms(
    db: &Database,
) -> AppResult<PlatformDetectionReport> {
    let existing = db.with_conn(load_existing_platform_index)?;

    let (_, installed_steam, _) = steam::detect_steam_games();
    let installed_steam_ids: HashSet<String> = installed_steam
        .into_iter()
        .map(|g| g.platform_app_id)
        .collect();

    let (_, installed_epic, _) = epic::detect_epic_games();
    let installed_epic_ids: HashSet<String> = installed_epic
        .into_iter()
        .map(|g| g.platform_app_id)
        .collect();

    let mut statuses = Vec::new();
    let mut detected_games = Vec::new();

    // 1. Steam Owned / Uninstalled via official Steam Web API (GetOwnedGames)
    match steam_api::fetch_owned_steam_games(db).await {
        Ok(owned_steam) => {
            let mut found = 0usize;
            let mut new_count = 0usize;
            for item in owned_steam {
                let app_id = item.appid.to_string();
                if installed_steam_ids.contains(&app_id) {
                    continue;
                }
                let title = item
                    .name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| format!("Steam App {app_id}"));
                let raw = RawPlatformGame {
                    title,
                    platform: "steam".to_string(),
                    platform_app_id: app_id.clone(),
                    install_dir: String::new(),
                    executable_path: None,
                    launch_uri: Some(format!("steam://install/{app_id}")),
                    size_bytes: 0,
                    game_version: None,
                };
                let enriched = enrich_with_duplicate_status(
                    raw,
                    "uninstalled",
                    item.playtime_forever.max(0) * 60,
                    &existing,
                );
                found += 1;
                if !enriched.already_imported {
                    new_count += 1;
                }
                detected_games.push(enriched);
            }
            statuses.push(PlatformStatusSummary {
                platform: "steam".to_string(),
                label: "Steam (Owned)".to_string(),
                detected_launcher: true,
                games_found: found,
                new_games: new_count,
                note: if found == 0 {
                    Some("All owned Steam games are already installed locally".to_string())
                } else {
                    None
                },
            });
        }
        Err(err) => {
            statuses.push(PlatformStatusSummary {
                platform: "steam".to_string(),
                label: "Steam (Owned)".to_string(),
                detected_launcher: false,
                games_found: 0,
                new_games: 0,
                note: Some(err.to_string()),
            });
        }
    }

    // 2. Epic Games Owned / Uninstalled via local catcache.bin (Zero API key)
    let (epic_detected, epic_owned, epic_note) =
        epic::detect_epic_owned_uninstalled_games(&installed_epic_ids);
    let mut epic_found = 0usize;
    let mut epic_new = 0usize;
    for raw in epic_owned {
        let enriched = enrich_with_duplicate_status(raw, "uninstalled", 0, &existing);
        epic_found += 1;
        if !enriched.already_imported {
            epic_new += 1;
        }
        detected_games.push(enriched);
    }
    statuses.push(PlatformStatusSummary {
        platform: "epic".to_string(),
        label: "Epic Games (Owned)".to_string(),
        detected_launcher: epic_detected,
        games_found: epic_found,
        new_games: epic_new,
        note: epic_note,
    });

    detected_games.sort_by_key(|a| a.title.to_lowercase());

    Ok(PlatformDetectionReport {
        platforms: statuses,
        games: detected_games,
    })
}

pub fn import_platform_games(
    conn: &Connection,
    items: &[ImportPlatformGameInput],
) -> AppResult<ImportSummary> {
    let mut summary = ImportSummary {
        imported_count: 0,
        skipped_duplicates: 0,
        errors: Vec::new(),
        imported_game_ids: Vec::new(),
    };

    for item in items {
        let install_dir = (!item.install_dir.trim().is_empty()).then(|| item.install_dir.clone());
        let input = NewGameInput {
            title: item.title.clone(),
            platform: item.platform.clone(),
            platform_app_id: Some(item.platform_app_id.clone()),
            executable_path: item.executable_path.clone(),
            install_dir,
            launch_args: None,
            emulator_profile_id: None,
            rom_path: None,
            launch_uri: item.launch_uri.clone(),
            game_size_bytes: Some(item.size_bytes),
            description: None,
            developer: None,
            publisher: None,
            release_date: None,
            release_year: None,
            genres: None,
            game_version: item.game_version.clone(),
            save_game_dir: None,
            cover_path: None,
            banner_path: None,
            logo_path: None,
        };

        match games::insert_game(conn, &input) {
            Ok(record) => {
                let target_status = if item.status == "uninstalled" {
                    "uninstalled"
                } else {
                    "installed"
                };
                if target_status == "uninstalled" || item.platform_playtime_seconds > 0 {
                    let _ = conn.execute(
                        "UPDATE games SET status = ?1, platform_playtime_seconds = ?2 WHERE id = ?3",
                        params![
                            target_status,
                            item.platform_playtime_seconds.max(0),
                            record.id
                        ],
                    );
                }
                summary.imported_count += 1;
                summary.imported_game_ids.push(record.id);
            }
            Err(AppError::Validation(msg)) if msg.contains("duplicate game detected") => {
                summary.skipped_duplicates += 1;
            }
            Err(err) => {
                summary.errors.push(format!("{}: {}", item.title, err));
            }
        }
    }

    Ok(summary)
}

struct ExistingIndex {
    by_platform_app: HashMap<(String, String), String>,
    by_exe: HashMap<String, String>,
}

fn load_existing_platform_index(conn: &Connection) -> AppResult<ExistingIndex> {
    let mut by_platform_app = HashMap::new();
    let mut by_exe = HashMap::new();

    let mut stmt =
        conn.prepare("SELECT title, platform, platform_app_id, executable_path FROM games")?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, Option<String>>(3)?,
        ))
    })?;

    for row in rows {
        let (title, platform, app_id_opt, exe_opt) = row?;
        if let Some(app_id) = app_id_opt.filter(|s| !s.trim().is_empty()) {
            by_platform_app.insert((platform, app_id), title.clone());
        }
        if let Some(exe) = exe_opt.filter(|s| !s.trim().is_empty()) {
            by_exe.insert(exe.to_lowercase(), title);
        }
    }

    Ok(ExistingIndex {
        by_platform_app,
        by_exe,
    })
}

fn enrich_with_duplicate_status(
    raw: RawPlatformGame,
    status: &str,
    platform_playtime_seconds: i64,
    existing: &ExistingIndex,
) -> PlatformDetectedGame {
    let key = (raw.platform.clone(), raw.platform_app_id.clone());
    let (already_imported, duplicate_reason) =
        if let Some(title) = existing.by_platform_app.get(&key) {
            (true, Some(format!("Already in library as '{title}'")))
        } else if let Some(exe) = raw.executable_path.as_deref() {
            if let Some(title) = existing.by_exe.get(&exe.to_lowercase()) {
                (
                    true,
                    Some(format!("Executable already linked to '{title}'")),
                )
            } else {
                (false, None)
            }
        } else {
            (false, None)
        };

    PlatformDetectedGame {
        title: raw.title,
        platform: raw.platform,
        platform_app_id: raw.platform_app_id,
        install_dir: raw.install_dir,
        executable_path: raw.executable_path,
        launch_uri: raw.launch_uri,
        size_bytes: raw.size_bytes,
        game_version: raw.game_version,
        status: status.to_string(),
        platform_playtime_seconds,
        already_imported,
        duplicate_reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    #[test]
    fn platform_importer_inserts_and_deduplicates_cleanly() {
        let db = Database::open_in_memory().expect("db");

        let item = ImportPlatformGameInput {
            title: "Cyberpunk 2077".to_string(),
            platform: "steam".to_string(),
            platform_app_id: "1091500".to_string(),
            install_dir: "D:\\SteamLibrary\\steamapps\\common\\Cyberpunk 2077".to_string(),
            executable_path: Some(
                "D:\\SteamLibrary\\steamapps\\common\\Cyberpunk 2077\\bin\\x64\\Cyberpunk2077.exe"
                    .to_string(),
            ),
            launch_uri: Some("steam://rungameid/1091500".to_string()),
            size_bytes: 70_000_000_000,
            game_version: None,
            status: "installed".to_string(),
            platform_playtime_seconds: 0,
        };

        let first = db
            .with_conn(|conn| import_platform_games(conn, std::slice::from_ref(&item)))
            .expect("first import");
        assert_eq!(first.imported_count, 1);
        assert_eq!(first.skipped_duplicates, 0);

        let second = db
            .with_conn(|conn| import_platform_games(conn, std::slice::from_ref(&item)))
            .expect("second import");
        assert_eq!(second.imported_count, 0);
        assert_eq!(second.skipped_duplicates, 1);

        let idx = db
            .with_conn(load_existing_platform_index)
            .expect("load index");
        let enriched = enrich_with_duplicate_status(
            RawPlatformGame {
                title: item.title,
                platform: item.platform,
                platform_app_id: item.platform_app_id,
                install_dir: item.install_dir,
                executable_path: item.executable_path,
                launch_uri: item.launch_uri,
                size_bytes: item.size_bytes,
                game_version: None,
            },
            "installed",
            0,
            &idx,
        );
        assert!(enriched.already_imported);

        // Uninstalled owned game import preserves status = 'uninstalled' and platform playtime
        let uninstalled_item = ImportPlatformGameInput {
            title: "Elden Ring".to_string(),
            platform: "steam".to_string(),
            platform_app_id: "1245620".to_string(),
            install_dir: String::new(),
            executable_path: None,
            launch_uri: Some("steam://install/1245620".to_string()),
            size_bytes: 0,
            game_version: None,
            status: "uninstalled".to_string(),
            platform_playtime_seconds: 5400,
        };
        let imp = db
            .with_conn(|conn| import_platform_games(conn, &[uninstalled_item]))
            .expect("import uninstalled");
        assert_eq!(imp.imported_count, 1);
        let detail = db
            .with_conn(|conn| games::get_game_by_id(conn, &imp.imported_game_ids[0]))
            .expect("get uninstalled game");
        assert_eq!(detail.status, "uninstalled");
        assert_eq!(detail.platform_playtime_seconds, 5400);
    }
}
