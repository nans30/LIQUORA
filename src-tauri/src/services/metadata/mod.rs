pub mod artwork_cache;
pub mod external_providers;
pub mod pcgamingwiki;
pub mod steam_store;

use std::path::Path;
use std::time::Duration;

use chrono::Utc;
use rusqlite::{params, Connection};

use crate::db::queries::{downloads, games};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::game::{GameDetail, UpsertMediaInput};
use crate::models::metadata::{
    ApplyManualMatchInput, GameMetadataPayload, MetadataProvidersConfig, MetadataSearchCandidate,
    SaveMetadataProvidersInput,
};

const KEY_SGDB: &str = "provider.steamgriddbApiKey";
const KEY_RAWG: &str = "provider.rawgApiKey";
const KEY_IGDB_ID: &str = "provider.igdbClientId";
const KEY_IGDB_SECRET: &str = "provider.igdbClientSecret";

pub struct ProviderSecrets {
    pub steamgriddb_key: Option<String>,
    pub rawg_key: Option<String>,
    pub igdb_client_id: Option<String>,
    pub igdb_client_secret: Option<String>,
}

pub fn build_http_client() -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("LIQUORA-Desktop/0.1")
        .build()
        .map_err(|e| AppError::Internal(format!("HTTP client init failed: {e}")))
}

pub fn get_providers_config(
    conn: &Connection,
    cache_dir: &Path,
) -> AppResult<MetadataProvidersConfig> {
    let secrets = load_secrets(conn)?;
    let (artwork_cache_bytes, artwork_cached_files) =
        artwork_cache::inspect_artwork_cache(cache_dir);

    Ok(MetadataProvidersConfig {
        has_steamgriddb_key: secrets.steamgriddb_key.is_some(),
        has_rawg_key: secrets.rawg_key.is_some(),
        has_igdb_credentials: secrets.igdb_client_id.is_some()
            && secrets.igdb_client_secret.is_some(),
        artwork_cache_bytes,
        artwork_cached_files,
    })
}

pub fn save_providers_config(
    conn: &Connection,
    cache_dir: &Path,
    input: &SaveMetadataProvidersInput,
) -> AppResult<MetadataProvidersConfig> {
    save_opt_secret(conn, KEY_SGDB, &input.steamgriddb_api_key)?;
    save_opt_secret(conn, KEY_RAWG, &input.rawg_api_key)?;
    save_opt_secret(conn, KEY_IGDB_ID, &input.igdb_client_id)?;
    save_opt_secret(conn, KEY_IGDB_SECRET, &input.igdb_client_secret)?;
    get_providers_config(conn, cache_dir)
}

pub async fn search_metadata_candidates(
    db: &Database,
    query: &str,
    provider_filter: Option<&str>,
) -> AppResult<Vec<MetadataSearchCandidate>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }

    let client = build_http_client()?;
    let secrets = db.with_conn(load_secrets)?;
    let filter = provider_filter.unwrap_or("all");

    let mut results = Vec::new();

    if filter == "all" || filter == "steam" {
        if let Ok(mut items) = steam_store::search_steam_store(&client, q).await {
            results.append(&mut items);
        }
    }

    if (filter == "all" || filter == "steamgriddb") && secrets.steamgriddb_key.is_some() {
        if let Some(ref key) = secrets.steamgriddb_key {
            if let Ok(mut items) = external_providers::search_steamgriddb(&client, key, q).await {
                results.append(&mut items);
            }
        }
    }

    if (filter == "all" || filter == "igdb")
        && secrets.igdb_client_id.is_some()
        && secrets.igdb_client_secret.is_some()
    {
        if let (Some(ref cid), Some(ref sec)) =
            (&secrets.igdb_client_id, &secrets.igdb_client_secret)
        {
            if let Ok(mut items) = external_providers::search_igdb(&client, cid, sec, q).await {
                results.append(&mut items);
            }
        }
    }

    if (filter == "all" || filter == "rawg") && secrets.rawg_key.is_some() {
        if let Some(ref key) = secrets.rawg_key {
            if let Ok(mut items) = external_providers::search_rawg(&client, key, q).await {
                results.append(&mut items);
            }
        }
    }

    if filter == "all" || filter == "pcgamingwiki" {
        if let Ok(mut items) = pcgamingwiki::search_pcgamingwiki(&client, q).await {
            results.append(&mut items);
        }
    }

    Ok(results)
}

pub async fn fetch_metadata_for_provider(
    db: &Database,
    provider: &str,
    external_id: &str,
) -> AppResult<GameMetadataPayload> {
    let cache_key = format!("meta:v2:{provider}:{external_id}");
    if let Some(cached) = db.with_conn(|conn| downloads::get_cached_payload(conn, &cache_key))? {
        if let Ok(payload) = serde_json::from_str::<GameMetadataPayload>(&cached) {
            return Ok(payload);
        }
    }

    let client = build_http_client()?;
    let secrets = db.with_conn(load_secrets)?;

    let payload = match provider {
        "steam" => steam_store::fetch_steam_app_details(&client, external_id).await?,
        "pcgamingwiki" => pcgamingwiki::fetch_pcgamingwiki_details(&client, external_id).await?,
        "steamgriddb" => {
            let key = secrets.steamgriddb_key.ok_or_else(|| {
                AppError::Validation("SteamGridDB API key is not configured".to_string())
            })?;
            external_providers::fetch_steamgriddb_artwork(&client, &key, external_id).await?
        }
        "rawg" => {
            let key = secrets.rawg_key.ok_or_else(|| {
                AppError::Validation("RAWG API key is not configured".to_string())
            })?;
            external_providers::fetch_rawg_details(&client, &key, external_id).await?
        }
        "igdb" => {
            let (cid, sec) = match (secrets.igdb_client_id, secrets.igdb_client_secret) {
                (Some(c), Some(s)) => (c, s),
                _ => {
                    return Err(AppError::Validation(
                        "IGDB Client ID and Secret are not configured".to_string(),
                    ));
                }
            };
            external_providers::fetch_igdb_details(&client, &cid, &sec, external_id).await?
        }
        _ => {
            return Err(AppError::Validation(format!(
                "unsupported metadata provider '{provider}'"
            )));
        }
    };

    if let Ok(serialized) = serde_json::to_string(&payload) {
        let _ = db.with_conn(|conn| {
            downloads::put_cached_payload(conn, &cache_key, provider, &serialized, 72)
        });
    }

    Ok(payload)
}

pub async fn auto_fetch_and_apply_metadata(
    db: &Database,
    cache_dir: &Path,
    game_id: &str,
) -> AppResult<GameDetail> {
    let detail = db.with_conn(|conn| games::get_game_detail(conn, game_id))?;

    // 1. Direct Steam AppID match when game has a numeric Steam AppID (Steam or auto-identified local)
    let mut resolved: Option<GameMetadataPayload> = None;
    if let Some(ref app_id) = detail.platform_app_id {
        if !app_id.is_empty() && app_id.chars().all(|c| c.is_ascii_digit()) {
            resolved = fetch_metadata_for_provider(db, "steam", app_id).await.ok();
        }
    }

    // 2. Fallback provider search chain: Steam Store -> IGDB -> RAWG -> PCGamingWiki
    if resolved.is_none() {
        let candidates = search_metadata_candidates(db, &detail.title, Some("all")).await?;
        for provider_priority in ["steam", "igdb", "rawg", "pcgamingwiki"] {
            if let Some(cand) = candidates.iter().find(|c| c.provider == provider_priority) {
                if let Ok(payload) =
                    fetch_metadata_for_provider(db, &cand.provider, &cand.external_id).await
                {
                    resolved = Some(payload);
                    break;
                }
            }
        }
    }

    let payload = resolved.ok_or_else(|| {
        AppError::NotFound(format!(
            "No metadata match found across configured providers for '{}'",
            detail.title
        ))
    })?;

    apply_metadata_payload(db, cache_dir, game_id, &payload, true).await
}

pub async fn apply_manual_match(
    db: &Database,
    cache_dir: &Path,
    input: &ApplyManualMatchInput,
) -> AppResult<GameDetail> {
    let payload = fetch_metadata_for_provider(db, &input.provider, &input.external_id).await?;
    apply_metadata_payload(
        db,
        cache_dir,
        &input.game_id,
        &payload,
        input.download_artwork,
    )
    .await
}

pub async fn apply_metadata_payload(
    db: &Database,
    cache_dir: &Path,
    game_id: &str,
    payload: &GameMetadataPayload,
    download_artwork: bool,
) -> AppResult<GameDetail> {
    let now = Utc::now().to_rfc3339();
    let genres_json = if payload.genres.is_empty() {
        None
    } else {
        Some(serde_json::to_string(&payload.genres)?)
    };

    db.with_conn(|conn| {
        conn.execute(
            "UPDATE games SET
                description = COALESCE(?1, description),
                developer = COALESCE(?2, developer),
                publisher = COALESCE(?3, publisher),
                release_date = COALESCE(?4, release_date),
                release_year = COALESCE(?5, release_year),
                genres_json = COALESCE(?6, genres_json),
                save_game_dir = COALESCE(?7, save_game_dir),
                updated_at = ?8
             WHERE id = ?9",
            params![
                payload.description,
                payload.developer,
                payload.publisher,
                payload.release_date,
                payload.release_year,
                genres_json,
                payload.save_game_dir,
                now,
                game_id
            ],
        )?;
        Ok(())
    })?;

    if download_artwork {
        let client = build_http_client()?;
        for (kind, url_opt, primary) in [
            ("cover", payload.cover_url.as_deref(), true),
            ("banner", payload.banner_url.as_deref(), true),
            ("logo", payload.logo_url.as_deref(), true),
        ] {
            if let Some(url) = url_opt {
                let candidates = build_artwork_fallback_urls(kind, url);
                let mut downloaded: Option<(String, String)> = None;
                for candidate_url in candidates {
                    if let Ok(path) = artwork_cache::download_and_cache_artwork(
                        &client,
                        cache_dir,
                        game_id,
                        kind,
                        &candidate_url,
                    )
                    .await
                    {
                        downloaded = Some((path.display().to_string(), candidate_url));
                        break;
                    }
                }

                if let Some((local_file, resolved_url)) = downloaded {
                    let _ = db.with_conn(|conn| {
                        games::upsert_game_media(
                            conn,
                            &UpsertMediaInput {
                                game_id: game_id.to_string(),
                                kind: kind.to_string(),
                                file_path: Some(local_file),
                                remote_url: Some(resolved_url),
                                is_primary: primary,
                            },
                        )
                    });
                }
            }
        }

        for shot_url in payload.screenshot_urls.iter().take(4) {
            if let Ok(path) = artwork_cache::download_and_cache_artwork(
                &client,
                cache_dir,
                game_id,
                "screenshot",
                shot_url,
            )
            .await
            {
                let local_file = path.display().to_string();
                let _ = db.with_conn(|conn| {
                    games::upsert_game_media(
                        conn,
                        &UpsertMediaInput {
                            game_id: game_id.to_string(),
                            kind: "screenshot".to_string(),
                            file_path: Some(local_file),
                            remote_url: Some(shot_url.clone()),
                            is_primary: false,
                        },
                    )
                });
            }
        }
    }

    db.with_conn(|conn| games::get_game_detail(conn, game_id))
}

fn build_artwork_fallback_urls(kind: &str, primary_url: &str) -> Vec<String> {
    let mut urls = vec![primary_url.to_string()];
    if let Some((base, _)) = primary_url.rsplit_once('/') {
        if primary_url.contains("steamstatic.com/steam/apps/") {
            match kind {
                "cover" => {
                    for suffix in ["library_600x900.jpg", "header.jpg", "capsule_616x353.jpg"] {
                        let candidate = format!("{base}/{suffix}");
                        if !urls.contains(&candidate) {
                            urls.push(candidate);
                        }
                    }
                }
                "banner" => {
                    for suffix in ["page_bg_generated_v6b.jpg", "header.jpg"] {
                        let candidate = format!("{base}/{suffix}");
                        if !urls.contains(&candidate) {
                            urls.push(candidate);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    urls
}

fn load_secrets(conn: &Connection) -> AppResult<ProviderSecrets> {
    let steamgriddb_key = read_secret(conn, KEY_SGDB, "STEAMGRIDDB_API_KEY")?;
    let rawg_key = read_secret(conn, KEY_RAWG, "RAWG_API_KEY")?;
    let igdb_client_id = read_secret(conn, KEY_IGDB_ID, "IGDB_CLIENT_ID")?;
    let igdb_client_secret = read_secret(conn, KEY_IGDB_SECRET, "IGDB_CLIENT_SECRET")?;

    Ok(ProviderSecrets {
        steamgriddb_key,
        rawg_key,
        igdb_client_id,
        igdb_client_secret,
    })
}

fn read_secret(conn: &Connection, key: &str, env_name: &str) -> AppResult<Option<String>> {
    let stored: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT value_json FROM app_settings WHERE key = ?1",
        params![key],
        |row| row.get(0),
    );
    if let Ok(raw) = stored {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(s) = val.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                return Ok(Some(s.to_string()));
            }
        }
    }
    Ok(std::env::var(env_name)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty()))
}

fn save_opt_secret(conn: &Connection, key: &str, value: &Option<String>) -> AppResult<()> {
    let Some(ref raw) = value else {
        return Ok(());
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        conn.execute("DELETE FROM app_settings WHERE key = ?1", params![key])?;
    } else {
        let now = Utc::now().to_rfc3339();
        let encoded = serde_json::to_string(trimmed)?;
        conn.execute(
            "INSERT INTO app_settings (key, value_json, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![key, encoded, now],
        )?;
    }
    Ok(())
}
