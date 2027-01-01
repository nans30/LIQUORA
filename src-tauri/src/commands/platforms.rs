use std::sync::Arc;

use tauri::{AppHandle, Emitter, State};

use crate::error::AppResult;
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
            let mut updated_since_emit = 0usize;
            for gid in ids {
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
    let (all_game_ids, total_library_games) = state.db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id FROM games WHERE is_hidden = 0 ORDER BY CASE WHEN status = 'installed' THEN 0 ELSE 1 END, added_at DESC",
        )?;
        let ids: Vec<String> = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let total = ids.len();
        Ok((ids, total))
    })?;

    let queued_for_enrichment = all_game_ids.len();

    if !all_game_ids.is_empty() {
        let db = Arc::clone(&state.db);
        let cache_dir = state.paths.cache_dir.clone();
        tauri::async_runtime::spawn(async move {
            let mut updated_since_emit = 0usize;
            for gid in all_game_ids {
                let synced_steam =
                    steam::sync_steam_game_achievements(&db, Some(&cache_dir), &gid, false)
                        .await
                        .is_ok();
                if !synced_steam {
                    let _ = metadata::auto_fetch_and_apply_metadata(&db, &cache_dir, &gid).await;
                }
                updated_since_emit += 1;
                if updated_since_emit >= 2 {
                    let _ = app_handle.emit("liquora://downloads-updated", true);
                    updated_since_emit = 0;
                }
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
