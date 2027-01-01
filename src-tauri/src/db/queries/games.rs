use std::collections::{BTreeSet, HashMap};

use chrono::{Duration, Utc};
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::db::queries::collections::get_game_collection_ids;
use crate::error::{AppError, AppResult};
use crate::models::game::{
    GameCardItem, GameDetail, GameMediaItem, GameRecord, LibraryFilterOptions, LibraryQueryInput,
    NewGameInput, SystemRequirements, UpdateGameInput, UpsertMediaInput,
};
use crate::models::home::{DailyPlaytimePoint, HomeFeed, RecentAchievementItem};

pub const VALID_PLATFORMS: &[&str] = &[
    "steam",
    "epic",
    "gog",
    "ubisoft",
    "ea",
    "xbox",
    "local",
    "non_steam",
    "emulator",
];

const VALID_STATUSES: &[&str] = &["installed", "missing", "uninstalled"];
const VALID_MEDIA_KINDS: &[&str] = &["cover", "banner", "logo", "screenshot", "trailer", "icon"];

fn normalize_opt_str(input: &Option<String>) -> Option<String> {
    input
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

fn parse_genres(raw: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(raw).unwrap_or_default()
}

fn check_duplicates(
    conn: &Connection,
    platform: &str,
    platform_app_id: Option<&str>,
    executable_path: Option<&str>,
    exclude_game_id: Option<&str>,
) -> AppResult<()> {
    if let Some(app_id) = platform_app_id {
        let count: i64 = match exclude_game_id {
            Some(exclude_id) => conn.query_row(
                "SELECT COUNT(*) FROM games WHERE platform = ?1 AND platform_app_id = ?2 AND id != ?3",
                params![platform, app_id, exclude_id],
                |r| r.get(0),
            )?,
            None => conn.query_row(
                "SELECT COUNT(*) FROM games WHERE platform = ?1 AND platform_app_id = ?2",
                params![platform, app_id],
                |r| r.get(0),
            )?,
        };
        if count > 0 {
            return Err(AppError::Validation(format!(
                "duplicate game detected for platform '{platform}' and app ID '{app_id}'"
            )));
        }
    }

    if let Some(exe) = executable_path {
        let count: i64 = match exclude_game_id {
            Some(exclude_id) => conn.query_row(
                "SELECT COUNT(*) FROM games WHERE LOWER(executable_path) = LOWER(?1) AND id != ?2",
                params![exe, exclude_id],
                |r| r.get(0),
            )?,
            None => conn.query_row(
                "SELECT COUNT(*) FROM games WHERE LOWER(executable_path) = LOWER(?1)",
                params![exe],
                |r| r.get(0),
            )?,
        };
        if count > 0 {
            return Err(AppError::Validation(format!(
                "duplicate game detected with executable '{exe}'"
            )));
        }
    }

    Ok(())
}

pub fn insert_game(conn: &Connection, input: &NewGameInput) -> AppResult<GameRecord> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(AppError::Validation(
            "game title cannot be empty".to_string(),
        ));
    }
    if !VALID_PLATFORMS.contains(&input.platform.as_str()) {
        return Err(AppError::Validation(format!(
            "unsupported platform '{}'",
            input.platform
        )));
    }

    let platform_app_id = normalize_opt_str(&input.platform_app_id);
    let executable_path = normalize_opt_str(&input.executable_path);
    let install_dir = normalize_opt_str(&input.install_dir);
    let launch_args = normalize_opt_str(&input.launch_args);
    let emulator_profile_id = normalize_opt_str(&input.emulator_profile_id);
    let rom_path = normalize_opt_str(&input.rom_path);
    let launch_uri = normalize_opt_str(&input.launch_uri);
    let game_size_bytes = input.game_size_bytes.unwrap_or(0).max(0);
    let description = normalize_opt_str(&input.description);
    let developer = normalize_opt_str(&input.developer);
    let publisher = normalize_opt_str(&input.publisher);
    let release_date = normalize_opt_str(&input.release_date);
    let game_version = normalize_opt_str(&input.game_version);
    let save_game_dir = normalize_opt_str(&input.save_game_dir);

    check_duplicates(
        conn,
        &input.platform,
        platform_app_id.as_deref(),
        executable_path.as_deref(),
        None,
    )?;

    let genres_clean: Vec<String> = input
        .genres
        .clone()
        .unwrap_or_default()
        .into_iter()
        .map(|g| g.trim().to_string())
        .filter(|g| !g.is_empty())
        .collect();
    let genres_json = serde_json::to_string(&genres_clean)?;

    let derived_year = input.release_year.or_else(|| {
        release_date
            .as_deref()
            .and_then(|d| d.get(0..4))
            .and_then(|y| y.parse::<i64>().ok())
    });

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let sort_title = title.to_lowercase();

    conn.execute(
        "INSERT INTO games (
            id, title, sort_title, platform, platform_app_id,
            executable_path, install_dir, launch_args,
            emulator_profile_id, rom_path, launch_uri, game_size_bytes,
            description, developer, publisher, release_date, release_year,
            genres_json, game_version, save_game_dir, added_at, updated_at
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5,
            ?6, ?7, ?8,
            ?9, ?10, ?11, ?12,
            ?13, ?14, ?15, ?16, ?17,
            ?18, ?19, ?20, ?21, ?21
        )",
        params![
            id,
            title,
            sort_title,
            input.platform,
            platform_app_id,
            executable_path,
            install_dir,
            launch_args,
            emulator_profile_id,
            rom_path,
            launch_uri,
            game_size_bytes,
            description,
            developer,
            publisher,
            release_date,
            derived_year,
            genres_json,
            game_version,
            save_game_dir,
            now
        ],
    )?;

    if let Some(cover) = normalize_opt_str(&input.cover_path) {
        let _ = upsert_game_media(
            conn,
            &UpsertMediaInput {
                game_id: id.clone(),
                kind: "cover".to_string(),
                file_path: Some(cover),
                remote_url: None,
                is_primary: true,
            },
        )?;
    }
    if let Some(banner) = normalize_opt_str(&input.banner_path) {
        let _ = upsert_game_media(
            conn,
            &UpsertMediaInput {
                game_id: id.clone(),
                kind: "banner".to_string(),
                file_path: Some(banner),
                remote_url: None,
                is_primary: true,
            },
        )?;
    }
    if let Some(logo) = normalize_opt_str(&input.logo_path) {
        let _ = upsert_game_media(
            conn,
            &UpsertMediaInput {
                game_id: id.clone(),
                kind: "logo".to_string(),
                file_path: Some(logo),
                remote_url: None,
                is_primary: true,
            },
        )?;
    }

    get_game_by_id(conn, &id)
}

pub fn get_game_by_id(conn: &Connection, id: &str) -> AppResult<GameRecord> {
    let result = conn.query_row(
        "SELECT
            id, title, sort_title, platform, platform_app_id,
            executable_path, install_dir, launch_args, status,
            local_playtime_seconds, platform_playtime_seconds, last_played_at,
            is_favorite, is_hidden, added_at, updated_at
         FROM games
         WHERE id = ?1",
        params![id],
        |row| {
            Ok(GameRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                sort_title: row.get(2)?,
                platform: row.get(3)?,
                platform_app_id: row.get(4)?,
                executable_path: row.get(5)?,
                install_dir: row.get(6)?,
                launch_args: row.get(7)?,
                status: row.get(8)?,
                local_playtime_seconds: row.get(9)?,
                platform_playtime_seconds: row.get(10)?,
                last_played_at: row.get(11)?,
                is_favorite: row.get::<_, i64>(12)? == 1,
                is_hidden: row.get::<_, i64>(13)? == 1,
                added_at: row.get(14)?,
                updated_at: row.get(15)?,
            })
        },
    );

    match result {
        Ok(record) => Ok(record),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            Err(AppError::NotFound(format!("game '{id}' not found")))
        }
        Err(err) => Err(AppError::Database(err)),
    }
}

pub fn list_games(conn: &Connection, query: &LibraryQueryInput) -> AppResult<Vec<GameCardItem>> {
    // Load collection membership map in one single query for O(1) lookup per game
    let mut collection_map: HashMap<String, Vec<String>> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT game_id, collection_id FROM collection_games ORDER BY position ASC")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (game_id, collection_id) = row?;
            collection_map
                .entry(game_id)
                .or_default()
                .push(collection_id);
        }
    }

    let order_clause = match query.sort_by.as_deref().unwrap_or("title") {
        "last_played" => {
            if query.sort_dir.as_deref() == Some("asc") {
                "ORDER BY (g.last_played_at IS NULL) ASC, g.last_played_at ASC, g.sort_title COLLATE NOCASE ASC"
            } else {
                "ORDER BY (g.last_played_at IS NULL) ASC, g.last_played_at DESC, g.sort_title COLLATE NOCASE ASC"
            }
        }
        "playtime" => {
            if query.sort_dir.as_deref() == Some("asc") {
                "ORDER BY (g.local_playtime_seconds + g.platform_playtime_seconds) ASC, g.sort_title COLLATE NOCASE ASC"
            } else {
                "ORDER BY (g.local_playtime_seconds + g.platform_playtime_seconds) DESC, g.sort_title COLLATE NOCASE ASC"
            }
        }
        "added" => {
            if query.sort_dir.as_deref() == Some("asc") {
                "ORDER BY g.added_at ASC, g.sort_title COLLATE NOCASE ASC"
            } else {
                "ORDER BY g.added_at DESC, g.sort_title COLLATE NOCASE ASC"
            }
        }
        "release_year" => {
            if query.sort_dir.as_deref() == Some("asc") {
                "ORDER BY (g.release_year IS NULL) ASC, g.release_year ASC, g.sort_title COLLATE NOCASE ASC"
            } else {
                "ORDER BY (g.release_year IS NULL) ASC, g.release_year DESC, g.sort_title COLLATE NOCASE ASC"
            }
        }
        _ => {
            if query.sort_dir.as_deref() == Some("desc") {
                "ORDER BY g.sort_title COLLATE NOCASE DESC"
            } else {
                "ORDER BY g.sort_title COLLATE NOCASE ASC"
            }
        }
    };

    let sql = format!(
        "SELECT
            g.id,
            g.title,
            g.platform,
            g.platform_app_id,
            g.status,
            g.release_year,
            g.genres_json,
            g.developer,
            g.local_playtime_seconds,
            g.platform_playtime_seconds,
            g.last_played_at,
            g.is_favorite,
            g.is_hidden,
            g.added_at,
            g.executable_path,
            g.install_dir,
            (SELECT COALESCE(file_path, remote_url) FROM game_media m WHERE m.game_id = g.id AND m.kind = 'cover' ORDER BY m.is_primary DESC, m.created_at DESC LIMIT 1) AS cover_path,
            (SELECT COALESCE(file_path, remote_url) FROM game_media m WHERE m.game_id = g.id AND m.kind = 'banner' ORDER BY m.is_primary DESC, m.created_at DESC LIMIT 1) AS banner_path,
            (SELECT COALESCE(file_path, remote_url) FROM game_media m WHERE m.game_id = g.id AND m.kind = 'logo' ORDER BY m.is_primary DESC, m.created_at DESC LIMIT 1) AS logo_path,
            (SELECT COUNT(*) FROM achievement_unlocks u WHERE u.game_id = g.id) AS ach_unlocked,
            (SELECT COUNT(*) FROM achievements a WHERE a.game_id = g.id) AS ach_total,
            g.account_owner
         FROM games g
         {order_clause}"
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        let id: String = row.get(0)?;
        let genres_raw: String = row.get(6)?;
        let local_pt: i64 = row.get(8)?;
        let platform_pt: i64 = row.get(9)?;
        Ok(GameCardItem {
            id,
            title: row.get(1)?,
            platform: row.get(2)?,
            platform_app_id: row.get(3)?,
            account_owner: row.get(21)?,
            status: row.get(4)?,
            release_year: row.get(5)?,
            genres: parse_genres(&genres_raw),
            developer: row.get(7)?,
            local_playtime_seconds: local_pt,
            platform_playtime_seconds: platform_pt,
            total_playtime_seconds: local_pt + platform_pt,
            last_played_at: row.get(10)?,
            is_favorite: row.get::<_, i64>(11)? == 1,
            is_hidden: row.get::<_, i64>(12)? == 1,
            added_at: row.get(13)?,
            executable_path: row.get(14)?,
            install_dir: row.get(15)?,
            cover_path: row.get(16)?,
            banner_path: row.get(17)?,
            logo_path: row.get(18)?,
            collection_ids: Vec::new(),
            achievements_unlocked: row.get(19)?,
            achievements_total: row.get(20)?,
        })
    })?;

    let search_lower = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);
    let platform_filter = query
        .platform
        .as_deref()
        .filter(|p| !p.is_empty() && *p != "all");
    let genre_filter = query
        .genre
        .as_deref()
        .filter(|g| !g.is_empty() && *g != "all")
        .map(str::to_lowercase);
    let status_filter = query
        .status
        .as_deref()
        .filter(|s| !s.is_empty() && *s != "all");
    let collection_filter = query
        .collection_id
        .as_deref()
        .filter(|c| !c.is_empty() && *c != "all");
    let hidden_only = query.hidden_only.unwrap_or(false);
    let favorites_only = query.favorites_only.unwrap_or(false);

    let mut result = Vec::new();
    for row in rows {
        let mut item = row?;
        item.collection_ids = collection_map.remove(&item.id).unwrap_or_default();

        if hidden_only {
            if !item.is_hidden {
                continue;
            }
        } else if item.is_hidden {
            continue;
        }

        if favorites_only && !item.is_favorite {
            continue;
        }
        if let Some(p) = platform_filter {
            if item.platform != p {
                continue;
            }
        }
        if let Some(s) = status_filter {
            if item.status != s {
                continue;
            }
        }
        if let Some(y) = query.year {
            if item.release_year != Some(y) {
                continue;
            }
        }
        if let Some(ref genre) = genre_filter {
            if !item.genres.iter().any(|g| g.to_lowercase() == *genre) {
                continue;
            }
        }
        if let Some(col_id) = collection_filter {
            if !item.collection_ids.iter().any(|id| id == col_id) {
                continue;
            }
        }
        if let Some(ref q) = search_lower {
            let title_match = item.title.to_lowercase().contains(q);
            let dev_match = item
                .developer
                .as_deref()
                .map(|d| d.to_lowercase().contains(q))
                .unwrap_or(false);
            let genre_match = item.genres.iter().any(|g| g.to_lowercase().contains(q));
            if !title_match && !dev_match && !genre_match {
                continue;
            }
        }

        result.push(item);
    }

    Ok(result)
}

pub fn get_library_filters(conn: &Connection) -> AppResult<LibraryFilterOptions> {
    let mut platforms = BTreeSet::new();
    let mut genres = BTreeSet::new();
    let mut years = BTreeSet::new();
    let mut statuses = BTreeSet::new();

    let mut stmt = conn.prepare("SELECT platform, genres_json, release_year, status FROM games")?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<i64>>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;

    for row in rows {
        let (platform, genres_raw, year, status) = row?;
        platforms.insert(platform);
        statuses.insert(status);
        if let Some(y) = year {
            years.insert(y);
        }
        for genre in parse_genres(&genres_raw) {
            genres.insert(genre);
        }
    }

    let mut years_desc: Vec<i64> = years.into_iter().collect();
    years_desc.sort_by(|a, b| b.cmp(a));

    Ok(LibraryFilterOptions {
        platforms: platforms.into_iter().collect(),
        genres: genres.into_iter().collect(),
        years: years_desc,
        statuses: statuses.into_iter().collect(),
    })
}

pub fn get_game_detail(conn: &Connection, id: &str) -> AppResult<GameDetail> {
    let media = list_game_media(conn, id)?;
    let collection_ids = get_game_collection_ids(conn, id)?;

    let cover_path = media
        .iter()
        .find(|m| m.kind == "cover" && m.is_primary)
        .or_else(|| media.iter().find(|m| m.kind == "cover"))
        .and_then(|m| m.file_path.clone().or_else(|| m.remote_url.clone()));
    let banner_path = media
        .iter()
        .find(|m| m.kind == "banner" && m.is_primary)
        .or_else(|| media.iter().find(|m| m.kind == "banner"))
        .and_then(|m| m.file_path.clone().or_else(|| m.remote_url.clone()));
    let logo_path = media
        .iter()
        .find(|m| m.kind == "logo" && m.is_primary)
        .or_else(|| media.iter().find(|m| m.kind == "logo"))
        .and_then(|m| m.file_path.clone().or_else(|| m.remote_url.clone()));

    let achievements_unlocked: i64 = conn.query_row(
        "SELECT COUNT(*) FROM achievement_unlocks WHERE game_id = ?1",
        params![id],
        |r| r.get(0),
    )?;
    let achievements_total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM achievements WHERE game_id = ?1",
        params![id],
        |r| r.get(0),
    )?;

    let result = conn.query_row(
        "SELECT
            id, title, platform, platform_app_id, executable_path, install_dir,
            launch_args, working_dir, emulator_profile_id, rom_path, launch_uri,
            status, description, developer, publisher,
            release_date, release_year, genres_json, system_requirements_json,
            game_size_bytes, game_version, save_game_dir, personal_notes,
            local_playtime_seconds, platform_playtime_seconds, last_played_at,
            is_favorite, is_hidden, added_at, updated_at, account_owner
         FROM games
         WHERE id = ?1",
        params![id],
        |row| {
            let genres_raw: String = row.get(17)?;
            let reqs_raw: Option<String> = row.get(18)?;
            let system_requirements = reqs_raw
                .as_deref()
                .and_then(|raw| serde_json::from_str::<SystemRequirements>(raw).ok());
            let local_pt: i64 = row.get(23)?;
            let platform_pt: i64 = row.get(24)?;

            Ok(GameDetail {
                id: row.get(0)?,
                title: row.get(1)?,
                platform: row.get(2)?,
                platform_app_id: row.get(3)?,
                account_owner: row.get(30)?,
                executable_path: row.get(4)?,
                install_dir: row.get(5)?,
                launch_args: row.get(6)?,
                working_dir: row.get(7)?,
                emulator_profile_id: row.get(8)?,
                rom_path: row.get(9)?,
                launch_uri: row.get(10)?,
                status: row.get(11)?,
                description: row.get(12)?,
                developer: row.get(13)?,
                publisher: row.get(14)?,
                release_date: row.get(15)?,
                release_year: row.get(16)?,
                genres: parse_genres(&genres_raw),
                system_requirements,
                game_size_bytes: row.get(19)?,
                game_version: row.get(20)?,
                save_game_dir: row.get(21)?,
                personal_notes: row.get(22)?,
                local_playtime_seconds: local_pt,
                platform_playtime_seconds: platform_pt,
                total_playtime_seconds: local_pt + platform_pt,
                last_played_at: row.get(25)?,
                is_favorite: row.get::<_, i64>(26)? == 1,
                is_hidden: row.get::<_, i64>(27)? == 1,
                added_at: row.get(28)?,
                updated_at: row.get(29)?,
                cover_path: cover_path.clone(),
                banner_path: banner_path.clone(),
                logo_path: logo_path.clone(),
                media: media.clone(),
                collection_ids: collection_ids.clone(),
                achievements_unlocked,
                achievements_total,
            })
        },
    );

    match result {
        Ok(detail) => Ok(detail),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            Err(AppError::NotFound(format!("game '{id}' not found")))
        }
        Err(err) => Err(AppError::Database(err)),
    }
}

pub fn update_game(conn: &Connection, input: &UpdateGameInput) -> AppResult<GameDetail> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(AppError::Validation(
            "game title cannot be empty".to_string(),
        ));
    }
    if !VALID_PLATFORMS.contains(&input.platform.as_str()) {
        return Err(AppError::Validation(format!(
            "unsupported platform '{}'",
            input.platform
        )));
    }
    if !VALID_STATUSES.contains(&input.status.as_str()) {
        return Err(AppError::Validation(format!(
            "unsupported status '{}'",
            input.status
        )));
    }

    let platform_app_id = normalize_opt_str(&input.platform_app_id);
    let executable_path = normalize_opt_str(&input.executable_path);
    check_duplicates(
        conn,
        &input.platform,
        platform_app_id.as_deref(),
        executable_path.as_deref(),
        Some(&input.id),
    )?;

    let genres_clean: Vec<String> = input
        .genres
        .iter()
        .map(|g| g.trim().to_string())
        .filter(|g| !g.is_empty())
        .collect();
    let genres_json = serde_json::to_string(&genres_clean)?;
    let reqs_json = match &input.system_requirements {
        Some(reqs) => Some(serde_json::to_string(reqs)?),
        None => None,
    };

    let now = Utc::now().to_rfc3339();
    let affected = conn.execute(
        "UPDATE games SET
            title = ?1,
            sort_title = ?2,
            platform = ?3,
            platform_app_id = ?4,
            executable_path = ?5,
            install_dir = ?6,
            launch_args = ?7,
            working_dir = ?8,
            emulator_profile_id = ?9,
            rom_path = ?10,
            launch_uri = ?11,
            status = ?12,
            description = ?13,
            developer = ?14,
            publisher = ?15,
            release_date = ?16,
            release_year = ?17,
            genres_json = ?18,
            system_requirements_json = ?19,
            game_size_bytes = COALESCE(?20, game_size_bytes),
            game_version = ?21,
            save_game_dir = ?22,
            personal_notes = COALESCE(?23, personal_notes),
            updated_at = ?24
         WHERE id = ?25",
        params![
            title,
            title.to_lowercase(),
            input.platform,
            platform_app_id,
            executable_path,
            normalize_opt_str(&input.install_dir),
            normalize_opt_str(&input.launch_args),
            normalize_opt_str(&input.working_dir),
            normalize_opt_str(&input.emulator_profile_id),
            normalize_opt_str(&input.rom_path),
            normalize_opt_str(&input.launch_uri),
            input.status,
            normalize_opt_str(&input.description),
            normalize_opt_str(&input.developer),
            normalize_opt_str(&input.publisher),
            normalize_opt_str(&input.release_date),
            input.release_year,
            genres_json,
            reqs_json,
            input.game_size_bytes,
            normalize_opt_str(&input.game_version),
            normalize_opt_str(&input.save_game_dir),
            input.personal_notes,
            now,
            input.id
        ],
    )?;

    if affected == 0 {
        return Err(AppError::NotFound(format!("game '{}' not found", input.id)));
    }

    get_game_detail(conn, &input.id)
}

pub fn update_game_notes(conn: &Connection, id: &str, notes: &str) -> AppResult<GameDetail> {
    let now = Utc::now().to_rfc3339();
    let affected = conn.execute(
        "UPDATE games SET personal_notes = ?1, updated_at = ?2 WHERE id = ?3",
        params![notes, now, id],
    )?;
    if affected == 0 {
        return Err(AppError::NotFound(format!("game '{id}' not found")));
    }
    get_game_detail(conn, id)
}

pub fn toggle_game_favorite(conn: &Connection, id: &str) -> AppResult<bool> {
    let current: i64 = conn
        .query_row(
            "SELECT is_favorite FROM games WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|err| match err {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("game '{id}' not found"))
            }
            other => AppError::Database(other),
        })?;

    let next = if current == 1 { 0 } else { 1 };
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE games SET is_favorite = ?1, updated_at = ?2 WHERE id = ?3",
        params![next, now, id],
    )?;
    Ok(next == 1)
}

pub fn toggle_game_hidden(conn: &Connection, id: &str) -> AppResult<bool> {
    let current: i64 = conn
        .query_row(
            "SELECT is_hidden FROM games WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|err| match err {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("game '{id}' not found"))
            }
            other => AppError::Database(other),
        })?;

    let next = if current == 1 { 0 } else { 1 };
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE games SET is_hidden = ?1, updated_at = ?2 WHERE id = ?3",
        params![next, now, id],
    )?;
    Ok(next == 1)
}

pub fn touch_game_last_played(conn: &Connection, id: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE games SET last_played_at = ?1, updated_at = ?1 WHERE id = ?2",
        params![now, id],
    )?;
    Ok(())
}

pub fn delete_game(conn: &Connection, id: &str) -> AppResult<()> {
    let affected = conn.execute("DELETE FROM games WHERE id = ?1", params![id])?;
    if affected == 0 {
        return Err(AppError::NotFound(format!("game '{id}' not found")));
    }
    Ok(())
}

pub fn list_game_media(conn: &Connection, game_id: &str) -> AppResult<Vec<GameMediaItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, game_id, kind, source, file_path, remote_url, is_primary, created_at
         FROM game_media
         WHERE game_id = ?1
         ORDER BY is_primary DESC, created_at DESC",
    )?;
    let rows = stmt.query_map(params![game_id], |row| {
        Ok(GameMediaItem {
            id: row.get(0)?,
            game_id: row.get(1)?,
            kind: row.get(2)?,
            source: row.get(3)?,
            file_path: row.get(4)?,
            remote_url: row.get(5)?,
            is_primary: row.get::<_, i64>(6)? == 1,
            created_at: row.get(7)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn upsert_game_media(conn: &Connection, input: &UpsertMediaInput) -> AppResult<GameMediaItem> {
    if !VALID_MEDIA_KINDS.contains(&input.kind.as_str()) {
        return Err(AppError::Validation(format!(
            "unsupported media kind '{}'",
            input.kind
        )));
    }
    let file_path = normalize_opt_str(&input.file_path);
    let remote_url = normalize_opt_str(&input.remote_url);
    if file_path.is_none() && remote_url.is_none() {
        return Err(AppError::Validation(
            "media must include either a local file path or remote URL".to_string(),
        ));
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let is_primary = input.is_primary || matches!(input.kind.as_str(), "cover" | "banner" | "logo");

    let tx = conn.unchecked_transaction()?;
    if is_primary {
        tx.execute(
            "UPDATE game_media SET is_primary = 0 WHERE game_id = ?1 AND kind = ?2",
            params![input.game_id, input.kind],
        )?;
    }

    tx.execute(
        "INSERT INTO game_media (id, game_id, kind, source, file_path, remote_url, is_primary, created_at)
         VALUES (?1, ?2, ?3, 'custom', ?4, ?5, ?6, ?7)",
        params![
            id,
            input.game_id,
            input.kind,
            file_path,
            remote_url,
            if is_primary { 1 } else { 0 },
            now
        ],
    )?;
    tx.commit()?;

    Ok(GameMediaItem {
        id,
        game_id: input.game_id.clone(),
        kind: input.kind.clone(),
        source: "custom".to_string(),
        file_path,
        remote_url,
        is_primary,
        created_at: now,
    })
}

pub fn delete_game_media(conn: &Connection, media_id: &str) -> AppResult<()> {
    let affected = conn.execute("DELETE FROM game_media WHERE id = ?1", params![media_id])?;
    if affected == 0 {
        return Err(AppError::NotFound(format!("media '{media_id}' not found")));
    }
    Ok(())
}

pub fn get_home_feed(conn: &Connection) -> AppResult<HomeFeed> {
    let by_last_played = list_games(
        conn,
        &LibraryQueryInput {
            sort_by: Some("last_played".to_string()),
            sort_dir: Some("desc".to_string()),
            ..Default::default()
        },
    )?;

    let continue_playing: Vec<GameCardItem> = by_last_played
        .iter()
        .filter(|g| g.last_played_at.is_some())
        .take(6)
        .cloned()
        .collect();

    let recently_played: Vec<GameCardItem> = by_last_played
        .iter()
        .filter(|g| g.last_played_at.is_some())
        .take(8)
        .cloned()
        .collect();

    let favorite_games: Vec<GameCardItem> = by_last_played
        .iter()
        .filter(|g| g.is_favorite)
        .take(10)
        .cloned()
        .collect();

    let recently_added = list_games(
        conn,
        &LibraryQueryInput {
            sort_by: Some("added".to_string()),
            sort_dir: Some("desc".to_string()),
            ..Default::default()
        },
    )?
    .into_iter()
    .take(10)
    .collect::<Vec<_>>();

    // Featured priority: most recently played -> favorite -> most recently added
    let featured = continue_playing
        .first()
        .cloned()
        .or_else(|| favorite_games.first().cloned())
        .or_else(|| recently_added.first().cloned());

    // Aggregate last 7 calendar days of real play_sessions
    let today = Utc::now().date_naive();
    let start_date = today - Duration::days(6);
    let mut day_totals: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT substr(started_at, 1, 10) AS day, COALESCE(SUM(duration_seconds), 0)
             FROM play_sessions
             WHERE substr(started_at, 1, 10) >= ?1
             GROUP BY day",
        )?;
        let rows = stmt.query_map(params![start_date.format("%Y-%m-%d").to_string()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (day, secs) = row?;
            day_totals.insert(day, secs);
        }
    }

    let mut weekly_playtime = Vec::with_capacity(7);
    let mut weekly_total_seconds = 0;
    for offset in 0..7 {
        let day = start_date + Duration::days(offset);
        let iso = day.format("%Y-%m-%d").to_string();
        let label = day.format("%a").to_string();
        let seconds = *day_totals.get(&iso).unwrap_or(&0);
        weekly_total_seconds += seconds;
        weekly_playtime.push(DailyPlaytimePoint {
            date: iso,
            day_label: label,
            seconds,
        });
    }

    let mut recent_achievements = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT
                u.id,
                u.game_id,
                g.title,
                a.name,
                a.description,
                a.rarity_tier,
                a.xp_value,
                u.unlocked_at
             FROM achievement_unlocks u
             INNER JOIN achievements a ON a.id = u.achievement_id
             INNER JOIN games g ON g.id = u.game_id
             ORDER BY u.unlocked_at DESC
             LIMIT 6",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(RecentAchievementItem {
                id: row.get(0)?,
                game_id: row.get(1)?,
                game_title: row.get(2)?,
                name: row.get(3)?,
                description: row.get(4)?,
                rarity_tier: row.get(5)?,
                xp_value: row.get(6)?,
                unlocked_at: row.get(7)?,
            })
        })?;
        for row in rows {
            recent_achievements.push(row?);
        }
    }

    Ok(HomeFeed {
        featured,
        continue_playing,
        recently_played,
        favorite_games,
        recently_added,
        weekly_playtime,
        weekly_total_seconds,
        recent_achievements,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::system::get_library_summary;
    use crate::db::Database;

    fn sample_game(
        title: &str,
        platform: &str,
        app_id: Option<&str>,
        exe: Option<&str>,
    ) -> NewGameInput {
        NewGameInput {
            title: title.to_string(),
            platform: platform.to_string(),
            platform_app_id: app_id.map(ToOwned::to_owned),
            executable_path: exe.map(ToOwned::to_owned),
            install_dir: Some(format!("D:\\Games\\{title}")),
            launch_args: None,
            emulator_profile_id: None,
            rom_path: None,
            launch_uri: None,
            game_size_bytes: None,
            description: Some("Action RPG".to_string()),
            developer: Some("Team Cherry".to_string()),
            publisher: Some("Team Cherry".to_string()),
            release_date: Some("2017-02-24".to_string()),
            release_year: Some(2017),
            genres: Some(vec!["Metroidvania".to_string(), "Action".to_string()]),
            game_version: Some("1.5.78".to_string()),
            save_game_dir: None,
            cover_path: None,
            banner_path: None,
            logo_path: None,
        }
    }

    #[test]
    fn game_insert_prevents_duplicates_and_updates_summary() {
        let db = Database::open_in_memory().expect("db");

        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &sample_game(
                        "Hollow Knight",
                        "steam",
                        Some("367520"),
                        Some("D:\\Games\\HollowKnight\\hollow_knight.exe"),
                    ),
                )
            })
            .expect("insert first game");

        assert_eq!(game.title, "Hollow Knight");
        assert_eq!(game.status, "installed");

        let summary = db.with_conn(get_library_summary).expect("summary");
        assert_eq!(summary.total_games, 1);
        assert_eq!(summary.installed_games, 1);

        let dup_err = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &sample_game("Hollow Knight Duplicate", "steam", Some("367520"), None),
                )
            })
            .expect_err("duplicate steam app id must fail");
        assert_eq!(dup_err.code(), "VALIDATION_ERROR");
    }

    #[test]
    fn filtering_sorting_detail_notes_and_home_feed_work() {
        let db = Database::open_in_memory().expect("db");

        let g1 = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &sample_game("Hollow Knight", "steam", Some("367520"), None),
                )
            })
            .expect("insert g1");

        let g2 = db
            .with_conn(|conn| {
                let mut input = sample_game("Hades", "epic", Some("hades-epic"), None);
                input.release_year = Some(2020);
                input.genres = Some(vec!["Roguelike".to_string()]);
                insert_game(conn, &input)
            })
            .expect("insert g2");

        // Toggle favorite on g2, hide g1, verify filters
        let fav = db
            .with_conn(|conn| toggle_game_favorite(conn, &g2.id))
            .expect("fav");
        assert!(fav);

        let detail = db
            .with_conn(|conn| update_game_notes(conn, &g2.id, "Clear heat 32 next"))
            .expect("notes");
        assert_eq!(detail.personal_notes, "Clear heat 32 next");

        let only_epic = db
            .with_conn(|conn| {
                list_games(
                    conn,
                    &LibraryQueryInput {
                        platform: Some("epic".to_string()),
                        ..Default::default()
                    },
                )
            })
            .expect("list epic");
        assert_eq!(only_epic.len(), 1);
        assert_eq!(only_epic[0].title, "Hades");

        let hidden = db
            .with_conn(|conn| toggle_game_hidden(conn, &g1.id))
            .expect("hide");
        assert!(hidden);

        let visible = db
            .with_conn(|conn| list_games(conn, &LibraryQueryInput::default()))
            .expect("visible");
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, g2.id);

        let feed = db.with_conn(get_home_feed).expect("home feed");
        assert_eq!(feed.weekly_playtime.len(), 7);
        assert_eq!(feed.favorite_games.len(), 1);
        assert_eq!(feed.featured.expect("featured").id, g2.id);

        db.with_conn(|conn| delete_game(conn, &g1.id))
            .expect("delete");
    }
}
