use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::models::metadata::{GameMetadataPayload, MetadataSearchCandidate};

#[derive(Debug, Deserialize)]
struct SteamSearchResponse {
    items: Option<Vec<SteamSearchItem>>,
}

#[derive(Debug, Deserialize)]
struct SteamSearchItem {
    id: u64,
    name: String,
    tiny_image: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SteamAppDetailsEntry {
    success: bool,
    data: Option<SteamAppDetailsData>,
}

#[derive(Debug, Deserialize)]
struct SteamAppDetailsData {
    name: Option<String>,
    short_description: Option<String>,
    developers: Option<Vec<String>>,
    publishers: Option<Vec<String>>,
    release_date: Option<SteamReleaseDate>,
    genres: Option<Vec<SteamGenre>>,
    screenshots: Option<Vec<SteamScreenshot>>,
}

#[derive(Debug, Deserialize)]
struct SteamReleaseDate {
    date: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SteamGenre {
    description: String,
}

#[derive(Debug, Deserialize)]
struct SteamScreenshot {
    path_full: Option<String>,
}

pub async fn search_steam_store(
    client: &reqwest::Client,
    query: &str,
) -> AppResult<Vec<MetadataSearchCandidate>> {
    let resp = client
        .get("https://store.steampowered.com/api/storesearch/")
        .query(&[("term", query), ("l", "english"), ("cc", "us")])
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Steam Store search failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "Steam Store search returned HTTP {}",
            resp.status()
        )));
    }

    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("Steam Store read failed: {e}")))?;
    parse_steam_store_search_json(&raw)
}

pub async fn fetch_steam_app_details(
    client: &reqwest::Client,
    app_id: &str,
) -> AppResult<GameMetadataPayload> {
    let resp = client
        .get("https://store.steampowered.com/api/appdetails")
        .query(&[("appids", app_id), ("l", "english")])
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Steam appdetails request failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "Steam appdetails returned HTTP {}",
            resp.status()
        )));
    }

    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("Steam appdetails read failed: {e}")))?;
    parse_steam_app_details_json(app_id, &raw)
}

pub fn parse_steam_store_search_json(raw: &str) -> AppResult<Vec<MetadataSearchCandidate>> {
    let parsed: SteamSearchResponse = serde_json::from_str(raw)?;
    Ok(parsed
        .items
        .unwrap_or_default()
        .into_iter()
        .take(10)
        .map(|item| MetadataSearchCandidate {
            provider: "steam".to_string(),
            external_id: item.id.to_string(),
            title: item.name,
            release_year: None,
            thumbnail_url: item.tiny_image,
            subtitle: Some(format!("Steam AppID {}", item.id)),
        })
        .collect())
}

pub fn parse_steam_app_details_json(app_id: &str, raw: &str) -> AppResult<GameMetadataPayload> {
    let map: std::collections::HashMap<String, SteamAppDetailsEntry> = serde_json::from_str(raw)?;
    let entry = map
        .get(app_id)
        .ok_or_else(|| AppError::NotFound(format!("Steam AppID '{app_id}' missing in response")))?;

    if !entry.success {
        return Err(AppError::NotFound(format!(
            "Steam Store returned success=false for AppID '{app_id}'"
        )));
    }

    let data = entry
        .data
        .as_ref()
        .ok_or_else(|| AppError::NotFound(format!("Steam AppID '{app_id}' has no data")))?;

    let release_date = data
        .release_date
        .as_ref()
        .and_then(|r| r.date.clone())
        .filter(|s| !s.trim().is_empty());
    let release_year = release_date.as_deref().and_then(extract_four_digit_year);

    let screenshots = data
        .screenshots
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter_map(|s| s.path_full.clone())
        .take(6)
        .collect();

    Ok(GameMetadataPayload {
        provider: "steam".to_string(),
        external_id: app_id.to_string(),
        title: data.name.clone(),
        description: data
            .short_description
            .as_deref()
            .map(strip_basic_html)
            .filter(|s| !s.is_empty()),
        developer: data
            .developers
            .as_ref()
            .map(|d| d.join(", "))
            .filter(|s| !s.is_empty()),
        publisher: data
            .publishers
            .as_ref()
            .map(|p| p.join(", "))
            .filter(|s| !s.is_empty()),
        release_date,
        release_year,
        genres: data
            .genres
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|g| g.description.clone())
            .collect(),
        save_game_dir: None,
        cover_url: Some(format!(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/{app_id}/library_600x900_2x.jpg"
        )),
        banner_url: Some(format!(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/{app_id}/library_hero.jpg"
        )),
        logo_url: Some(format!(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/{app_id}/logo.png"
        )),
        screenshot_urls: screenshots,
    })
}

pub fn extract_four_digit_year(raw: &str) -> Option<i64> {
    let bytes = raw.as_bytes();
    if bytes.len() < 4 {
        return None;
    }
    for window in bytes.windows(4) {
        if window.iter().all(|b| b.is_ascii_digit()) {
            if let Ok(s) = std::str::from_utf8(window) {
                if let Ok(yr) = s.parse::<i64>() {
                    if (1970..=2100).contains(&yr) {
                        return Some(yr);
                    }
                }
            }
        }
    }
    None
}

pub fn strip_basic_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            other if !in_tag => out.push(other),
            _ => {}
        }
    }
    out.replace("&quot;", "\"")
        .replace("&amp;", "&")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_steam_store_search_and_app_details() {
        let search_json = r#"{
            "items": [
                { "id": 367520, "name": "Hollow Knight", "tiny_image": "https://cdn.example/tiny.jpg" }
            ]
        }"#;
        let results = parse_steam_store_search_json(search_json).expect("search");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].external_id, "367520");

        let detail_json = r#"{
            "367520": {
                "success": true,
                "data": {
                    "name": "Hollow Knight",
                    "short_description": "<b>Forge</b> your own path in Hallownest!",
                    "developers": ["Team Cherry"],
                    "publishers": ["Team Cherry"],
                    "release_date": { "date": "24 Feb, 2017" },
                    "genres": [{ "description": "Action" }, { "description": "Indie" }],
                    "screenshots": [{ "path_full": "https://cdn.example/s1.jpg" }]
                }
            }
        }"#;
        let payload = parse_steam_app_details_json("367520", detail_json).expect("detail");
        assert_eq!(
            payload.description.as_deref(),
            Some("Forge your own path in Hallownest!")
        );
        assert_eq!(payload.release_year, Some(2017));
        assert_eq!(payload.genres, vec!["Action", "Indie"]);
        assert!(payload
            .cover_url
            .as_deref()
            .unwrap_or_default()
            .contains("library_600x900_2x.jpg"));
    }
}
