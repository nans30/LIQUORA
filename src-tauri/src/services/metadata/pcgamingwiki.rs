use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::models::metadata::{GameMetadataPayload, MetadataSearchCandidate};
use crate::services::metadata::steam_store::extract_four_digit_year;

#[derive(Debug, Deserialize)]
struct CargoQueryEnvelope {
    cargoquery: Option<Vec<CargoRow>>,
}

#[derive(Debug, Deserialize)]
struct CargoRow {
    title: CargoTitleFields,
}

#[derive(Debug, Deserialize)]
struct CargoTitleFields {
    #[serde(rename = "Title")]
    page_name: Option<String>,
    #[serde(rename = "Developers")]
    developers: Option<String>,
    #[serde(rename = "Publishers")]
    publishers: Option<String>,
    #[serde(rename = "Released")]
    released: Option<String>,
    #[serde(rename = "Genres")]
    genres: Option<String>,
    #[serde(rename = "Steam AppID")]
    steam_app_id: Option<String>,
}

pub async fn search_pcgamingwiki(
    client: &reqwest::Client,
    query: &str,
) -> AppResult<Vec<MetadataSearchCandidate>> {
    let escaped = query.replace('\'', "''");
    let where_clause = format!("Infobox_game._pageName LIKE '%{escaped}%'");

    let resp = client
        .get("https://www.pcgamingwiki.com/w/api.php")
        .query(&[
            ("action", "cargoquery"),
            ("tables", "Infobox_game"),
            (
                "fields",
                "_pageName=Title,Developers,Publishers,Released,Genres,Steam_AppID",
            ),
            ("where", where_clause.as_str()),
            ("limit", "8"),
            ("format", "json"),
        ])
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("PCGamingWiki search failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "PCGamingWiki returned HTTP {}",
            resp.status()
        )));
    }

    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("PCGamingWiki read failed: {e}")))?;
    parse_pcgamingwiki_search_json(&raw)
}

pub async fn fetch_pcgamingwiki_details(
    client: &reqwest::Client,
    page_name: &str,
) -> AppResult<GameMetadataPayload> {
    let escaped = page_name.replace('\'', "''");
    let where_clause = format!("Infobox_game._pageName='{escaped}'");

    let resp = client
        .get("https://www.pcgamingwiki.com/w/api.php")
        .query(&[
            ("action", "cargoquery"),
            ("tables", "Infobox_game"),
            (
                "fields",
                "_pageName=Title,Developers,Publishers,Released,Genres,Steam_AppID",
            ),
            ("where", where_clause.as_str()),
            ("limit", "1"),
            ("format", "json"),
        ])
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("PCGamingWiki details failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "PCGamingWiki details returned HTTP {}",
            resp.status()
        )));
    }

    let raw = resp
        .text()
        .await
        .map_err(|e| AppError::Internal(format!("PCGamingWiki details read failed: {e}")))?;
    parse_pcgamingwiki_detail_json(page_name, &raw)
}

pub fn parse_pcgamingwiki_search_json(raw: &str) -> AppResult<Vec<MetadataSearchCandidate>> {
    let parsed: CargoQueryEnvelope = serde_json::from_str(raw)?;
    Ok(parsed
        .cargoquery
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            let page = row.title.page_name?.trim().to_string();
            if page.is_empty() {
                return None;
            }
            let year = row
                .title
                .released
                .as_deref()
                .and_then(extract_four_digit_year);
            Some(MetadataSearchCandidate {
                provider: "pcgamingwiki".to_string(),
                external_id: page.clone(),
                title: page,
                release_year: year,
                thumbnail_url: None,
                subtitle: row.title.developers.filter(|s| !s.is_empty()),
            })
        })
        .collect())
}

pub fn parse_pcgamingwiki_detail_json(
    page_name: &str,
    raw: &str,
) -> AppResult<GameMetadataPayload> {
    let parsed: CargoQueryEnvelope = serde_json::from_str(raw)?;
    let row = parsed
        .cargoquery
        .unwrap_or_default()
        .into_iter()
        .next()
        .ok_or_else(|| AppError::NotFound(format!("PCGamingWiki page '{page_name}' not found")))?;

    let title = row.title.page_name.unwrap_or_else(|| page_name.to_string());
    let release_date = row.title.released.filter(|s| !s.trim().is_empty());
    let release_year = release_date.as_deref().and_then(extract_four_digit_year);
    let genres = row
        .title
        .genres
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect();

    let steam_app = row
        .title
        .steam_app_id
        .as_deref()
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()));

    Ok(GameMetadataPayload {
        provider: "pcgamingwiki".to_string(),
        external_id: title.clone(),
        title: Some(title),
        description: None,
        developer: row.title.developers.filter(|s| !s.trim().is_empty()),
        publisher: row.title.publishers.filter(|s| !s.trim().is_empty()),
        release_date,
        release_year,
        genres,
        save_game_dir: None,
        cover_url: steam_app.map(|id| {
            format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/library_600x900_2x.jpg")
        }),
        banner_url: steam_app.map(|id| {
            format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/library_hero.jpg")
        }),
        logo_url: steam_app
            .map(|id| format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/logo.png")),
        screenshot_urls: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pcgamingwiki_cargo_json() {
        let json = r#"{
            "cargoquery": [
                {
                    "title": {
                        "Title": "Celeste",
                        "Developers": "Maddy Makes Games",
                        "Publishers": "Maddy Makes Games",
                        "Released": "2018-01-25",
                        "Genres": "Platform, Indie",
                        "Steam AppID": "504230"
                    }
                }
            ]
        }"#;
        let candidates = parse_pcgamingwiki_search_json(json).expect("search");
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].release_year, Some(2018));

        let detail = parse_pcgamingwiki_detail_json("Celeste", json).expect("detail");
        assert_eq!(detail.developer.as_deref(), Some("Maddy Makes Games"));
        assert_eq!(detail.genres, vec!["Platform", "Indie"]);
        assert!(detail
            .cover_url
            .as_deref()
            .unwrap_or_default()
            .contains("504230"));
    }
}
