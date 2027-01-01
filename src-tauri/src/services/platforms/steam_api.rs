use std::collections::HashMap;
use std::time::Duration;

use chrono::Utc;
use rusqlite::{params, Connection};
use serde::Deserialize;

use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::platform::{
    SaveSteamIntegrationInput, SteamIntegrationConfig, SteamPlaytimeSyncReport,
};
use crate::services::platforms::steam;

const KEY_STEAM_ID: &str = "integration.steamId";
const KEY_STEAM_API_KEY: &str = "integration.steamApiKey";

#[derive(Debug, Deserialize)]
struct OwnedGamesEnvelope {
    response: OwnedGamesBody,
}

#[derive(Debug, Deserialize)]
struct OwnedGamesBody {
    games: Option<Vec<OwnedSteamGame>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OwnedSteamGame {
    pub appid: u64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub playtime_forever: i64,
}

pub fn get_steam_integration_config(conn: &Connection) -> AppResult<SteamIntegrationConfig> {
    let steam_id = read_string_setting(conn, KEY_STEAM_ID)?.unwrap_or_default();
    let stored_key = read_string_setting(conn, KEY_STEAM_API_KEY)?;
    let env_key = std::env::var("STEAM_WEB_API_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let local_account = steam::detect_local_steam_account();

    Ok(SteamIntegrationConfig {
        steam_id,
        has_api_key: stored_key.is_some() || env_key.is_some(),
        detected_local_steam_id: local_account.as_ref().map(|a| a.steam_id.clone()),
        detected_local_persona: local_account.map(|a| a.persona_name),
    })
}

fn normalize_steam_identifier(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if let Some(rest) = trimmed.strip_prefix("https://steamcommunity.com/profiles/") {
        return rest.split('/').next().unwrap_or("").trim().to_string();
    }
    if let Some(rest) = trimmed.strip_prefix("http://steamcommunity.com/profiles/") {
        return rest.split('/').next().unwrap_or("").trim().to_string();
    }
    if let Some(rest) = trimmed.strip_prefix("https://steamcommunity.com/id/") {
        return rest.split('/').next().unwrap_or("").trim().to_string();
    }
    if let Some(rest) = trimmed.strip_prefix("http://steamcommunity.com/id/") {
        return rest.split('/').next().unwrap_or("").trim().to_string();
    }
    trimmed.to_string()
}

pub fn save_steam_integration_config(
    conn: &Connection,
    input: &SaveSteamIntegrationInput,
) -> AppResult<SteamIntegrationConfig> {
    let steam_id = normalize_steam_identifier(&input.steam_id);
    if !steam_id.is_empty() && steam_id.contains(char::is_whitespace) {
        return Err(AppError::Validation(
            "Enter a SteamID64, Steam custom profile name, or steamcommunity.com profile URL."
                .to_string(),
        ));
    }

    write_string_setting(conn, KEY_STEAM_ID, &steam_id)?;

    if let Some(ref raw_key) = input.api_key {
        let trimmed = raw_key.trim();
        if trimmed.is_empty() {
            conn.execute(
                "DELETE FROM app_settings WHERE key = ?1",
                params![KEY_STEAM_API_KEY],
            )?;
        } else {
            write_string_setting(conn, KEY_STEAM_API_KEY, trimmed)?;
        }
    }

    get_steam_integration_config(conn)
}

pub async fn fetch_owned_steam_games(db: &Database) -> AppResult<Vec<OwnedSteamGame>> {
    let (saved_steam_id, api_key) = db.with_conn(|conn| {
        let sid = read_string_setting(conn, KEY_STEAM_ID)?.unwrap_or_default();
        let key = read_string_setting(conn, KEY_STEAM_API_KEY)?
            .or_else(|| {
                std::env::var("STEAM_WEB_API_KEY")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or_default();
        Ok((sid, key))
    })?;

    let raw_identifier = if !saved_steam_id.is_empty() {
        saved_steam_id
    } else if let Some(local) = steam::detect_local_steam_account() {
        local.steam_id
    } else {
        return Err(AppError::Validation(
            "No local Steam account detected. Sign in to Steam on this PC or enter your SteamID64 / Steam profile URL in Settings -> Integrations."
                .to_string(),
        ));
    };

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("LIQUORA-Desktop/1.0")
        .build()
        .map_err(|e| AppError::Internal(format!("HTTP client init failed: {e}")))?;

    let steam_id64 = if raw_identifier.chars().all(|c| c.is_ascii_digit()) {
        raw_identifier
    } else {
        resolve_vanity_to_steam_id64(&client, &raw_identifier).await?
    };

    // Path 1: Official Steam Web API when API key is configured
    if !api_key.is_empty() {
        let resp = client
            .get("https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/")
            .query(&[
                ("key", api_key.as_str()),
                ("steamid", steam_id64.as_str()),
                ("include_appinfo", "1"),
                ("include_played_free_games", "1"),
                ("format", "json"),
            ])
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("Steam Web API request failed: {e}")))?;

        if resp.status().is_success() {
            let envelope: OwnedGamesEnvelope = resp
                .json()
                .await
                .map_err(|e| AppError::Internal(format!("Failed to parse Steam response: {e}")))?;
            if let Some(games) = envelope.response.games {
                return Ok(games);
            }
        }
    }

    // Path 2: Zero-API-Key fallback — read Steam's local userdata/<account32>/config/localconfig.vdf
    // (Valve now gates steamcommunity.com/profiles/.../games/ behind a browser login wall)
    let local_apps = steam::detect_local_steam_apps_from_userdata(Some(&steam_id64));
    if !local_apps.is_empty() {
        let id_strings: Vec<String> = local_apps.iter().map(|(id, _)| id.to_string()).collect();
        let browse_map = crate::services::metadata::steam_store::fetch_steam_store_browse_batch(
            &client,
            &id_strings,
        )
        .await;

        let mut out = Vec::with_capacity(local_apps.len());
        for (appid, mins) in local_apps {
            let id_str = appid.to_string();
            let resolved_name = browse_map.get(&id_str).and_then(|item| item.name.clone());
            out.push(OwnedSteamGame {
                appid,
                name: resolved_name,
                playtime_forever: mins,
            });
        }
        if !out.is_empty() {
            return Ok(out);
        }
    }

    Err(AppError::Validation(format!(
        "Steam account {steam_id64} detected, but Steam now requires a free Steam Web API Key (steamcommunity.com/dev/apikey) to list all uninstalled cloud games. Paste it in Settings -> Accounts & Platform Integrations."
    )))
}

async fn resolve_vanity_to_steam_id64(client: &reqwest::Client, vanity: &str) -> AppResult<String> {
    let url = format!("https://steamcommunity.com/id/{vanity}/?xml=1");
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Steam profile lookup failed: {e}")))?;
    let xml = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("Steam profile XML read failed: {e}")))?;

    extract_xml_tag(&xml, "steamID64")
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
        .ok_or_else(|| {
            AppError::Validation(format!(
                "Could not resolve Steam profile '{vanity}'. Enter your 17-digit SteamID64 directly."
            ))
        })
}

pub fn parse_steam_public_profile_games_xml(xml: &str) -> Vec<OwnedSteamGame> {
    let mut games = Vec::new();
    let mut rest = xml;

    while let Some(start) = rest.find("<game>") {
        let after_start = &rest[start + 6..];
        let Some(end) = after_start.find("</game>") else {
            break;
        };
        let block = &after_start[..end];
        rest = &after_start[end + 7..];

        let Some(appid_str) = extract_xml_tag(block, "appID") else {
            continue;
        };
        let Ok(appid) = appid_str.trim().parse::<u64>() else {
            continue;
        };
        let name = extract_xml_tag(block, "name").filter(|s| !s.is_empty());
        let hours = extract_xml_tag(block, "hoursOnRecord")
            .and_then(|s| s.replace(',', "").trim().parse::<f64>().ok())
            .unwrap_or(0.0);
        let playtime_forever = (hours * 60.0).round().max(0.0) as i64;

        games.push(OwnedSteamGame {
            appid,
            name,
            playtime_forever,
        });
    }

    games
}

fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)?;
    let raw = xml[start..start + end].trim();
    let stripped = raw
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
        .unwrap_or(raw)
        .trim();
    Some(stripped.to_string())
}

pub async fn sync_official_steam_playtime(db: &Database) -> AppResult<SteamPlaytimeSyncReport> {
    let owned = fetch_owned_steam_games(db).await?;
    db.with_conn(|conn| apply_owned_games_playtime(conn, &owned))
}

pub fn apply_owned_games_playtime(
    conn: &Connection,
    owned_games: &[OwnedSteamGame],
) -> AppResult<SteamPlaytimeSyncReport> {
    let owned_map: HashMap<String, i64> = owned_games
        .iter()
        .map(|g| (g.appid.to_string(), g.playtime_forever.max(0) * 60))
        .collect();

    let mut stmt = conn.prepare(
        "SELECT id, platform_app_id, platform_playtime_seconds
         FROM games
         WHERE platform = 'steam' AND platform_app_id IS NOT NULL AND platform_app_id != ''",
    )?;
    let local_rows: Vec<(String, String, i64)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    drop(stmt);

    let mut matched_local_games = 0usize;
    let mut updated_games = 0usize;
    let mut total_platform_seconds = 0i64;
    let now = Utc::now().to_rfc3339();

    let tx = conn.unchecked_transaction()?;
    for (game_id, app_id, current_platform_secs) in local_rows {
        if let Some(&official_secs) = owned_map.get(&app_id) {
            matched_local_games += 1;
            total_platform_seconds += official_secs;
            if official_secs != current_platform_secs {
                tx.execute(
                    "UPDATE games SET platform_playtime_seconds = ?1, updated_at = ?2 WHERE id = ?3",
                    params![official_secs, now, game_id],
                )?;
                updated_games += 1;
            }
        }
    }
    tx.commit()?;

    Ok(SteamPlaytimeSyncReport {
        owned_games_fetched: owned_games.len(),
        matched_local_games,
        updated_games,
        total_platform_seconds,
    })
}

fn read_string_setting(conn: &Connection, key: &str) -> AppResult<Option<String>> {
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

fn write_string_setting(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let encoded = serde_json::to_string(value)?;
    conn.execute(
        "INSERT INTO app_settings (key, value_json, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        params![key, encoded, now],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::{get_game_by_id, insert_game};
    use crate::db::queries::sessions::{finish_session, start_session};
    use crate::models::game::NewGameInput;

    #[test]
    fn steam_api_config_and_playtime_import_preserve_local_hours() {
        let db = Database::open_in_memory().expect("db");

        let cfg = db
            .with_conn(|conn| {
                save_steam_integration_config(
                    conn,
                    &SaveSteamIntegrationInput {
                        steam_id: "76561198012345678".to_string(),
                        api_key: Some("TEST_KEY_LOCAL_ONLY".to_string()),
                    },
                )
            })
            .expect("save cfg");
        assert_eq!(cfg.steam_id, "76561198012345678");
        assert!(cfg.has_api_key);

        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Hollow Knight".to_string(),
                        platform: "steam".to_string(),
                        platform_app_id: Some("367520".to_string()),
                        executable_path: None,
                        install_dir: None,
                        launch_args: None,
                        emulator_profile_id: None,
                        rom_path: None,
                        launch_uri: Some("steam://rungameid/367520".to_string()),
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
            .expect("insert");

        let sid = db
            .with_conn(|conn| start_session(conn, &game.id, "liquora", "hk.exe", 111))
            .expect("start");
        db.with_conn(|conn| finish_session(conn, &sid, 900, false, Some(0)))
            .expect("finish");

        let report = db
            .with_conn(|conn| {
                apply_owned_games_playtime(
                    conn,
                    &[OwnedSteamGame {
                        appid: 367520,
                        name: Some("Hollow Knight".to_string()),
                        playtime_forever: 120,
                    }],
                )
            })
            .expect("apply");

        assert_eq!(report.matched_local_games, 1);
        assert_eq!(report.updated_games, 1);
        assert_eq!(report.total_platform_seconds, 7200);

        let after = db
            .with_conn(|conn| get_game_by_id(conn, &game.id))
            .expect("get");
        assert_eq!(after.local_playtime_seconds, 900);
        assert_eq!(after.platform_playtime_seconds, 7200);
    }

    #[test]
    fn parses_steam_public_profile_games_xml() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <gamesList>
          <games>
            <game>
              <appID>367520</appID>
              <name><![CDATA[Hollow Knight]]></name>
              <hoursOnRecord>42.5</hoursOnRecord>
            </game>
            <game>
              <appID>1245620</appID>
              <name><![CDATA[ELDEN RING]]></name>
              <hoursOnRecord>1,200.0</hoursOnRecord>
            </game>
          </games>
        </gamesList>"#;
        let parsed = parse_steam_public_profile_games_xml(xml);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].appid, 367520);
        assert_eq!(parsed[0].name.as_deref(), Some("Hollow Knight"));
        assert_eq!(parsed[0].playtime_forever, 2550);
        assert_eq!(parsed[1].appid, 1245620);
        assert_eq!(parsed[1].playtime_forever, 72000);
    }
}
