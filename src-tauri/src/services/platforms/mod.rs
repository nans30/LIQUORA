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
    let steam_owners = steam::build_steam_app_account_owners();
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
            let owner = if raw.platform == "steam" {
                steam_owners
                    .get(&raw.platform_app_id)
                    .map(|(_, o)| o.clone())
            } else {
                None
            };
            let enriched = enrich_with_duplicate_status(raw, "installed", 0, owner, &existing);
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
    let steam_owners = steam::build_steam_app_account_owners();
    let default_steam_persona = steam::detect_local_steam_account().map(|a| a.persona_name);

    // 1. Steam Owned / Uninstalled across ALL local Steam accounts (plus official Web API if configured)
    let mut seen_steam_ids = HashSet::new();
    let mut steam_found = 0usize;
    let mut steam_new = 0usize;
    let mut steam_note: Option<String> = None;

    match steam_api::fetch_owned_steam_games(db).await {
        Ok(owned_steam) => {
            for item in owned_steam {
                let app_id = item.appid.to_string();
                if installed_steam_ids.contains(&app_id) || !seen_steam_ids.insert(app_id.clone()) {
                    continue;
                }
                let title = item
                    .name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| format!("Steam App {app_id}"));
                let owner = steam_owners
                    .get(&app_id)
                    .map(|(_, o)| o.clone())
                    .or_else(|| default_steam_persona.clone());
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
                    owner,
                    &existing,
                );
                steam_found += 1;
                if !enriched.already_imported {
                    steam_new += 1;
                }
                detected_games.push(enriched);
            }
        }
        Err(err) => {
            steam_note = Some(err.to_string());
        }
    }

    // Also include uninstalled games from secondary Steam accounts found in local userdata
    let missing_secondary: Vec<(String, i64, String)> = steam_owners
        .iter()
        .filter_map(|(app_id, (mins, owner_label))| {
            if installed_steam_ids.contains(app_id) || !seen_steam_ids.insert(app_id.clone()) {
                return None;
            }
            Some((app_id.clone(), *mins, owner_label.clone()))
        })
        .collect();

    if !missing_secondary.is_empty() {
        let missing_ids: Vec<String> = missing_secondary
            .iter()
            .map(|(id, _, _)| id.clone())
            .collect();
        let browse_map = match crate::services::metadata::build_http_client() {
            Ok(client) => {
                crate::services::metadata::steam_store::fetch_steam_store_browse_batch(
                    &client,
                    &missing_ids,
                )
                .await
            }
            Err(_) => HashMap::new(),
        };

        for (app_id, mins, owner_label) in missing_secondary {
            let resolved_title = browse_map
                .get(&app_id)
                .and_then(|item| item.name.clone())
                .unwrap_or_else(|| format!("Steam App {app_id}"));
            let raw = RawPlatformGame {
                title: resolved_title,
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
                mins.max(0) * 60,
                Some(owner_label),
                &existing,
            );
            steam_found += 1;
            if !enriched.already_imported {
                steam_new += 1;
            }
            detected_games.push(enriched);
        }
    }

    let steam_accounts_count = steam::detect_all_local_steam_accounts().len();
    statuses.push(PlatformStatusSummary {
        platform: "steam".to_string(),
        label: if steam_accounts_count > 1 {
            format!("Steam ({steam_accounts_count} Accounts)")
        } else {
            "Steam (Owned)".to_string()
        },
        detected_launcher: steam_found > 0 || steam_accounts_count > 0,
        games_found: steam_found,
        new_games: steam_new,
        note: if steam_found > 0 {
            None
        } else {
            steam_note
                .or_else(|| Some("All owned Steam games are already installed locally".to_string()))
        },
    });

    // 2. Epic Games Owned / Uninstalled via local catcache.bin (Zero API key)
    let (epic_detected, epic_owned, epic_note) =
        epic::detect_epic_owned_uninstalled_games(&installed_epic_ids);
    let mut epic_found = 0usize;
    let mut epic_new = 0usize;
    for raw in epic_owned {
        let enriched = enrich_with_duplicate_status(raw, "uninstalled", 0, None, &existing);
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
                if target_status == "uninstalled"
                    || item.platform_playtime_seconds > 0
                    || item.account_owner.is_some()
                {
                    let _ = conn.execute(
                        "UPDATE games SET status = ?1, platform_playtime_seconds = ?2, account_owner = COALESCE(?3, account_owner) WHERE id = ?4",
                        params![
                            target_status,
                            item.platform_playtime_seconds.max(0),
                            item.account_owner,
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
    account_owner: Option<String>,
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
        account_owner,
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
            account_owner: Some("BakmieKering".to_string()),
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
            Some("BakmieKering".to_string()),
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
            account_owner: Some("AltAccount".to_string()),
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
