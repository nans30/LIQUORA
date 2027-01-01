use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
use crate::models::metadata::GameMetadataPayload;
use crate::models::platform::{
    ImportPlatformGameInput, OneClickSyncReport, PlatformDetectionReport,
    SaveSteamIntegrationInput, SteamIntegrationConfig, SteamPlaytimeSyncReport,
};
use crate::models::scanner::ImportSummary;
use crate::services::achievements::steam;
use crate::services::metadata;
use crate::services::platforms::{self, steam_api};
use crate::state::AppState;

#[tauri::command]
pub fn detect_installed_platforms(
    state: State<'_, AppState>,
    platforms: Option<Vec<String>>,
) -> AppResult<PlatformDetectionReport> {
    state
        .db
        .with_conn(|conn| platforms::detect_installed_platforms(conn, platforms.as_deref()))
}

#[tauri::command]
pub async fn detect_owned_uninstalled_platforms(
    state: State<'_, AppState>,
) -> AppResult<PlatformDetectionReport> {
    platforms::detect_owned_uninstalled_platforms(&state.db).await
}

#[tauri::command]
pub fn import_platform_games(
    app_handle: AppHandle,
    state: State<'_, AppState>,
    items: Vec<ImportPlatformGameInput>,
) -> AppResult<ImportSummary> {
    let summary = state
        .db
        .with_conn(|conn| platforms::import_platform_games(conn, &items))?;

    if !summary.imported_game_ids.is_empty() {
        let db = Arc::clone(&state.db);
        let cache_dir = state.paths.cache_dir.clone();
        let ids = summary.imported_game_ids.clone();

        tauri::async_runtime::spawn(async move {
            let epic_art_map = platforms::epic::build_epic_catcache_artwork_map();
            let mut updated_since_emit = 0usize;
            for gid in ids {
                // Apply direct Epic catcache artwork immediately if this is an Epic game
                if let Ok((plat, Some(app_id))) = db.with_conn(|conn| {
                    conn.query_row(
                        "SELECT platform, platform_app_id FROM games WHERE id = ?1",
                        rusqlite::params![gid],
                        |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?)),
                    )
                    .map_err(crate::error::AppError::Database)
                }) {
                    if plat == "epic" {
                        if let Some(meta) = epic_art_map.get(&app_id) {
                            let payload = GameMetadataPayload {
                                provider: "epic_catcache".to_string(),
                                external_id: app_id,
                                title: None,
                                description: meta.description.clone(),
                                developer: meta.developer.clone(),
                                publisher: None,
                                release_date: None,
                                release_year: None,
                                genres: Vec::new(),
                                save_game_dir: None,
                                cover_url: meta.cover_url.clone(),
                                banner_url: meta.banner_url.clone(),
                                logo_url: meta.logo_url.clone(),
                                screenshot_urls: Vec::new(),
                            };
                            let _ = metadata::apply_metadata_payload(
                                &db, &cache_dir, &gid, &payload, true,
                            )
                            .await;
                        }
                    }
                }

                let synced_steam =
                    steam::sync_steam_game_achievements(&db, Some(&cache_dir), &gid, false)
                        .await
                        .is_ok();
                if !synced_steam {
                    // Fallback for non-Steam exclusives (e.g. Epic-only titles): fetch metadata & artwork
                    let _ = metadata::auto_fetch_and_apply_metadata(&db, &cache_dir, &gid).await;
                }
                updated_since_emit += 1;
                if updated_since_emit >= 2 {
                    let _ = app_handle.emit("liquora://downloads-updated", true);
                    updated_since_emit = 0;
                }
                tokio::time::sleep(Duration::from_millis(120)).await;
            }
            if updated_since_emit > 0 {
                let _ = app_handle.emit("liquora://downloads-updated", true);
            }
        });
    }

    Ok(summary)
}

#[tauri::command]
pub fn get_steam_integration_config(
    state: State<'_, AppState>,
) -> AppResult<SteamIntegrationConfig> {
    state.db.with_conn(steam_api::get_steam_integration_config)
}

#[tauri::command]
pub fn save_steam_integration_config(
    state: State<'_, AppState>,
    input: SaveSteamIntegrationInput,
) -> AppResult<SteamIntegrationConfig> {
    state
        .db
        .with_conn(|conn| steam_api::save_steam_integration_config(conn, &input))
}

#[tauri::command]
pub async fn sync_official_steam_playtime(
    state: State<'_, AppState>,
) -> AppResult<SteamPlaytimeSyncReport> {
    steam_api::sync_official_steam_playtime(&state.db).await
}

#[tauri::command]
pub async fn sync_all_games_full(
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<OneClickSyncReport> {
    // 1. Import any newly detected installed games across all supported launchers
    let installed_report = state
        .db
        .with_conn(|conn| platforms::detect_installed_platforms(conn, None))?;
    let installed_inputs: Vec<ImportPlatformGameInput> = installed_report
        .games
        .into_iter()
        .filter(|g| !g.already_imported)
        .map(|g| ImportPlatformGameInput {
            title: g.title,
            platform: g.platform,
            platform_app_id: g.platform_app_id,
            install_dir: g.install_dir,
            executable_path: g.executable_path,
            launch_uri: g.launch_uri,
            size_bytes: g.size_bytes,
            game_version: g.game_version,
            status: "installed".to_string(),
            platform_playtime_seconds: g.platform_playtime_seconds,
            account_owner: g.account_owner,
        })
        .collect();
    let installed_imported = if installed_inputs.is_empty() {
        0
    } else {
        state
            .db
            .with_conn(|conn| platforms::import_platform_games(conn, &installed_inputs))?
            .imported_count
    };

    // 2. Import any newly detected owned/uninstalled Steam & Epic games
    let uninstalled_imported = match platforms::detect_owned_uninstalled_platforms(&state.db).await
    {
        Ok(uninstalled_report) => {
            let inputs: Vec<ImportPlatformGameInput> = uninstalled_report
                .games
                .into_iter()
                .filter(|g| !g.already_imported)
                .map(|g| ImportPlatformGameInput {
                    title: g.title,
                    platform: g.platform,
                    platform_app_id: g.platform_app_id,
                    install_dir: g.install_dir,
                    executable_path: g.executable_path,
                    launch_uri: g.launch_uri,
                    size_bytes: g.size_bytes,
                    game_version: g.game_version,
                    status: "uninstalled".to_string(),
                    platform_playtime_seconds: g.platform_playtime_seconds,
                    account_owner: g.account_owner,
                })
                .collect();
            if inputs.is_empty() {
                0
            } else {
                state
                    .db
                    .with_conn(|conn| platforms::import_platform_games(conn, &inputs))?
                    .imported_count
            }
        }
        Err(_) => 0,
    };

    // 2.5 Backfill Steam account_owner for all existing Steam games in SQLite & purge deleted Steam # entries
    let steam_owners = platforms::steam::build_steam_app_account_owners();
    let _ = state.db.with_conn(|conn| {
        let _ = conn.execute(
            "DELETE FROM games WHERE platform = 'steam' AND status = 'uninstalled' AND account_owner LIKE 'Steam #%'",
            [],
        );
        let _ = conn.execute(
            "UPDATE games SET account_owner = NULL WHERE platform = 'steam' AND account_owner LIKE '%Steam #%'",
            [],
        );
        for (app_id, (_, owner_label)) in &steam_owners {
            let _ = conn.execute(
                "UPDATE games SET account_owner = ?1 WHERE platform = 'steam' AND platform_app_id = ?2",
                rusqlite::params![owner_label, app_id],
            );
        }
        Ok(())
    });

    // 3. Collect all games in library to enrich artwork, metadata, and trophies
    let (all_game_rows, total_library_games) = state.db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT g.id, g.platform, g.platform_app_id,
                    (SELECT COUNT(1) FROM game_media m WHERE m.game_id = g.id AND m.media_type = 'cover') AS has_cover
             FROM games g
             WHERE g.is_hidden = 0
             ORDER BY CASE WHEN g.status = 'installed' THEN 0 ELSE 1 END, g.added_at DESC",
        )?;
        let rows: Vec<(String, String, Option<String>, i64)> = stmt
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let total = rows.len();
        Ok((rows, total))
    })?;

    let queued_for_enrichment = all_game_rows.len();

    if !all_game_rows.is_empty() {
        let db = Arc::clone(&state.db);
        let cache_dir = state.paths.cache_dir.clone();
        tauri::async_runtime::spawn(async move {
            // Phase A: Instant Batch Artwork (Epic catcache.bin + Steam StoreBrowse 50-per-request)
            let epic_art_map = platforms::epic::build_epic_catcache_artwork_map();
            let steam_missing_ids: Vec<String> = all_game_rows
                .iter()
                .filter(|(_, plat, app_id, has_cover)| {
                    plat == "steam"
                        && *has_cover == 0
                        && app_id
                            .as_deref()
                            .is_some_and(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
                })
                .filter_map(|(_, _, app_id, _)| app_id.clone())
                .collect();

            let steam_browse_map = if !steam_missing_ids.is_empty() {
                match metadata::build_http_client() {
                    Ok(client) => {
                        metadata::steam_store::fetch_steam_store_browse_batch(
                            &client,
                            &steam_missing_ids,
                        )
                        .await
                    }
                    Err(_) => std::collections::HashMap::new(),
                }
            } else {
                std::collections::HashMap::new()
            };

            let mut phase_a_updates = 0usize;
            for (gid, plat, app_id_opt, has_cover) in &all_game_rows {
                let Some(app_id) = app_id_opt.as_deref().filter(|s| !s.is_empty()) else {
                    continue;
                };

                if plat == "epic" && *has_cover == 0 {
                    if let Some(meta) = epic_art_map.get(app_id) {
                        let payload = GameMetadataPayload {
                            provider: "epic_catcache".to_string(),
                            external_id: app_id.to_string(),
                            title: None,
                            description: meta.description.clone(),
                            developer: meta.developer.clone(),
                            publisher: None,
                            release_date: None,
                            release_year: None,
                            genres: Vec::new(),
                            save_game_dir: None,
                            cover_url: meta.cover_url.clone(),
                            banner_url: meta.banner_url.clone(),
                            logo_url: meta.logo_url.clone(),
                            screenshot_urls: Vec::new(),
                        };
                        if metadata::apply_metadata_payload(&db, &cache_dir, gid, &payload, true)
                            .await
                            .is_ok()
                        {
                            phase_a_updates += 1;
                        }
                    }
                } else if plat == "steam" && *has_cover == 0 {
                    if let Some(item) = steam_browse_map.get(app_id) {
                        let payload = GameMetadataPayload {
                            provider: "steam_browse".to_string(),
                            external_id: app_id.to_string(),
                            title: item.name.clone(),
                            description: None,
                            developer: None,
                            publisher: None,
                            release_date: None,
                            release_year: None,
                            genres: Vec::new(),
                            save_game_dir: None,
                            cover_url: item.cover_url.clone(),
                            banner_url: item.banner_url.clone(),
                            logo_url: item.logo_url.clone(),
                            screenshot_urls: Vec::new(),
                        };
                        if metadata::apply_metadata_payload(&db, &cache_dir, gid, &payload, true)
                            .await
                            .is_ok()
                        {
                            phase_a_updates += 1;
                        }
                    }
                }

                if phase_a_updates >= 4 {
                    let _ = app_handle.emit("liquora://downloads-updated", true);
                    phase_a_updates = 0;
                }
            }
            if phase_a_updates > 0 {
                let _ = app_handle.emit("liquora://downloads-updated", true);
            }

            // Phase B: Full Metadata + Multi-Account Trophy Sync with gentle pacing (avoids HTTP 429)
            let mut updated_since_emit = 0usize;
            for (gid, plat, _, _) in all_game_rows {
                let mut synced_steam =
                    steam::sync_steam_game_achievements(&db, Some(&cache_dir), &gid, false)
                        .await
                        .is_ok();
                if !synced_steam && plat == "steam" {
                    // Retry once after a brief backoff in case Steam rate-limited the first call
                    tokio::time::sleep(Duration::from_millis(350)).await;
                    synced_steam =
                        steam::sync_steam_game_achievements(&db, Some(&cache_dir), &gid, false)
                            .await
                            .is_ok();
                }
                if !synced_steam {
                    let _ = metadata::auto_fetch_and_apply_metadata(&db, &cache_dir, &gid).await;
                }
                updated_since_emit += 1;
                if updated_since_emit >= 2 {
                    let _ = app_handle.emit("liquora://downloads-updated", true);
                    updated_since_emit = 0;
                }
                tokio::time::sleep(Duration::from_millis(120)).await;
            }
            if updated_since_emit > 0 {
                let _ = app_handle.emit("liquora://downloads-updated", true);
            }
        });
    }

    Ok(OneClickSyncReport {
        installed_imported,
        uninstalled_imported,
        queued_for_enrichment,
        total_library_games,
    })
}
