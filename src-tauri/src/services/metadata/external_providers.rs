use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::models::metadata::{GameMetadataPayload, MetadataSearchCandidate};
use crate::services::metadata::steam_store::{extract_four_digit_year, strip_basic_html};

#[derive(Debug, Deserialize)]
struct SgdbSearchEnvelope {
    data: Option<Vec<SgdbGameItem>>,
}

#[derive(Debug, Deserialize)]
struct SgdbGameItem {
    id: u64,
    name: String,
    release_date: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct SgdbAssetEnvelope {
    data: Option<Vec<SgdbAssetItem>>,
}

#[derive(Debug, Deserialize)]
struct SgdbAssetItem {
    url: String,
}

#[derive(Debug, Deserialize)]
struct RawgSearchEnvelope {
    results: Option<Vec<RawgGameSummary>>,
}

#[derive(Debug, Deserialize)]
struct RawgGameSummary {
    id: u64,
    name: String,
    released: Option<String>,
    background_image: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawgGameDetail {
    id: u64,
    name: String,
    description_raw: Option<String>,
    description: Option<String>,
    released: Option<String>,
    background_image: Option<String>,
    developers: Option<Vec<NamedEntity>>,
    publishers: Option<Vec<NamedEntity>>,
    genres: Option<Vec<NamedEntity>>,
}

#[derive(Debug, Deserialize)]
struct NamedEntity {
    name: String,
}

#[derive(Debug, Deserialize)]
struct TwitchTokenResp {
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct IgdbGameItem {
    id: u64,
    name: String,
    summary: Option<String>,
    first_release_date: Option<i64>,
    cover: Option<IgdbImageRef>,
    genres: Option<Vec<NamedEntity>>,
    screenshots: Option<Vec<IgdbImageRef>>,
}

#[derive(Debug, Deserialize)]
struct IgdbImageRef {
    image_id: String,
}

pub async fn search_steamgriddb(
    client: &reqwest::Client,
    api_key: &str,
    query: &str,
) -> AppResult<Vec<MetadataSearchCandidate>> {
    let encoded: String = query
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect();
    let url = format!("https://www.steamgriddb.com/api/v2/search/autocomplete/{encoded}");

    let resp = client
        .get(url)
        .bearer_auth(api_key)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("SteamGridDB search failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "SteamGridDB returned HTTP {}",
            resp.status()
        )));
    }
    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("SteamGridDB read failed: {e}")))?;
    parse_sgdb_search_json(&raw)
}

pub async fn fetch_steamgriddb_artwork(
    client: &reqwest::Client,
    api_key: &str,
    game_id: &str,
) -> AppResult<GameMetadataPayload> {
    let cover_url = fetch_first_sgdb_asset(
        client,
        api_key,
        &format!(
            "https://www.steamgriddb.com/api/v2/grids/game/{game_id}?dimensions=600x900&limit=1"
        ),
    )
    .await;
    let banner_url = fetch_first_sgdb_asset(
        client,
        api_key,
        &format!("https://www.steamgriddb.com/api/v2/heroes/game/{game_id}?limit=1"),
    )
    .await;
    let logo_url = fetch_first_sgdb_asset(
        client,
        api_key,
        &format!("https://www.steamgriddb.com/api/v2/logos/game/{game_id}?limit=1"),
    )
    .await;

    Ok(GameMetadataPayload {
        provider: "steamgriddb".to_string(),
        external_id: game_id.to_string(),
        cover_url,
        banner_url,
        logo_url,
        ..Default::default()
    })
}

async fn fetch_first_sgdb_asset(
    client: &reqwest::Client,
    api_key: &str,
    url: &str,
) -> Option<String> {
    let resp = client.get(url).bearer_auth(api_key).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let env: SgdbAssetEnvelope = resp.json().await.ok()?;
    env.data?.into_iter().next().map(|a| a.url)
}

pub async fn search_rawg(
    client: &reqwest::Client,
    api_key: &str,
    query: &str,
) -> AppResult<Vec<MetadataSearchCandidate>> {
    let resp = client
        .get("https://api.rawg.io/api/games")
        .query(&[("key", api_key), ("search", query), ("page_size", "8")])
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("RAWG search failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "RAWG search returned HTTP {}",
            resp.status()
        )));
    }
    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("RAWG read failed: {e}")))?;
    parse_rawg_search_json(&raw)
}

pub async fn fetch_rawg_details(
    client: &reqwest::Client,
    api_key: &str,
    game_id: &str,
) -> AppResult<GameMetadataPayload> {
    let resp = client
        .get(format!("https://api.rawg.io/api/games/{game_id}"))
        .query(&[("key", api_key)])
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("RAWG details failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "RAWG details returned HTTP {}",
            resp.status()
        )));
    }
    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("RAWG details read failed: {e}")))?;
    parse_rawg_detail_json(&raw)
}

pub async fn search_igdb(
    client: &reqwest::Client,
    client_id: &str,
    client_secret: &str,
    query: &str,
) -> AppResult<Vec<MetadataSearchCandidate>> {
    let token = fetch_twitch_token(client, client_id, client_secret).await?;
    let safe_query = query.replace('"', "");
    let body = format!(
        "search \"{safe_query}\"; fields id,name,first_release_date,cover.image_id; limit 8;"
    );

    let resp = client
        .post("https://api.igdb.com/v4/games")
        .header("Client-ID", client_id)
        .bearer_auth(&token)
        .body(body)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("IGDB search failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "IGDB returned HTTP {}",
            resp.status()
        )));
    }
    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("IGDB read failed: {e}")))?;
    parse_igdb_search_json(&raw)
}

pub async fn fetch_igdb_details(
    client: &reqwest::Client,
    client_id: &str,
    client_secret: &str,
    game_id: &str,
) -> AppResult<GameMetadataPayload> {
    let token = fetch_twitch_token(client, client_id, client_secret).await?;
    let body = format!(
        "fields id,name,summary,first_release_date,cover.image_id,genres.name,screenshots.image_id; where id = {game_id}; limit 1;"
    );

    let resp = client
        .post("https://api.igdb.com/v4/games")
        .header("Client-ID", client_id)
        .bearer_auth(&token)
        .body(body)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("IGDB details failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "IGDB details returned HTTP {}",
            resp.status()
        )));
    }
    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("IGDB details read failed: {e}")))?;
    parse_igdb_detail_json(&raw)
}

async fn fetch_twitch_token(
    client: &reqwest::Client,
    client_id: &str,
    client_secret: &str,
) -> AppResult<String> {
    let resp = client
        .post("https://id.twitch.tv/oauth2/token")
        .query(&[
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("grant_type", "client_credentials"),
        ])
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Twitch OAuth failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "Twitch OAuth returned HTTP {}",
            resp.status()
        )));
    }
    let parsed: TwitchTokenResp = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Twitch OAuth parse failed: {e}")))?;
    Ok(parsed.access_token)
}

pub fn parse_sgdb_search_json(raw: &str) -> AppResult<Vec<MetadataSearchCandidate>> {
    let parsed: SgdbSearchEnvelope = serde_json::from_str(raw)?;
    Ok(parsed
        .data
        .unwrap_or_default()
        .into_iter()
        .take(8)
        .map(|item| {
            let year = item
                .release_date
                .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
                .map(|dt| i64::from(chrono::Datelike::year(&dt)));
            MetadataSearchCandidate {
                provider: "steamgriddb".to_string(),
                external_id: item.id.to_string(),
                title: item.name,
                release_year: year,
                thumbnail_url: None,
                subtitle: Some("SteamGridDB Artwork".to_string()),
            }
        })
        .collect())
}

pub fn parse_rawg_search_json(raw: &str) -> AppResult<Vec<MetadataSearchCandidate>> {
    let parsed: RawgSearchEnvelope = serde_json::from_str(raw)?;
    Ok(parsed
        .results
        .unwrap_or_default()
        .into_iter()
        .take(8)
        .map(|item| MetadataSearchCandidate {
            provider: "rawg".to_string(),
            external_id: item.id.to_string(),
            title: item.name,
            release_year: item.released.as_deref().and_then(extract_four_digit_year),
            thumbnail_url: item.background_image,
            subtitle: item.released,
        })
        .collect())
}

pub fn parse_rawg_detail_json(raw: &str) -> AppResult<GameMetadataPayload> {
    let item: RawgGameDetail = serde_json::from_str(raw)?;
    let description = item
        .description_raw
        .filter(|s| !s.trim().is_empty())
        .or_else(|| item.description.as_deref().map(strip_basic_html));

    Ok(GameMetadataPayload {
        provider: "rawg".to_string(),
        external_id: item.id.to_string(),
        title: Some(item.name),
        description,
        developer: item
            .developers
            .as_deref()
            .map(|d| {
                d.iter()
                    .map(|x| x.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|s| !s.is_empty()),
        publisher: item
            .publishers
            .as_deref()
            .map(|p| {
                p.iter()
                    .map(|x| x.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|s| !s.is_empty()),
        release_year: item.released.as_deref().and_then(extract_four_digit_year),
        release_date: item.released,
        genres: item
            .genres
            .unwrap_or_default()
            .into_iter()
            .map(|g| g.name)
            .collect(),
        save_game_dir: None,
        cover_url: item.background_image.clone(),
        banner_url: item.background_image,
        logo_url: None,
        screenshot_urls: Vec::new(),
    })
}

pub fn parse_igdb_search_json(raw: &str) -> AppResult<Vec<MetadataSearchCandidate>> {
    let items: Vec<IgdbGameItem> = serde_json::from_str(raw)?;
    Ok(items
        .into_iter()
        .map(|item| {
            let year = item
                .first_release_date
                .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
                .map(|dt| i64::from(chrono::Datelike::year(&dt)));
            let thumb = item.cover.map(|c| {
                format!(
                    "https://images.igdb.com/igdb/image/upload/t_cover_small_2x/{}.jpg",
                    c.image_id
                )
            });
            MetadataSearchCandidate {
                provider: "igdb".to_string(),
                external_id: item.id.to_string(),
                title: item.name,
                release_year: year,
                thumbnail_url: thumb,
                subtitle: Some("IGDB".to_string()),
            }
        })
        .collect())
}

pub fn parse_igdb_detail_json(raw: &str) -> AppResult<GameMetadataPayload> {
    let items: Vec<IgdbGameItem> = serde_json::from_str(raw)?;
    let item = items
        .into_iter()
        .next()
        .ok_or_else(|| AppError::NotFound("IGDB returned no game record".to_string()))?;

    let dt = item
        .first_release_date
        .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0));
    let release_date = dt.map(|d| d.format("%Y-%m-%d").to_string());
    let release_year = dt.map(|d| i64::from(chrono::Datelike::year(&d)));
    let cover_url = item.cover.map(|c| {
        format!(
            "https://images.igdb.com/igdb/image/upload/t_cover_big_2x/{}.jpg",
            c.image_id
        )
    });
    let screenshot_urls: Vec<String> = item
        .screenshots
        .unwrap_or_default()
        .into_iter()
        .take(6)
        .map(|s| {
            format!(
                "https://images.igdb.com/igdb/image/upload/t_screenshot_huge/{}.jpg",
                s.image_id
            )
        })
        .collect();
    let banner_url = screenshot_urls.first().cloned();

    Ok(GameMetadataPayload {
        provider: "igdb".to_string(),
        external_id: item.id.to_string(),
        title: Some(item.name),
        description: item.summary,
        developer: None,
        publisher: None,
        release_date,
        release_year,
        genres: item
            .genres
            .unwrap_or_default()
            .into_iter()
            .map(|g| g.name)
            .collect(),
        save_game_dir: None,
        cover_url,
        banner_url,
        logo_url: None,
        screenshot_urls,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_steamgriddb_rawg_and_igdb_payloads() {
        let sgdb = r#"{"data":[{"id":5254,"name":"Hades","release_date":1600300800}]}"#;
        let sgdb_res = parse_sgdb_search_json(sgdb).expect("sgdb");
        assert_eq!(sgdb_res.len(), 1);
        assert_eq!(sgdb_res[0].release_year, Some(2020));

        let rawg = r#"{
            "id": 274755,
            "name": "Hades",
            "description_raw": "Defy the god of the dead.",
            "released": "2020-09-17",
            "background_image": "https://media.rawg.io/hades.jpg",
            "developers": [{"name": "Supergiant Games"}],
            "publishers": [{"name": "Supergiant Games"}],
            "genres": [{"name": "Action"}, {"name": "Indie"}]
        }"#;
        let rawg_res = parse_rawg_detail_json(rawg).expect("rawg");
        assert_eq!(rawg_res.developer.as_deref(), Some("Supergiant Games"));
        assert_eq!(rawg_res.release_year, Some(2020));

        let igdb = r#"[{
            "id": 113112,
            "name": "Hades",
            "summary": "Rogue-like dungeon crawler.",
            "first_release_date": 1600300800,
            "cover": {"image_id": "co39vc"},
            "genres": [{"name": "Hack and slash"}],
            "screenshots": [{"image_id": "sc7abc"}]
        }]"#;
        let igdb_res = parse_igdb_detail_json(igdb).expect("igdb");
        assert_eq!(igdb_res.release_year, Some(2020));
        assert!(igdb_res
            .cover_url
            .as_deref()
            .unwrap_or_default()
            .contains("co39vc"));
    }
}
