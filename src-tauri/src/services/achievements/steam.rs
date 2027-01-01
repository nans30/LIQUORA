use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use serde::Deserialize;

use crate::db::queries::achievements::{
    check_and_award_inko_perfect, record_unlock, update_global_percent,
    upsert_achievement_definition, UpsertAchievementDef,
};
use crate::db::queries::downloads::{get_cached_payload, put_cached_payload};
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::achievement::{AchievementUnlockedEvent, SteamAchievementSyncReport};
use crate::services::metadata::steam_store;
use crate::services::platforms::steam as steam_platform;
use crate::services::scanner::clean_title_from_name;

const KEY_STEAM_ID: &str = "integration.steamId";
const KEY_STEAM_API_KEY: &str = "integration.steamApiKey";

#[derive(Debug, Clone)]
pub struct SteamSchemaItem {
    pub external_key: String,
    pub display_name: String,
    pub description: String,
    pub icon_unlocked: Option<String>,
    pub icon_locked: Option<String>,
    pub hidden: bool,
}

#[derive(Debug, Clone)]
pub struct SteamPlayerUnlockItem {
    pub external_key: String,
    pub achieved: bool,
    pub unlocked_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SteamSchemaEnvelope {
    game: Option<SteamSchemaGame>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SteamSchemaGame {
    available_game_stats: Option<SteamAvailableStats>,
}

#[derive(Debug, Deserialize)]
struct SteamAvailableStats {
    achievements: Option<Vec<SteamRawSchemaAch>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SteamRawSchemaAch {
    name: String,
    display_name: Option<String>,
    description: Option<String>,
    hidden: Option<i64>,
    icon: Option<String>,
    icongray: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GlobalPercentagesEnvelope {
    achievementpercentages: Option<GlobalPercentagesBody>,
}

#[derive(Debug, Deserialize)]
struct GlobalPercentagesBody {
    achievements: Option<Vec<GlobalPercentRaw>>,
}

#[derive(Debug, Deserialize)]
struct GlobalPercentRaw {
    name: String,
    percent: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct PlayerAchievementsEnvelope {
    playerstats: Option<PlayerStatsBody>,
}

#[derive(Debug, Deserialize)]
struct PlayerStatsBody {
    success: Option<bool>,
    achievements: Option<Vec<PlayerAchievementRaw>>,
}

#[derive(Debug, Deserialize)]
struct PlayerAchievementRaw {
    apiname: String,
    achieved: i64,
    unlocktime: Option<i64>,
}

pub fn parse_steam_schema_json(raw: &str) -> AppResult<Vec<SteamSchemaItem>> {
    let env: SteamSchemaEnvelope = serde_json::from_str(raw)?;
    let list = env
        .game
        .and_then(|g| g.available_game_stats)
        .and_then(|s| s.achievements)
        .unwrap_or_default();

    Ok(list
        .into_iter()
        .filter(|a| !a.name.trim().is_empty())
        .map(|a| SteamSchemaItem {
            display_name: a
                .display_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(a.name.as_str())
                .to_string(),
            external_key: a.name,
            description: a.description.unwrap_or_default().trim().to_string(),
            icon_unlocked: a.icon.filter(|s| !s.trim().is_empty()),
            icon_locked: a.icongray.filter(|s| !s.trim().is_empty()),
            hidden: a.hidden.unwrap_or(0) != 0,
        })
        .collect())
}

pub fn parse_global_percentages_json(raw: &str) -> AppResult<HashMap<String, f64>> {
    let env: GlobalPercentagesEnvelope = serde_json::from_str(raw)?;
    let list = env
        .achievementpercentages
        .and_then(|b| b.achievements)
        .unwrap_or_default();

    let mut map = HashMap::with_capacity(list.len());
    for item in list {
        let parsed = match item.percent {
            serde_json::Value::Number(n) => n.as_f64(),
            serde_json::Value::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        };
        if let Some(pct) = parsed.filter(|v| v.is_finite() && *v >= 0.0) {
            map.insert(item.name, (pct * 100.0).round() / 100.0);
        }
    }
    Ok(map)
}

pub fn parse_player_achievements_json(raw: &str) -> AppResult<Vec<SteamPlayerUnlockItem>> {
    let env: PlayerAchievementsEnvelope = serde_json::from_str(raw)?;
    let Some(stats) = env.playerstats else {
        return Ok(Vec::new());
    };
    if stats.success == Some(false) {
        return Ok(Vec::new());
    }
    let list = stats.achievements.unwrap_or_default();
    Ok(list
        .into_iter()
        .map(|a| {
            let unlocked_at = a
                .unlocktime
                .filter(|&t| t > 0)
                .and_then(|secs| DateTime::from_timestamp(secs, 0))
                .map(|dt| dt.to_rfc3339());
            SteamPlayerUnlockItem {
                external_key: a.apiname,
                achieved: a.achieved != 0,
                unlocked_at,
            }
        })
        .collect())
}

pub async fn sync_steam_game_achievements(
    db: &Database,
    cache_dir: Option<&Path>,
    game_id: &str,
    force_refresh: bool,
) -> AppResult<SteamAchievementSyncReport> {
    let (title, platform, raw_app_id, install_dir, exe_path, account_owner, configured_steam_id, api_key) =
        db.with_conn(|conn| {
            let row: (
                String,
                String,
                Option<String>,
                Option<String>,
                Option<String>,
                Option<String>,
            ) = conn
                .query_row(
                    "SELECT title, platform, platform_app_id, install_dir, executable_path, account_owner FROM games WHERE id = ?1",
                    params![game_id],
                    |row| {
                        Ok((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                            row.get(5)?,
                        ))
                    },
                )
                .map_err(|_| AppError::NotFound(format!("game '{game_id}' not found")))?;

            let sid = read_setting_string(conn, KEY_STEAM_ID)?.unwrap_or_default();
            let key = read_setting_string(conn, KEY_STEAM_API_KEY)?
                .or_else(|| {
                    std::env::var("STEAM_WEB_API_KEY")
                        .ok()
                        .filter(|s| !s.trim().is_empty())
                })
                .unwrap_or_default();
            Ok((
                row.0,
                row.1,
                row.2.unwrap_or_default(),
                row.3,
                row.4,
                row.5.unwrap_or_default(),
                sid,
                key,
            ))
        })?;

    // Build prioritized list of candidate SteamID64s (matching game's account_owner first, then configured ID, then remaining local accounts)
    let local_accounts = steam_platform::detect_all_local_steam_accounts();
    let mut candidate_steam_ids: Vec<String> = Vec::new();
    let mut push_unique_id = |id: &str| {
        let trimmed = id.trim();
        if !trimmed.is_empty()
            && trimmed.chars().all(|c| c.is_ascii_digit())
            && !candidate_steam_ids
                .iter()
                .any(|existing| existing == trimmed)
        {
            candidate_steam_ids.push(trimmed.to_string());
        }
    };

    let owner_lower = account_owner.to_lowercase();
    if !owner_lower.is_empty() {
        for acc in &local_accounts {
            if owner_lower.contains(&acc.persona_name.to_lowercase()) {
                push_unique_id(&acc.steam_id);
            }
        }
    }
    push_unique_id(&configured_steam_id);
    for acc in &local_accounts {
        push_unique_id(&acc.steam_id);
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("LIQUORA-Desktop/1.0")
        .build()
        .map_err(|e| AppError::Internal(format!("HTTP client init failed: {e}")))?;

    let is_official_steam_game = platform == "steam";
    let mut app_id = raw_app_id.trim().to_string();

    // Auto-identify real game name & Steam AppID for local / non-Steam games
    if app_id.is_empty() || !app_id.chars().all(|c| c.is_ascii_digit()) {
        let mut search_terms = Vec::new();
        let cleaned_title = clean_title_from_name(&title);
        if !cleaned_title.is_empty() {
            search_terms.push(cleaned_title);
        }
        if let Some(ref dir) = install_dir {
            if let Some(folder) = dir.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next() {
                let cleaned_folder = clean_title_from_name(folder);
                if !cleaned_folder.is_empty() && !search_terms.contains(&cleaned_folder) {
                    search_terms.push(cleaned_folder);
                }
            }
        }
        if let Some(ref exe) = exe_path {
            if let Some(file) = exe.rsplit(['\\', '/']).next() {
                let stem = file.rsplit_once('.').map(|(s, _)| s).unwrap_or(file);
                let cleaned_exe = clean_title_from_name(stem);
                if !cleaned_exe.is_empty() && !search_terms.contains(&cleaned_exe) {
                    search_terms.push(cleaned_exe);
                }
            }
        }

        let mut matched: Option<(String, String)> = None;
        for term in search_terms {
            if let Ok(candidates) = steam_store::search_steam_store(&client, &term).await {
                if let Some(best) = candidates.into_iter().find(|c| {
                    !c.external_id.is_empty() && c.external_id.chars().all(|ch| ch.is_ascii_digit())
                }) {
                    matched = Some((best.external_id, best.title));
                    break;
                }
            }
        }

        let Some((found_id, found_title)) = matched else {
            return Err(AppError::Validation(format!(
                "Could not auto-identify '{title}' on Steam Store. Use Match Metadata to link a Steam AppID manually."
            )));
        };

        app_id = found_id.clone();
        let now = Utc::now().to_rfc3339();
        let _ = db.with_conn(|conn| {
            // Update platform_app_id and official game title while keeping platform honest (e.g. 'local')
            conn.execute(
                "UPDATE games SET platform_app_id = ?1, title = ?2, sort_title = ?3, updated_at = ?4 WHERE id = ?5",
                params![found_id, found_title, found_title.to_lowercase(), now, game_id],
            )?;
            Ok(())
        });
    }

    let app_id = app_id.as_str();
    let achievement_source = if is_official_steam_game {
        "official_steam"
    } else {
        "local_plugin"
    };

    // Enrich cover art, hero banner, logo, screenshots, description, developer, genres, & release date from Steam Store
    if let Some(dir) = cache_dir {
        if let Ok(payload) =
            crate::services::metadata::fetch_metadata_for_provider(db, "steam", app_id).await
        {
            let _ =
                crate::services::metadata::apply_metadata_payload(db, dir, game_id, &payload, true)
                    .await;
        }
    }

    let mut used_cache = false;

    // 0. Zero-API-Key Public Steam SSR Achievements across all candidate Steam accounts
    // (schema + icons + global % + merged user unlocked trophies from primary & secondary accounts!)
    let mut merged_ssr_schema: Vec<SteamSchemaItem> = Vec::new();
    let mut merged_ssr_percentages: HashMap<String, f64> = HashMap::new();
    let mut merged_ssr_unlocks_map: HashMap<String, SteamPlayerUnlockItem> = HashMap::new();

    for sid in &candidate_steam_ids {
        if let Ok(bundle) = fetch_public_steam_ssr_achievements(&client, sid, app_id).await {
            if merged_ssr_schema.is_empty() && !bundle.schema.is_empty() {
                merged_ssr_schema = bundle.schema;
            }
            if merged_ssr_percentages.is_empty() && !bundle.percentages.is_empty() {
                merged_ssr_percentages = bundle.percentages;
            }
            if is_official_steam_game {
                for u in bundle.unlocks {
                    if u.achieved {
                        merged_ssr_unlocks_map
                            .entry(u.external_key.clone())
                            .and_modify(|existing| {
                                if existing.unlocked_at.is_none() && u.unlocked_at.is_some() {
                                    existing.unlocked_at = u.unlocked_at.clone();
                                }
                            })
                            .or_insert(u);
                    }
                }
            } else if !merged_ssr_schema.is_empty() {
                // Non-Steam games only need schema + global percentages, never user unlocks
                break;
            }
        }
    }

    let ssr_bundle = if !merged_ssr_schema.is_empty()
        || !merged_ssr_percentages.is_empty()
        || !merged_ssr_unlocks_map.is_empty()
    {
        Some(PublicSteamSsrBundle {
            schema: merged_ssr_schema,
            percentages: merged_ssr_percentages,
            unlocks: merged_ssr_unlocks_map.into_values().collect(),
        })
    } else {
        None
    };

    // 1. Global percentages (public Steam Web API, zero API key needed, or SSR bundle)
    let pct_cache_key = format!("steam_ach_pct:{app_id}");
    let cached_pct = if force_refresh {
        None
    } else {
        db.with_conn(|conn| get_cached_payload(conn, &pct_cache_key))?
    };

    let mut percentages = if let Some(ref ssr) = ssr_bundle {
        if !ssr.percentages.is_empty() {
            ssr.percentages.clone()
        } else {
            HashMap::new()
        }
    } else {
        HashMap::new()
    };

    if percentages.is_empty() {
        percentages = if let Some(raw) = cached_pct {
            used_cache = true;
            parse_global_percentages_json(&raw).unwrap_or_default()
        } else {
            let resp = client
                .get("https://api.steampowered.com/ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/")
                .query(&[("gameid", app_id), ("format", "json")])
                .send()
                .await;

            match resp {
                Ok(r) if r.status().is_success() => {
                    let text = r.text().await.unwrap_or_default();
                    let _ = db.with_conn(|conn| {
                        put_cached_payload(conn, &pct_cache_key, "steam_ach_pct", &text, 6)
                    });
                    parse_global_percentages_json(&text).unwrap_or_default()
                }
                _ => HashMap::new(),
            }
        };
    }

    // 2. Schema (SSR public schema_v2 works with ZERO API key; falls back to Steam Web API or cache)
    let schema_cache_key = format!("steam_ach_schema:{app_id}");
    let cached_schema = if force_refresh {
        None
    } else {
        db.with_conn(|conn| get_cached_payload(conn, &schema_cache_key))?
    };

    let schema_items = if let Some(ref ssr) = ssr_bundle {
        if !ssr.schema.is_empty() {
            ssr.schema.clone()
        } else if let Some(raw) = cached_schema {
            used_cache = true;
            parse_steam_schema_json(&raw)?
        } else {
            Vec::new()
        }
    } else if let Some(raw) = cached_schema {
        used_cache = true;
        parse_steam_schema_json(&raw)?
    } else if !api_key.is_empty() {
        let resp = client
            .get("https://api.steampowered.com/ISteamUserStats/GetSchemaForGame/v2/")
            .query(&[
                ("key", api_key.as_str()),
                ("appid", app_id),
                ("format", "json"),
            ])
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("Steam schema request failed: {e}")))?;

        if !resp.status().is_success() {
            return Err(AppError::Internal(format!(
                "Steam GetSchemaForGame returned HTTP {}",
                resp.status()
            )));
        }

        let text = resp
            .text()
            .await
            .map_err(|e| AppError::Internal(format!("Steam schema read failed: {e}")))?;
        let _ = db.with_conn(|conn| {
            put_cached_payload(conn, &schema_cache_key, "steam_ach_schema", &text, 24)
        });
        parse_steam_schema_json(&text)?
    } else if !percentages.is_empty() {
        // Zero-key graceful fallback: register known keys from global percentages if no schema exists yet
        percentages
            .keys()
            .map(|k| SteamSchemaItem {
                external_key: k.clone(),
                display_name: k.replace('_', " "),
                description: "Configure a Steam Web API key in Settings -> Integrations to load full descriptions and icons.".to_string(),
                icon_unlocked: None,
                icon_locked: None,
                hidden: false,
            })
            .collect()
    } else {
        return Err(AppError::Validation(
            "Configure a Steam Web API key in Settings -> Integrations to fetch Steam achievement metadata.".to_string(),
        ));
    };

    // 3. Official read-only player achievements (strictly for official Steam games only)
    // Uses public SSR unlocked trophies first (zero API key!) or official Steam Web API if key is set.
    let mut player_unlocks = if is_official_steam_game {
        ssr_bundle
            .as_ref()
            .map(|s| s.unlocks.clone())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    if is_official_steam_game
        && player_unlocks.is_empty()
        && !candidate_steam_ids.is_empty()
        && !api_key.is_empty()
    {
        for sid in &candidate_steam_ids {
            let resp = client
                .get("https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v1/")
                .query(&[
                    ("key", api_key.as_str()),
                    ("steamid", sid.as_str()),
                    ("appid", app_id),
                    ("format", "json"),
                ])
                .send()
                .await;

            if let Ok(r) = resp {
                if r.status().is_success() {
                    let text = r.text().await.unwrap_or_default();
                    let found = parse_player_achievements_json(&text).unwrap_or_default();
                    if found.iter().any(|u| u.achieved) {
                        player_unlocks = found;
                        break;
                    }
                }
            }
        }
    }

    db.with_conn(|conn| {
        apply_steam_sync_payload_with_source(
            conn,
            game_id,
            achievement_source,
            &schema_items,
            &percentages,
            &player_unlocks,
            used_cache,
        )
    })
}

pub fn apply_steam_sync_payload(
    conn: &Connection,
    game_id: &str,
    schema_items: &[SteamSchemaItem],
    percentages: &HashMap<String, f64>,
    player_unlocks: &[SteamPlayerUnlockItem],
    used_cache: bool,
) -> AppResult<SteamAchievementSyncReport> {
    apply_steam_sync_payload_with_source(
        conn,
        game_id,
        "official_steam",
        schema_items,
        percentages,
        player_unlocks,
        used_cache,
    )
}

pub fn apply_steam_sync_payload_with_source(
    conn: &Connection,
    game_id: &str,
    source: &str,
    schema_items: &[SteamSchemaItem],
    percentages: &HashMap<String, f64>,
    player_unlocks: &[SteamPlayerUnlockItem],
    used_cache: bool,
) -> AppResult<SteamAchievementSyncReport> {
    let mut id_by_key: HashMap<String, String> = HashMap::with_capacity(schema_items.len());
    let mut percentages_updated = 0usize;

    for item in schema_items {
        let pct = percentages.get(&item.external_key).copied();
        if pct.is_some() {
            percentages_updated += 1;
        }
        let id = upsert_achievement_definition(
            conn,
            &UpsertAchievementDef {
                game_id: game_id.to_string(),
                external_key: item.external_key.clone(),
                source: source.to_string(),
                name: item.display_name.clone(),
                description: item.description.clone(),
                icon_unlocked_path: item.icon_unlocked.clone(),
                icon_locked_path: item.icon_locked.clone(),
                global_unlock_percent: pct,
                is_hidden: item.hidden,
                max_progress: 1,
            },
        )?;
        id_by_key.insert(item.external_key.clone(), id);
    }

    // Also update percentages for any existing achievements if schema was empty
    if schema_items.is_empty() {
        for (key, &pct) in percentages {
            if update_global_percent(conn, game_id, source, key, pct)? {
                percentages_updated += 1;
            }
        }
    }

    let mut newly_unlocked = 0usize;
    let mut unlocked_events: Vec<AchievementUnlockedEvent> = Vec::new();

    for unlock in player_unlocks {
        if !unlock.achieved {
            continue;
        }
        if let Some(ach_id) = id_by_key.get(&unlock.external_key) {
            if let Some(ev) = record_unlock(conn, ach_id, unlock.unlocked_at.as_deref(), None)? {
                newly_unlocked += 1;
                unlocked_events.push(ev);
            }
        }
    }

    let mut inko_awarded = false;
    if let Some(inko_ev) = check_and_award_inko_perfect(conn, game_id, None)? {
        inko_awarded = true;
        unlocked_events.push(inko_ev);
    }

    Ok(SteamAchievementSyncReport {
        game_id: game_id.to_string(),
        schema_count: schema_items.len(),
        percentages_updated,
        newly_unlocked,
        inko_awarded,
        used_cache,
        unlocked_events,
    })
}

struct PublicSteamSsrBundle {
    schema: Vec<SteamSchemaItem>,
    percentages: HashMap<String, f64>,
    unlocks: Vec<SteamPlayerUnlockItem>,
}

async fn fetch_public_steam_ssr_achievements(
    client: &reqwest::Client,
    steam_id: &str,
    app_id: &str,
) -> AppResult<PublicSteamSsrBundle> {
    let url =
        format!("https://steamcommunity.com/profiles/{steam_id}/stats/{app_id}/achievements/");
    let resp = client.get(&url).send().await.map_err(|e| {
        AppError::Internal(format!("Steam public achievements request failed: {e}"))
    })?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "Steam public achievements returned HTTP {}",
            resp.status()
        )));
    }

    let html = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("Steam public achievements read failed: {e}")))?;
    parse_public_steam_ssr_achievements(&html, app_id)
}

fn parse_public_steam_ssr_achievements(
    html: &str,
    app_id: &str,
) -> AppResult<PublicSteamSsrBundle> {
    let marker = r#"type="application/json""#;
    let start_tag = html
        .find(marker)
        .ok_or_else(|| AppError::NotFound("Steam SSR JSON payload not found".into()))?;
    let after_marker = &html[start_tag..];
    let gt = after_marker
        .find('>')
        .ok_or_else(|| AppError::NotFound("Steam SSR JSON tag malformed".into()))?;
    let body_start = &after_marker[gt + 1..];
    let end_tag = body_start
        .find("</script>")
        .ok_or_else(|| AppError::NotFound("Steam SSR JSON closing script not found".into()))?;
    let outer: serde_json::Value = serde_json::from_str(&body_start[..end_tag])?;

    let query_data_str = outer
        .pointer("/renderContext/queryData")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| AppError::NotFound("Steam SSR queryData missing".into()))?;
    let qd: serde_json::Value = serde_json::from_str(query_data_str)?;
    let queries = qd
        .get("queries")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut internal_to_api: HashMap<String, String> = HashMap::new();
    let mut schema: Vec<SteamSchemaItem> = Vec::new();
    let mut raw_pct_by_internal: HashMap<String, f64> = HashMap::new();
    let mut raw_unlocks_by_internal: Vec<(String, Option<i64>)> = Vec::new();

    for q in &queries {
        let key_joined = q
            .get("queryKey")
            .and_then(serde_json::Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| {
                        v.as_str()
                            .map(ToOwned::to_owned)
                            .or_else(|| v.as_u64().map(|n| n.to_string()))
                    })
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .unwrap_or_default();

        let Some(data) = q.pointer("/state/data") else {
            continue;
        };

        if key_joined.contains("schema_v2") {
            if let Some(groups) = data.get("groups").and_then(serde_json::Value::as_array) {
                for g in groups {
                    if let Some(achs) = g.get("achievements").and_then(serde_json::Value::as_array)
                    {
                        for a in achs {
                            let api_name = a
                                .get("api_name")
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or("")
                                .trim()
                                .to_string();
                            if api_name.is_empty() {
                                continue;
                            }
                            if let Some(ik) =
                                a.get("internal_key").and_then(serde_json::Value::as_u64)
                            {
                                internal_to_api.insert(ik.to_string(), api_name.clone());
                            }
                            let display_name = a
                                .get("name")
                                .and_then(serde_json::Value::as_str)
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .unwrap_or(&api_name)
                                .to_string();
                            let description = a
                                .get("description")
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or("")
                                .trim()
                                .to_string();
                            let hidden = a
                                .get("hidden")
                                .and_then(serde_json::Value::as_bool)
                                .unwrap_or(false);
                            let icon_unlocked = a
                                .get("icon_achieved")
                                .and_then(serde_json::Value::as_str)
                                .filter(|s| !s.trim().is_empty())
                                .map(|file| {
                                    format!(
                                        "https://cdn.fastly.steamstatic.com/steamcommunity/public/images/apps/{app_id}/{file}"
                                    )
                                });
                            let icon_locked = a
                                .get("icon_unachieved")
                                .and_then(serde_json::Value::as_str)
                                .filter(|s| !s.trim().is_empty())
                                .map(|file| {
                                    format!(
                                        "https://cdn.fastly.steamstatic.com/steamcommunity/public/images/apps/{app_id}/{file}"
                                    )
                                });
                            schema.push(SteamSchemaItem {
                                external_key: api_name,
                                display_name,
                                description,
                                icon_unlocked,
                                icon_locked,
                                hidden,
                            });
                        }
                    }
                }
            }
        } else if key_joined.contains("globalpercentages") {
            if let Some(map) = data
                .get("percentages")
                .and_then(serde_json::Value::as_object)
            {
                for (ik, val) in map {
                    if let Some(pct) = val.as_f64().filter(|v| v.is_finite() && *v >= 0.0) {
                        raw_pct_by_internal.insert(ik.clone(), (pct * 100.0).round() / 100.0);
                    }
                }
            }
        } else if key_joined.contains("user_achievements") {
            if let Some(map) = data
                .get("achievements")
                .and_then(serde_json::Value::as_object)
            {
                for (ik, entry) in map {
                    let unlocked = entry
                        .get("unlocked")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false);
                    if unlocked {
                        let ts = entry.get("unlock_time").and_then(serde_json::Value::as_i64);
                        raw_unlocks_by_internal.push((ik.clone(), ts));
                    }
                }
            }
        }
    }

    let mut percentages: HashMap<String, f64> = HashMap::new();
    for (ik, pct) in raw_pct_by_internal {
        if let Some(api_name) = internal_to_api.get(&ik) {
            percentages.insert(api_name.clone(), pct);
        }
    }

    let mut unlocks: Vec<SteamPlayerUnlockItem> = Vec::new();
    for (ik, ts) in raw_unlocks_by_internal {
        if let Some(api_name) = internal_to_api.get(&ik) {
            let unlocked_at = ts
                .filter(|&t| t > 0)
                .and_then(|secs| DateTime::from_timestamp(secs, 0))
                .map(|dt| dt.to_rfc3339());
            unlocks.push(SteamPlayerUnlockItem {
                external_key: api_name.clone(),
                achieved: true,
                unlocked_at,
            });
        }
    }

    Ok(PublicSteamSsrBundle {
        schema,
        percentages,
        unlocks,
    })
}

fn read_setting_string(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    let result: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT value_json FROM app_settings WHERE key = ?1",
        params![key],
        |row| row.get(0),
    );
    match result {
        Ok(raw) => {
            let parsed: serde_json::Value = serde_json::from_str(&raw)?;
            Ok(parsed
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned))
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(err) => Err(AppError::Database(err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::achievements::{get_game_achievement_summary, list_achievements};
    use crate::db::queries::games::insert_game;
    use crate::models::achievement::AchievementQueryInput;
    use crate::models::game::NewGameInput;

    #[test]
    fn parses_steam_schema_global_percentages_and_player_unlocks() {
        let schema_raw = r#"{
            "game": {
                "availableGameStats": {
                    "achievements": [
                        {
                            "name": "ACH_FIRST_BLOOD",
                            "displayName": "First Blood",
                            "description": "Win your first duel",
                            "hidden": 0,
                            "icon": "https://cdn.steam/icon1.jpg",
                            "icongray": "https://cdn.steam/icon1_gray.jpg"
                        },
                        {
                            "name": "ACH_SECRET_BOSS",
                            "displayName": "Shadow Sovereign",
                            "description": "Defeat the hidden boss",
                            "hidden": 1,
                            "icon": "https://cdn.steam/icon2.jpg",
                            "icongray": "https://cdn.steam/icon2_gray.jpg"
                        }
                    ]
                }
            }
        }"#;

        let pct_raw = r#"{
            "achievementpercentages": {
                "achievements": [
                    { "name": "ACH_FIRST_BLOOD", "percent": 68.4 },
                    { "name": "ACH_SECRET_BOSS", "percent": "0.75" }
                ]
            }
        }"#;

        let player_raw = r#"{
            "playerstats": {
                "success": true,
                "achievements": [
                    { "apiname": "ACH_FIRST_BLOOD", "achieved": 1, "unlocktime": 1735600000 },
                    { "apiname": "ACH_SECRET_BOSS", "achieved": 1, "unlocktime": 1735603600 }
                ]
            }
        }"#;

        let schema = parse_steam_schema_json(schema_raw).expect("schema");
        let pcts = parse_global_percentages_json(pct_raw).expect("pcts");
        let unlocks = parse_player_achievements_json(player_raw).expect("unlocks");

        assert_eq!(schema.len(), 2);
        assert!(schema[1].hidden);
        assert_eq!(pcts.get("ACH_SECRET_BOSS"), Some(&0.75));
        assert_eq!(unlocks.len(), 2);
        assert!(unlocks[0].unlocked_at.is_some());

        let db = Database::open_in_memory().expect("db");
        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Hades".to_string(),
                        platform: "steam".to_string(),
                        platform_app_id: Some("1145360".to_string()),
                        executable_path: None,
                        install_dir: None,
                        launch_args: None,
                        emulator_profile_id: None,
                        rom_path: None,
                        launch_uri: Some("steam://rungameid/1145360".to_string()),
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
                )
            })
            .expect("insert game");

        let report = db
            .with_conn(|conn| {
                apply_steam_sync_payload(conn, &game.id, &schema, &pcts, &unlocks, false)
            })
            .expect("apply");

        assert_eq!(report.schema_count, 2);
        assert_eq!(report.percentages_updated, 2);
        assert_eq!(report.newly_unlocked, 2);
        assert!(report.inko_awarded);

        let list = db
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
        let boss = list
            .iter()
            .find(|a| a.external_key == "ACH_SECRET_BOSS")
            .expect("boss");
        assert_eq!(boss.rarity_tier, "legendary");
        assert_eq!(boss.xp_value, 200);
        assert_eq!(boss.source, "official_steam");

        let summary = db
            .with_conn(|conn| get_game_achievement_summary(conn, &game.id))
            .expect("summary");
        assert!(summary.is_perfect_game);
        assert!(summary.has_inko_trophy);
        // 10 (Bronze) + 200 (Legendary) + 500 (INKO) = 710 XP
        assert_eq!(summary.earned_xp, 710);
    }
}
