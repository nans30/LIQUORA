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

    Ok(SteamIntegrationConfig {
        steam_id,
        has_api_key: stored_key.is_some() || env_key.is_some(),
    })
}

pub fn save_steam_integration_config(
    conn: &Connection,
    input: &SaveSteamIntegrationInput,
) -> AppResult<SteamIntegrationConfig> {
    let steam_id = input.steam_id.trim();
    if !steam_id.is_empty() && !steam_id.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::Validation(
            "SteamID64 must contain only digits (e.g. 76561198000000000)".to_string(),
        ));
    }

    write_string_setting(conn, KEY_STEAM_ID, steam_id)?;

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
    let (steam_id, api_key) = db.with_conn(|conn| {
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

    if steam_id.is_empty() || api_key.is_empty() {
        return Err(AppError::Validation(
            "Configure both SteamID64 and Steam Web API key in Settings -> Integrations first."
                .to_string(),
        ));
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("LIQUORA-Desktop/1.0")
        .build()
        .map_err(|e| AppError::Internal(format!("HTTP client init failed: {e}")))?;

    let resp = client
        .get("https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/")
        .query(&[
            ("key", api_key.as_str()),
            ("steamid", steam_id.as_str()),
            ("include_appinfo", "1"),
            ("include_played_free_games", "1"),
            ("format", "json"),
        ])
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Steam Web API request failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "Steam Web API returned HTTP {}",
            resp.status()
        )));
    }

    let envelope: OwnedGamesEnvelope = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to parse Steam response: {e}")))?;

    Ok(envelope.response.games.unwrap_or_default())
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
}
