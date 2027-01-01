use chrono::Utc;
use rusqlite::{params, types::Value as SqlValue, Connection};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::achievement::{
    AchievementOverview, AchievementQueryInput, AchievementRecord, AchievementUnlockedEvent,
    CreateLocalAchievementInput, GameAchievementSummary,
};
use crate::services::achievements::rarity::{
    compute_level_from_xp, RarityTier, INKO_PERFECT_EXTERNAL_KEY,
};

const MAX_SHOWCASED_TROPHIES: i64 = 12;

#[derive(Debug, Clone)]
pub struct UpsertAchievementDef {
    pub game_id: String,
    pub external_key: String,
    pub source: String,
    pub name: String,
    pub description: String,
    pub icon_unlocked_path: Option<String>,
    pub icon_locked_path: Option<String>,
    pub global_unlock_percent: Option<f64>,
    pub is_hidden: bool,
    pub max_progress: i64,
}

pub fn upsert_achievement_definition(
    conn: &Connection,
    def: &UpsertAchievementDef,
) -> AppResult<String> {
    let external_key = def.external_key.trim();
    let name = def.name.trim();
    if external_key.is_empty() || name.is_empty() {
        return Err(AppError::Validation(
            "achievement externalKey and name cannot be empty".to_string(),
        ));
    }

    let source = def.source.trim();
    if !matches!(source, "official_steam" | "local_plugin" | "custom") {
        return Err(AppError::Validation(format!(
            "unsupported achievement source '{source}'"
        )));
    }

    let (rarity_tier, xp_value) = if external_key == INKO_PERFECT_EXTERNAL_KEY {
        (RarityTier::Inko, RarityTier::Inko.xp_value())
    } else {
        let tier = RarityTier::from_percent(def.global_unlock_percent);
        (tier, tier.xp_value())
    };

    let max_progress = def.max_progress.max(1);
    let now = Utc::now().to_rfc3339();
    let new_id = Uuid::new_v4().to_string();

    conn.execute(
        "INSERT INTO achievements (
            id, game_id, external_key, source, name, description,
            icon_unlocked_path, icon_locked_path, global_unlock_percent,
            rarity_tier, xp_value, is_hidden, max_progress, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?14)
        ON CONFLICT(game_id, source, external_key) DO UPDATE SET
            name = excluded.name,
            description = excluded.description,
            icon_unlocked_path = COALESCE(excluded.icon_unlocked_path, achievements.icon_unlocked_path),
            icon_locked_path = COALESCE(excluded.icon_locked_path, achievements.icon_locked_path),
            global_unlock_percent = COALESCE(excluded.global_unlock_percent, achievements.global_unlock_percent),
            rarity_tier = CASE
                WHEN achievements.external_key = '__liquora_inko_perfect__' THEN 'inko'
                WHEN excluded.global_unlock_percent IS NOT NULL THEN excluded.rarity_tier
                ELSE achievements.rarity_tier
            END,
            xp_value = CASE
                WHEN achievements.external_key = '__liquora_inko_perfect__' THEN 500
                WHEN excluded.global_unlock_percent IS NOT NULL THEN excluded.xp_value
                ELSE achievements.xp_value
            END,
            is_hidden = excluded.is_hidden,
            max_progress = excluded.max_progress,
            updated_at = excluded.updated_at",
        params![
            new_id,
            def.game_id,
            external_key,
            source,
            name,
            def.description.trim(),
            def.icon_unlocked_path,
            def.icon_locked_path,
            def.global_unlock_percent,
            rarity_tier.as_str(),
            xp_value,
            if def.is_hidden { 1 } else { 0 },
            max_progress,
            now
        ],
    )?;

    let id: String = conn.query_row(
        "SELECT id FROM achievements WHERE game_id = ?1 AND source = ?2 AND external_key = ?3",
        params![def.game_id, source, external_key],
        |row| row.get(0),
    )?;
    Ok(id)
}

pub fn update_global_percent(
    conn: &Connection,
    game_id: &str,
    source: &str,
    external_key: &str,
    percent: f64,
) -> AppResult<bool> {
    if external_key == INKO_PERFECT_EXTERNAL_KEY || !percent.is_finite() {
        return Ok(false);
    }
    let tier = RarityTier::from_percent(Some(percent));
    let now = Utc::now().to_rfc3339();
    let changed = conn.execute(
        "UPDATE achievements
         SET global_unlock_percent = ?1, rarity_tier = ?2, xp_value = ?3, updated_at = ?4
         WHERE game_id = ?5 AND source = ?6 AND external_key = ?7",
        params![
            percent,
            tier.as_str(),
            tier.xp_value(),
            now,
            game_id,
            source,
            external_key
        ],
    )?;
    if changed > 0 {
        recompute_profile_xp(conn)?;
    }
    Ok(changed > 0)
}

pub fn record_unlock(
    conn: &Connection,
    achievement_id: &str,
    unlocked_at: Option<&str>,
    screenshot_path: Option<&str>,
) -> AppResult<Option<AchievementUnlockedEvent>> {
    let already: i64 = conn.query_row(
        "SELECT COUNT(*) FROM achievement_unlocks WHERE achievement_id = ?1",
        params![achievement_id],
        |row| row.get(0),
    )?;
    if already > 0 {
        return Ok(None);
    }

    let rec = get_achievement_by_id(conn, achievement_id)?;
    let ts = unlocked_at
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| Utc::now().to_rfc3339());

    conn.execute(
        "INSERT OR IGNORE INTO achievement_unlocks (
            id, achievement_id, game_id, current_progress, unlocked_at, screenshot_path, is_showcased
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
        params![
            Uuid::new_v4().to_string(),
            rec.id,
            rec.game_id,
            rec.max_progress,
            ts,
            screenshot_path
        ],
    )?;

    conn.execute(
        "INSERT INTO achievement_progress (achievement_id, current_progress, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(achievement_id) DO UPDATE SET
            current_progress = excluded.current_progress,
            updated_at = excluded.updated_at",
        params![rec.id, rec.max_progress, ts],
    )?;

    recompute_profile_xp(conn)?;

    Ok(Some(AchievementUnlockedEvent {
        achievement_id: rec.id,
        game_id: rec.game_id,
        game_title: rec.game_title,
        name: rec.name,
        description: rec.description,
        source: rec.source,
        rarity_tier: rec.rarity_tier,
        xp_value: rec.xp_value,
        unlocked_at: ts,
        screenshot_path: screenshot_path.map(ToOwned::to_owned),
        is_inko_perfect: rec.external_key == INKO_PERFECT_EXTERNAL_KEY,
    }))
}

pub fn check_and_award_inko_perfect(
    conn: &Connection,
    game_id: &str,
    screenshot_path: Option<&str>,
) -> AppResult<Option<AchievementUnlockedEvent>> {
    let (total_non_inko, unlocked_non_inko): (i64, i64) = conn.query_row(
        "SELECT
            COUNT(a.id),
            COUNT(u.id)
         FROM achievements a
         LEFT JOIN achievement_unlocks u ON u.achievement_id = a.id
         WHERE a.game_id = ?1 AND a.external_key != ?2",
        params![game_id, INKO_PERFECT_EXTERNAL_KEY],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    if total_non_inko <= 0 || unlocked_non_inko < total_non_inko {
        return Ok(None);
    }

    let game_title: String = conn.query_row(
        "SELECT title FROM games WHERE id = ?1",
        params![game_id],
        |row| row.get(0),
    )?;

    let inko_id = upsert_achievement_definition(
        conn,
        &UpsertAchievementDef {
            game_id: game_id.to_string(),
            external_key: INKO_PERFECT_EXTERNAL_KEY.to_string(),
            source: "custom".to_string(),
            name: "INKO Perfect Mastery".to_string(),
            description: format!("Completed 100% of tracked achievements in {game_title}."),
            icon_unlocked_path: None,
            icon_locked_path: None,
            global_unlock_percent: None,
            is_hidden: false,
            max_progress: 1,
        },
    )?;

    record_unlock(conn, &inko_id, None, screenshot_path)
}

pub fn set_locked_progress(
    conn: &Connection,
    achievement_id: &str,
    current_progress: i64,
) -> AppResult<()> {
    let rec = get_achievement_by_id(conn, achievement_id)?;
    let clamped = current_progress.clamp(0, rec.max_progress);
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO achievement_progress (achievement_id, current_progress, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(achievement_id) DO UPDATE SET
            current_progress = excluded.current_progress,
            updated_at = excluded.updated_at",
        params![achievement_id, clamped, now],
    )?;
    Ok(())
}

pub fn update_local_achievement_progress(
    conn: &Connection,
    achievement_id: &str,
    current_progress: i64,
    force_unlock: Option<bool>,
    screenshot_path: Option<&str>,
) -> AppResult<(AchievementRecord, Vec<AchievementUnlockedEvent>)> {
    let existing = get_achievement_by_id(conn, achievement_id)?;
    if existing.source == "official_steam" {
        return Err(AppError::Validation(
            "Official Steam achievements are read-only in LIQUORA and cannot be modified manually."
                .to_string(),
        ));
    }

    let clamped = current_progress.clamp(0, existing.max_progress);
    let should_unlock = force_unlock.unwrap_or(false) || clamped >= existing.max_progress;

    let mut events = Vec::new();
    if should_unlock {
        if let Some(ev) = record_unlock(conn, &existing.id, None, screenshot_path)? {
            events.push(ev);
        }
        if let Some(inko) = check_and_award_inko_perfect(conn, &existing.game_id, screenshot_path)?
        {
            events.push(inko);
        }
    } else if !existing.unlocked {
        set_locked_progress(conn, &existing.id, clamped)?;
    }

    let updated = get_achievement_by_id(conn, achievement_id)?;
    Ok((updated, events))
}

pub fn create_local_achievement(
    conn: &Connection,
    input: &CreateLocalAchievementInput,
    screenshot_path: Option<&str>,
) -> AppResult<(AchievementRecord, Vec<AchievementUnlockedEvent>)> {
    let game_exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM games WHERE id = ?1",
        params![input.game_id],
        |row| row.get(0),
    )?;
    if game_exists == 0 {
        return Err(AppError::NotFound(format!(
            "game '{}' not found",
            input.game_id
        )));
    }

    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation(
            "achievement name cannot be empty".to_string(),
        ));
    }

    let external_key = input
        .external_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| {
            let slug: String = name
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            format!(
                "local_{}_{}",
                slug.trim_matches('_'),
                &Uuid::new_v4().to_string()[..6]
            )
        });

    let id = upsert_achievement_definition(
        conn,
        &UpsertAchievementDef {
            game_id: input.game_id.clone(),
            external_key,
            source: "custom".to_string(),
            name: name.to_string(),
            description: input.description.clone().unwrap_or_default(),
            icon_unlocked_path: None,
            icon_locked_path: None,
            global_unlock_percent: None,
            is_hidden: input.is_hidden.unwrap_or(false),
            max_progress: input.max_progress.unwrap_or(1).max(1),
        },
    )?;

    let mut events = Vec::new();
    if input.unlock_now.unwrap_or(false) {
        if let Some(ev) = record_unlock(conn, &id, None, screenshot_path)? {
            events.push(ev);
        }
        if let Some(inko) = check_and_award_inko_perfect(conn, &input.game_id, screenshot_path)? {
            events.push(inko);
        }
    }

    let record = get_achievement_by_id(conn, &id)?;
    Ok((record, events))
}

pub fn delete_local_achievement(conn: &Connection, achievement_id: &str) -> AppResult<()> {
    let rec = get_achievement_by_id(conn, achievement_id)?;
    if rec.source == "official_steam" {
        return Err(AppError::Validation(
            "Official Steam achievements cannot be deleted manually.".to_string(),
        ));
    }

    conn.execute(
        "DELETE FROM achievements WHERE id = ?1",
        params![achievement_id],
    )?;
    recompute_profile_xp(conn)?;
    Ok(())
}

pub fn toggle_showcase(conn: &Connection, achievement_id: &str) -> AppResult<bool> {
    let current: Result<i64, rusqlite::Error> = conn.query_row(
        "SELECT is_showcased FROM achievement_unlocks WHERE achievement_id = ?1",
        params![achievement_id],
        |row| row.get(0),
    );

    let is_currently_showcased = match current {
        Ok(v) => v != 0,
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            return Err(AppError::Validation(
                "Only unlocked trophies can be pinned to the Showcase.".to_string(),
            ));
        }
        Err(err) => return Err(AppError::Database(err)),
    };

    if !is_currently_showcased {
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM achievement_unlocks WHERE is_showcased = 1",
            [],
            |row| row.get(0),
        )?;
        if count >= MAX_SHOWCASED_TROPHIES {
            return Err(AppError::Validation(format!(
                "Showcase can hold up to {MAX_SHOWCASED_TROPHIES} pinned trophies. Unpin one first."
            )));
        }
    }

    let next = if is_currently_showcased { 0 } else { 1 };
    conn.execute(
        "UPDATE achievement_unlocks SET is_showcased = ?1 WHERE achievement_id = ?2",
        params![next, achievement_id],
    )?;

    Ok(next == 1)
}

pub fn attach_unlock_screenshot(
    conn: &Connection,
    achievement_id: &str,
    screenshot_path: &str,
) -> AppResult<()> {
    conn.execute(
        "UPDATE achievement_unlocks SET screenshot_path = ?1 WHERE achievement_id = ?2",
        params![screenshot_path, achievement_id],
    )?;
    Ok(())
}

pub fn recompute_profile_xp(conn: &Connection) -> AppResult<(i64, i64)> {
    let trophy_xp: i64 = conn.query_row(
        "SELECT COALESCE(SUM(a.xp_value), 0)
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id",
        [],
        |row| row.get(0),
    )?;
    let hunt_xp: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(xp_awarded), 0) FROM ink_hunt_claims",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    let total_xp = trophy_xp + hunt_xp;
    let level = compute_level_from_xp(total_xp);
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE user_profile SET xp = ?1, level = ?2, updated_at = ?3 WHERE id = 'local'",
        params![total_xp, level, now],
    )?;
    Ok((total_xp, level))
}

pub fn get_achievement_by_id(conn: &Connection, id: &str) -> AppResult<AchievementRecord> {
    let mut stmt = conn.prepare(
        "SELECT
            a.id, a.game_id, g.title, g.platform, a.external_key, a.source,
            a.name, a.description, a.icon_unlocked_path, a.icon_locked_path,
            a.global_unlock_percent, a.rarity_tier, a.xp_value, a.is_hidden, a.max_progress,
            COALESCE(u.current_progress, p.current_progress, 0) AS current_progress,
            CASE WHEN u.id IS NOT NULL THEN 1 ELSE 0 END AS unlocked,
            u.unlocked_at, u.screenshot_path, COALESCE(u.is_showcased, 0)
         FROM achievements a
         INNER JOIN games g ON g.id = a.game_id
         LEFT JOIN achievement_unlocks u ON u.achievement_id = a.id
         LEFT JOIN achievement_progress p ON p.achievement_id = a.id
         WHERE a.id = ?1",
    )?;
    let result = stmt.query_row(params![id], map_achievement_row);
    match result {
        Ok(rec) => Ok(rec),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            Err(AppError::NotFound(format!("achievement '{id}' not found")))
        }
        Err(err) => Err(AppError::Database(err)),
    }
}

pub fn list_achievements(
    conn: &Connection,
    query: &AchievementQueryInput,
) -> AppResult<Vec<AchievementRecord>> {
    let mut sql = String::from(
        "SELECT
            a.id, a.game_id, g.title, g.platform, a.external_key, a.source,
            a.name, a.description, a.icon_unlocked_path, a.icon_locked_path,
            a.global_unlock_percent, a.rarity_tier, a.xp_value, a.is_hidden, a.max_progress,
            COALESCE(u.current_progress, p.current_progress, 0) AS current_progress,
            CASE WHEN u.id IS NOT NULL THEN 1 ELSE 0 END AS unlocked,
            u.unlocked_at, u.screenshot_path, COALESCE(u.is_showcased, 0)
         FROM achievements a
         INNER JOIN games g ON g.id = a.game_id
         LEFT JOIN achievement_unlocks u ON u.achievement_id = a.id
         LEFT JOIN achievement_progress p ON p.achievement_id = a.id
         WHERE 1 = 1",
    );
    let mut values: Vec<SqlValue> = Vec::new();

    if let Some(ref game_id) = query.game_id {
        if !game_id.trim().is_empty() && game_id != "all" {
            sql.push_str(" AND a.game_id = ?");
            values.push(SqlValue::Text(game_id.trim().to_string()));
        }
    }

    if let Some(ref source) = query.source {
        match source.trim() {
            "official_steam" | "local_plugin" | "custom" => {
                sql.push_str(" AND a.source = ?");
                values.push(SqlValue::Text(source.trim().to_string()));
            }
            "local" => {
                sql.push_str(" AND a.source IN ('local_plugin', 'custom')");
            }
            _ => {}
        }
    }

    if let Some(ref rarity) = query.rarity {
        if !rarity.trim().is_empty() && rarity != "all" {
            sql.push_str(" AND a.rarity_tier = ?");
            values.push(SqlValue::Text(rarity.trim().to_lowercase()));
        }
    }

    if let Some(ref status) = query.status {
        match status.trim() {
            "unlocked" => sql.push_str(" AND u.id IS NOT NULL"),
            "locked" => sql.push_str(" AND u.id IS NULL"),
            _ => {}
        }
    }

    if let Some(ref search) = query.search {
        let term = search.trim();
        if !term.is_empty() {
            let pattern = format!("%{}%", term.to_lowercase());
            sql.push_str(
                " AND (LOWER(a.name) LIKE ? OR LOWER(a.description) LIKE ? OR LOWER(g.title) LIKE ?)",
            );
            values.push(SqlValue::Text(pattern.clone()));
            values.push(SqlValue::Text(pattern.clone()));
            values.push(SqlValue::Text(pattern));
        }
    }

    let limit = query.limit.unwrap_or(400).clamp(1, 2000);
    sql.push_str(
        " ORDER BY
            CASE WHEN a.external_key = '__liquora_inko_perfect__' THEN 0 ELSE 1 END ASC,
            CASE WHEN u.id IS NOT NULL THEN 0 ELSE 1 END ASC,
            u.unlocked_at DESC,
            a.name COLLATE NOCASE ASC
          LIMIT ?",
    );
    values.push(SqlValue::Integer(limit));

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(values), map_achievement_row)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn get_game_achievement_summary(
    conn: &Connection,
    game_id: &str,
) -> AppResult<GameAchievementSummary> {
    let (game_title, platform): (String, String) = conn
        .query_row(
            "SELECT title, platform FROM games WHERE id = ?1",
            params![game_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|_| AppError::NotFound(format!("game '{game_id}' not found")))?;

    let (total_count, unlocked_count): (i64, i64) = conn.query_row(
        "SELECT COUNT(a.id), COUNT(u.id)
         FROM achievements a
         LEFT JOIN achievement_unlocks u ON u.achievement_id = a.id
         WHERE a.game_id = ?1 AND a.external_key != ?2",
        params![game_id, INKO_PERFECT_EXTERNAL_KEY],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let has_inko_trophy: bool = conn.query_row(
        "SELECT COUNT(u.id) > 0
         FROM achievements a
         INNER JOIN achievement_unlocks u ON u.achievement_id = a.id
         WHERE a.game_id = ?1 AND a.external_key = ?2",
        params![game_id, INKO_PERFECT_EXTERNAL_KEY],
        |row| row.get(0),
    )?;

    let earned_xp: i64 = conn.query_row(
        "SELECT COALESCE(SUM(a.xp_value), 0)
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         WHERE a.game_id = ?1",
        params![game_id],
        |row| row.get(0),
    )?;

    let completion_percent = if total_count > 0 {
        ((unlocked_count as f64 / total_count as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    Ok(GameAchievementSummary {
        game_id: game_id.to_string(),
        game_title,
        platform,
        unlocked_count,
        total_count,
        completion_percent,
        is_perfect_game: total_count > 0 && unlocked_count == total_count,
        has_inko_trophy,
        earned_xp,
    })
}

pub fn get_achievement_overview(conn: &Connection) -> AppResult<AchievementOverview> {
    let (total_achievements, unlocked_achievements): (i64, i64) = conn.query_row(
        "SELECT COUNT(a.id), COUNT(u.id)
         FROM achievements a
         LEFT JOIN achievement_unlocks u ON u.achievement_id = a.id
         WHERE a.external_key != ?1",
        params![INKO_PERFECT_EXTERNAL_KEY],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let completion_percent = if total_achievements > 0 {
        ((unlocked_achievements as f64 / total_achievements as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    let (total_xp, profile_level) = recompute_profile_xp(conn)?;

    let rare_unlocked_count: i64 = conn.query_row(
        "SELECT COUNT(u.id)
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         WHERE a.rarity_tier IN ('diamond', 'legendary', 'inko')",
        [],
        |row| row.get(0),
    )?;

    let official_unlocked_count: i64 = conn.query_row(
        "SELECT COUNT(u.id)
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         WHERE a.source = 'official_steam'",
        [],
        |row| row.get(0),
    )?;

    let local_unlocked_count: i64 = conn.query_row(
        "SELECT COUNT(u.id)
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         WHERE a.source IN ('local_plugin', 'custom')",
        [],
        |row| row.get(0),
    )?;

    let mut perf_stmt = conn.prepare(
        "SELECT g.id
         FROM games g
         INNER JOIN achievements a ON a.game_id = g.id AND a.external_key != ?1
         LEFT JOIN achievement_unlocks u ON u.achievement_id = a.id
         GROUP BY g.id
         HAVING COUNT(a.id) > 0 AND COUNT(a.id) = COUNT(u.id)
         ORDER BY MAX(u.unlocked_at) DESC",
    )?;
    let perfect_game_ids: Vec<String> = perf_stmt
        .query_map(params![INKO_PERFECT_EXTERNAL_KEY], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    drop(perf_stmt);

    let mut perfect_games = Vec::with_capacity(perfect_game_ids.len());
    for gid in perfect_game_ids {
        perfect_games.push(get_game_achievement_summary(conn, &gid)?);
    }

    let mut showcased_stmt = conn.prepare(
        "SELECT
            a.id, a.game_id, g.title, g.platform, a.external_key, a.source,
            a.name, a.description, a.icon_unlocked_path, a.icon_locked_path,
            a.global_unlock_percent, a.rarity_tier, a.xp_value, a.is_hidden, a.max_progress,
            u.current_progress, 1, u.unlocked_at, u.screenshot_path, u.is_showcased
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         INNER JOIN games g ON g.id = a.game_id
         WHERE u.is_showcased = 1
         ORDER BY u.unlocked_at DESC
         LIMIT 12",
    )?;
    let showcased: Vec<AchievementRecord> = showcased_stmt
        .query_map([], map_achievement_row)?
        .collect::<Result<Vec<_>, _>>()?;
    drop(showcased_stmt);

    let mut recent_stmt = conn.prepare(
        "SELECT
            a.id, a.game_id, g.title, g.platform, a.external_key, a.source,
            a.name, a.description, a.icon_unlocked_path, a.icon_locked_path,
            a.global_unlock_percent, a.rarity_tier, a.xp_value, a.is_hidden, a.max_progress,
            u.current_progress, 1, u.unlocked_at, u.screenshot_path, u.is_showcased
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         INNER JOIN games g ON g.id = a.game_id
         ORDER BY u.unlocked_at DESC
         LIMIT 50",
    )?;
    let recent_unlocks: Vec<AchievementRecord> = recent_stmt
        .query_map([], map_achievement_row)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(AchievementOverview {
        total_achievements,
        unlocked_achievements,
        completion_percent,
        total_xp,
        profile_level,
        perfect_games_count: perfect_games.len() as i64,
        rare_unlocked_count,
        official_unlocked_count,
        local_unlocked_count,
        perfect_games,
        showcased,
        recent_unlocks,
    })
}

fn map_achievement_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AchievementRecord> {
    Ok(AchievementRecord {
        id: row.get(0)?,
        game_id: row.get(1)?,
        game_title: row.get(2)?,
        game_platform: row.get(3)?,
        external_key: row.get(4)?,
        source: row.get(5)?,
        name: row.get(6)?,
        description: row.get(7)?,
        icon_unlocked_path: row.get(8)?,
        icon_locked_path: row.get(9)?,
        global_unlock_percent: row.get(10)?,
        rarity_tier: row.get(11)?,
        xp_value: row.get(12)?,
        is_hidden: row.get::<_, i64>(13)? != 0,
        max_progress: row.get(14)?,
        current_progress: row.get(15)?,
        unlocked: row.get::<_, i64>(16)? != 0,
        unlocked_at: row.get(17)?,
        screenshot_path: row.get(18)?,
        is_showcased: row.get::<_, i64>(19)? != 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::insert_game;
    use crate::db::queries::profile::get_profile;
    use crate::db::Database;
    use crate::models::game::NewGameInput;

    fn sample_game(db: &Database, title: &str, platform: &str) -> String {
        db.with_conn(|conn| {
            let g = insert_game(
                conn,
                &NewGameInput {
                    title: title.to_string(),
                    platform: platform.to_string(),
                    platform_app_id: None,
                    executable_path: None,
                    install_dir: None,
                    launch_args: None,
                    emulator_profile_id: None,
                    rom_path: None,
                    launch_uri: None,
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
            )?;
            Ok(g.id)
        })
        .expect("insert sample game")
    }

    #[test]
    fn deduplicates_unlocks_awards_inko_perfect_and_protects_steam_integrity() {
        let db = Database::open_in_memory().expect("db");
        let gid = sample_game(&db, "Celeste", "local");

        let (a1, _) = db
            .with_conn(|conn| {
                create_local_achievement(
                    conn,
                    &CreateLocalAchievementInput {
                        game_id: gid.clone(),
                        external_key: Some("strawberries_10".to_string()),
                        name: "Strawberry Collector".to_string(),
                        description: Some("Collect 10 strawberries".to_string()),
                        is_hidden: Some(false),
                        max_progress: Some(10),
                        unlock_now: Some(false),
                    },
                    None,
                )
            })
            .expect("create a1");

        assert!(!a1.unlocked);
        assert_eq!(a1.rarity_tier, "unknown");

        // Partial progress stays locked
        let (mid, evs) = db
            .with_conn(|conn| update_local_achievement_progress(conn, &a1.id, 4, None, None))
            .expect("partial progress");
        assert!(!mid.unlocked);
        assert_eq!(mid.current_progress, 4);
        assert!(evs.is_empty());

        // Reaching max_progress unlocks AND awards INKO 100% Perfect Mastery (+500 XP)
        let (done, evs) = db
            .with_conn(|conn| update_local_achievement_progress(conn, &a1.id, 10, None, None))
            .expect("unlock");
        assert!(done.unlocked);
        assert_eq!(evs.len(), 2);
        assert!(evs.iter().any(|e| e.is_inko_perfect && e.xp_value == 500));

        // Duplicate unlock attempt produces zero new events
        let dup = db
            .with_conn(|conn| record_unlock(conn, &a1.id, None, None))
            .expect("dup");
        assert!(dup.is_none());

        // Profile XP & Level synced
        let profile = db.with_conn(get_profile).expect("profile");
        assert_eq!(profile.xp, 500);
        assert_eq!(profile.level, 2);

        // Toggle showcase works
        let pinned = db
            .with_conn(|conn| toggle_showcase(conn, &a1.id))
            .expect("pin");
        assert!(pinned);

        // Official Steam achievement cannot be manually altered
        let steam_id = db
            .with_conn(|conn| {
                upsert_achievement_definition(
                    conn,
                    &UpsertAchievementDef {
                        game_id: gid.clone(),
                        external_key: "STEAM_ACH_01".to_string(),
                        source: "official_steam".to_string(),
                        name: "Official Boss".to_string(),
                        description: "Defeat boss".to_string(),
                        icon_unlocked_path: None,
                        icon_locked_path: None,
                        global_unlock_percent: Some(4.2),
                        is_hidden: false,
                        max_progress: 1,
                    },
                )
            })
            .expect("steam def");

        let err = db
            .with_conn(|conn| {
                update_local_achievement_progress(conn, &steam_id, 1, Some(true), None)
            })
            .expect_err("must reject manual unlock of official_steam");
        assert_eq!(err.code(), "VALIDATION_ERROR");

        let overview = db.with_conn(get_achievement_overview).expect("overview");
        assert_eq!(overview.showcased.len(), 1);
        assert_eq!(overview.local_unlocked_count, 2);
        assert_eq!(overview.official_unlocked_count, 0);
    }
}
