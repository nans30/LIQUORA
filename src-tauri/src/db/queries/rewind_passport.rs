use std::collections::{BTreeSet, HashMap};

use chrono::{Datelike, NaiveDate, Utc};
use rusqlite::{params, Connection};

use crate::db::queries::achievements::{get_achievement_overview, list_achievements};
use crate::db::queries::games::list_games;
use crate::db::queries::profile::get_profile;
use crate::db::queries::statistics::{
    compute_gaming_streaks, month_full_name, month_short_name, query_favorite_genres,
    streaks_from_dates,
};
use crate::error::AppResult;
use crate::models::achievement::{AchievementQueryInput, AchievementRecord};
use crate::models::game::LibraryQueryInput;
use crate::models::stats::{
    AnnualRewindReport, GenreStatItem, PassportOverview, RewindMonthPoint, RewindTopGame,
};
use crate::services::achievements::rarity::INKO_PERFECT_EXTERNAL_KEY;

pub fn get_annual_rewind(
    conn: &Connection,
    year_opt: Option<i32>,
) -> AppResult<AnnualRewindReport> {
    let today = Utc::now().date_naive();
    let available_years = collect_available_years(conn, today.year())?;
    let year = year_opt.unwrap_or_else(|| {
        available_years
            .first()
            .copied()
            .unwrap_or_else(|| today.year())
    });
    let year_prefix = format!("{year:04}");

    let (total_playtime_seconds, total_sessions, unique_games_played): (i64, i64, i64) = conn
        .query_row(
            "SELECT
                COALESCE(SUM(duration_seconds), 0),
                COUNT(*),
                COUNT(DISTINCT game_id)
             FROM play_sessions
             WHERE substr(started_at, 1, 4) = ?1 AND duration_seconds > 0",
            params![year_prefix],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;

    let new_games_added: i64 = conn.query_row(
        "SELECT COUNT(*) FROM games WHERE substr(added_at, 1, 4) = ?1 AND is_hidden = 0",
        params![year_prefix],
        |row| row.get(0),
    )?;

    let (achievements_unlocked, xp_earned): (i64, i64) = conn.query_row(
        "SELECT
            SUM(CASE WHEN a.external_key != ?2 THEN 1 ELSE 0 END),
            COALESCE(SUM(a.xp_value), 0)
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         WHERE substr(u.unlocked_at, 1, 4) = ?1",
        params![year_prefix, INKO_PERFECT_EXTERNAL_KEY],
        |row| {
            Ok((
                row.get::<_, Option<i64>>(0)?.unwrap_or(0),
                row.get::<_, i64>(1)?,
            ))
        },
    )?;

    let perfect_games_earned: i64 = conn.query_row(
        "SELECT COUNT(u.id)
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         WHERE substr(u.unlocked_at, 1, 4) = ?1 AND a.external_key = ?2",
        params![year_prefix, INKO_PERFECT_EXTERNAL_KEY],
        |row| row.get(0),
    )?;

    // Active days & longest streak inside this year
    let mut day_stmt = conn.prepare(
        "SELECT DISTINCT substr(started_at, 1, 10)
         FROM play_sessions
         WHERE substr(started_at, 1, 4) = ?1 AND duration_seconds > 0",
    )?;
    let year_dates: BTreeSet<NaiveDate> = day_stmt
        .query_map(params![year_prefix], |row| row.get::<_, String>(0))?
        .filter_map(|r| r.ok())
        .filter_map(|s| NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok())
        .collect();
    drop(day_stmt);

    let active_days_count = year_dates.len() as i64;
    let (_, longest_streak_days) = streaks_from_dates(&year_dates, today);

    let longest_row: Result<(i64, String), rusqlite::Error> = conn.query_row(
        "SELECT s.duration_seconds, g.title
         FROM play_sessions s
         INNER JOIN games g ON g.id = s.game_id
         WHERE substr(s.started_at, 1, 4) = ?1 AND s.duration_seconds > 0
         ORDER BY s.duration_seconds DESC
         LIMIT 1",
        params![year_prefix],
        |row| Ok((row.get(0)?, row.get(1)?)),
    );
    let (longest_session_seconds, longest_session_game_title) = match longest_row {
        Ok((secs, title)) => (secs, Some(title)),
        Err(_) => (0, None),
    };

    // 12-month breakdown
    let mut month_map: HashMap<u32, (i64, i64)> = HashMap::new();
    let mut month_stmt = conn.prepare(
        "SELECT substr(started_at, 6, 2), COALESCE(SUM(duration_seconds), 0), COUNT(*)
         FROM play_sessions
         WHERE substr(started_at, 1, 4) = ?1 AND duration_seconds > 0
         GROUP BY substr(started_at, 6, 2)",
    )?;
    let m_rows = month_stmt.query_map(params![year_prefix], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
        ))
    })?;
    for row in m_rows {
        let (m_str, secs, cnt) = row?;
        if let Ok(m) = m_str.parse::<u32>() {
            month_map.insert(m, (secs, cnt));
        }
    }
    drop(month_stmt);

    let mut monthly_breakdown = Vec::with_capacity(12);
    let mut busiest_month_label: Option<String> = None;
    let mut busiest_month_seconds = 0i64;
    for m in 1..=12u32 {
        let (secs, cnt) = month_map.get(&m).copied().unwrap_or((0, 0));
        if secs > busiest_month_seconds {
            busiest_month_seconds = secs;
            busiest_month_label = Some(month_full_name(m).to_string());
        }
        monthly_breakdown.push(RewindMonthPoint {
            month: m,
            label: month_short_name(m).to_string(),
            playtime_seconds: secs,
            sessions_count: cnt,
        });
    }

    // Top 5 games of the year
    let mut top_stmt = conn.prepare(
        "SELECT
            g.id,
            g.title,
            g.platform,
            (
                SELECT COALESCE(m.file_path, m.remote_url)
                FROM game_media m
                WHERE m.game_id = g.id AND m.kind = 'cover'
                ORDER BY m.is_primary DESC, m.created_at DESC
                LIMIT 1
            ) AS cover_path,
            (
                SELECT COALESCE(m.file_path, m.remote_url)
                FROM game_media m
                WHERE m.game_id = g.id AND m.kind = 'banner'
                ORDER BY m.is_primary DESC, m.created_at DESC
                LIMIT 1
            ) AS banner_path,
            COALESCE(SUM(s.duration_seconds), 0) AS secs,
            COUNT(s.id) AS cnt,
            g.genres_json
         FROM play_sessions s
         INNER JOIN games g ON g.id = s.game_id
         WHERE substr(s.started_at, 1, 4) = ?1 AND s.duration_seconds > 0
         GROUP BY g.id
         ORDER BY secs DESC, cnt DESC",
    )?;

    let mut top_games: Vec<RewindTopGame> = Vec::new();
    let mut genre_map: HashMap<String, (String, i64, i64)> = HashMap::new();
    let mut total_genre_secs = 0i64;

    let top_rows = top_stmt.query_map(params![year_prefix], |row| {
        Ok((
            RewindTopGame {
                game_id: row.get(0)?,
                title: row.get(1)?,
                platform: row.get(2)?,
                cover_path: row.get(3)?,
                banner_path: row.get(4)?,
                playtime_seconds: row.get(5)?,
                sessions_count: row.get(6)?,
            },
            row.get::<_, String>(7)?,
        ))
    })?;

    for row in top_rows {
        let (game, genres_json) = row?;
        let parsed: Vec<String> = serde_json::from_str(&genres_json).unwrap_or_default();
        for g_raw in parsed {
            let trimmed = g_raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = trimmed.to_lowercase();
            let entry = genre_map
                .entry(key)
                .or_insert_with(|| (trimmed.to_string(), 0, 0));
            entry.1 += 1;
            entry.2 += game.playtime_seconds;
            total_genre_secs += game.playtime_seconds;
        }
        if top_games.len() < 5 {
            top_games.push(game);
        }
    }
    drop(top_stmt);

    let mut top_genres: Vec<GenreStatItem> = genre_map
        .into_values()
        .map(|(genre, game_count, playtime_seconds)| {
            let share_percent = if total_genre_secs > 0 {
                ((playtime_seconds as f64 / total_genre_secs as f64) * 1000.0).round() / 10.0
            } else {
                0.0
            };
            GenreStatItem {
                genre,
                game_count,
                playtime_seconds,
                share_percent,
            }
        })
        .collect();
    top_genres.sort_by(|a, b| {
        b.playtime_seconds
            .cmp(&a.playtime_seconds)
            .then_with(|| b.game_count.cmp(&a.game_count))
    });
    top_genres.truncate(5);

    let top_game = top_games.first().cloned();
    let rarest_trophy = query_rarest_trophy_in_year(conn, &year_prefix)?;

    let (gamer_archetype, archetype_summary) = derive_gamer_archetype(
        total_playtime_seconds,
        unique_games_played,
        achievements_unlocked,
        perfect_games_earned,
        longest_session_seconds,
        top_game.as_ref(),
    );

    Ok(AnnualRewindReport {
        year,
        available_years,
        total_playtime_seconds,
        total_sessions,
        unique_games_played,
        new_games_added,
        achievements_unlocked,
        xp_earned,
        perfect_games_earned,
        active_days_count,
        longest_streak_days,
        longest_session_seconds,
        longest_session_game_title,
        busiest_month_label,
        busiest_month_seconds,
        top_game,
        top_games,
        top_genres,
        rarest_trophy,
        monthly_breakdown,
        gamer_archetype,
        archetype_summary,
    })
}

pub fn get_passport_overview(conn: &Connection) -> AppResult<PassportOverview> {
    let today = Utc::now().date_naive();
    let ach_overview = get_achievement_overview(conn)?;
    let profile = get_profile(conn)?;

    let (total_games, total_playtime_seconds): (i64, i64) = conn.query_row(
        "SELECT
            SUM(CASE WHEN is_hidden = 0 THEN 1 ELSE 0 END),
            COALESCE(SUM(local_playtime_seconds + platform_playtime_seconds), 0)
         FROM games",
        [],
        |row| {
            Ok((
                row.get::<_, Option<i64>>(0)?.unwrap_or(0),
                row.get::<_, i64>(1)?,
            ))
        },
    )?;

    let (current_streak_days, best_streak_days) = compute_gaming_streaks(conn, today)?;
    let favorite_genre = query_favorite_genres(conn, 1)?
        .into_iter()
        .next()
        .map(|g| g.genre);

    let all_unlocked = list_achievements(
        conn,
        &AchievementQueryInput {
            status: Some("unlocked".to_string()),
            limit: Some(500),
            ..Default::default()
        },
    )?;

    let mut rare_trophies: Vec<AchievementRecord> = all_unlocked
        .into_iter()
        .filter(|a| matches!(a.rarity_tier.as_str(), "inko" | "legendary" | "diamond"))
        .collect();
    rare_trophies.sort_by(|a, b| {
        rarity_rank(&a.rarity_tier)
            .cmp(&rarity_rank(&b.rarity_tier))
            .then_with(|| b.xp_value.cmp(&a.xp_value))
    });
    rare_trophies.truncate(12);

    let favorite_games = list_games(
        conn,
        &LibraryQueryInput {
            favorites_only: Some(true),
            sort_by: Some("playtime".to_string()),
            sort_dir: Some("desc".to_string()),
            ..Default::default()
        },
    )?;

    Ok(PassportOverview {
        xp_into_current_level: profile.xp.max(0) % 500,
        xp_for_next_level: 500,
        profile,
        total_games,
        total_playtime_seconds,
        unlocked_achievements: ach_overview.unlocked_achievements,
        total_achievements: ach_overview.total_achievements,
        completion_rate_percent: ach_overview.completion_percent,
        perfect_games_count: ach_overview.perfect_games_count,
        current_streak_days,
        best_streak_days,
        favorite_genre,
        showcased_trophies: ach_overview.showcased,
        rare_trophies,
        favorite_games,
    })
}

fn collect_available_years(conn: &Connection, current_year: i32) -> AppResult<Vec<i32>> {
    let mut set = BTreeSet::new();
    set.insert(current_year);

    for sql in [
        "SELECT DISTINCT substr(started_at, 1, 4) FROM play_sessions WHERE duration_seconds > 0",
        "SELECT DISTINCT substr(unlocked_at, 1, 4) FROM achievement_unlocks",
        "SELECT DISTINCT substr(added_at, 1, 4) FROM games",
    ] {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        for row in rows.flatten() {
            if let Ok(yr) = row.parse::<i32>() {
                if (2000..=2100).contains(&yr) {
                    set.insert(yr);
                }
            }
        }
    }

    Ok(set.into_iter().rev().collect())
}

fn query_rarest_trophy_in_year(
    conn: &Connection,
    year_prefix: &str,
) -> AppResult<Option<AchievementRecord>> {
    let mut stmt = conn.prepare(
        "SELECT
            a.id, a.game_id, g.title, g.platform, a.external_key, a.source,
            a.name, a.description, a.icon_unlocked_path, a.icon_locked_path,
            a.global_unlock_percent, a.rarity_tier, a.xp_value, a.is_hidden, a.max_progress,
            u.current_progress, 1, u.unlocked_at, u.screenshot_path, u.is_showcased
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         INNER JOIN games g ON g.id = a.game_id
         WHERE substr(u.unlocked_at, 1, 4) = ?1
         ORDER BY
            CASE a.rarity_tier
                WHEN 'inko' THEN 0
                WHEN 'legendary' THEN 1
                WHEN 'diamond' THEN 2
                WHEN 'gold' THEN 3
                WHEN 'silver' THEN 4
                WHEN 'bronze' THEN 5
                ELSE 6
            END ASC,
            COALESCE(a.global_unlock_percent, 100.0) ASC,
            a.xp_value DESC,
            u.unlocked_at DESC
         LIMIT 1",
    )?;
    let res = stmt.query_row(params![year_prefix], |row| {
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
    });

    match res {
        Ok(rec) => Ok(Some(rec)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(err) => Err(err.into()),
    }
}

fn rarity_rank(tier: &str) -> u8 {
    match tier {
        "inko" => 0,
        "legendary" => 1,
        "diamond" => 2,
        "gold" => 3,
        "silver" => 4,
        "bronze" => 5,
        _ => 6,
    }
}

fn derive_gamer_archetype(
    total_playtime_seconds: i64,
    unique_games_played: i64,
    achievements_unlocked: i64,
    perfect_games_earned: i64,
    longest_session_seconds: i64,
    top_game: Option<&RewindTopGame>,
) -> (String, String) {
    if total_playtime_seconds == 0 && achievements_unlocked == 0 {
        return (
            "Fresh Flow".to_string(),
            "No local play sessions or trophies recorded for this year yet.".to_string(),
        );
    }
    if perfect_games_earned > 0 || achievements_unlocked >= 25 {
        return (
            "INKO Completionist".to_string(),
            "Driven by mastery, chasing rare trophies and 100% completion across your library."
                .to_string(),
        );
    }
    if let Some(top) = top_game {
        if total_playtime_seconds > 0
            && (top.playtime_seconds as f64 / total_playtime_seconds as f64) >= 0.6
        {
            return (
                "Deep Diver".to_string(),
                format!(
                    "Committed deeply to {}, accounting for over 60% of your yearly playtime.",
                    top.title
                ),
            );
        }
    }
    if longest_session_seconds >= 10_800 {
        return (
            "Marathon Runner".to_string(),
            "Built for long uninterrupted sessions when a world pulls you in.".to_string(),
        );
    }
    if unique_games_played >= 8 {
        return (
            "Vault Explorer".to_string(),
            "Sampled a wide spectrum of worlds and genres throughout the year.".to_string(),
        );
    }
    (
        "Steady Flow".to_string(),
        "Consistent, balanced play across your personal library.".to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::achievements::{
        create_local_achievement, toggle_showcase, upsert_achievement_definition,
        UpsertAchievementDef,
    };
    use crate::db::queries::games::{insert_game, toggle_game_favorite};
    use crate::db::queries::sessions::{finish_session, start_session};
    use crate::db::Database;
    use crate::models::achievement::CreateLocalAchievementInput;
    use crate::models::game::NewGameInput;

    #[test]
    fn builds_annual_rewind_and_passport_overview_from_real_sqlite_data() {
        let db = Database::open_in_memory().expect("db");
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
                        launch_uri: None,
                        game_size_bytes: None,
                        description: None,
                        developer: None,
                        publisher: None,
                        release_date: None,
                        release_year: None,
                        genres: Some(vec!["Metroidvania".to_string()]),
                        game_version: None,
                        save_game_dir: None,
                        cover_path: None,
                        banner_path: None,
                        logo_path: None,
                    },
                )
            })
            .expect("insert");

        db.with_conn(|conn| toggle_game_favorite(conn, &game.id))
            .expect("fav");

        let sid = db
            .with_conn(|conn| start_session(conn, &game.id, "liquora", "hk.exe", 500))
            .expect("start");
        db.with_conn(|conn| finish_session(conn, &sid, 7200, false, Some(0)))
            .expect("finish");

        // Create & unlock a local trophy (awards INKO 100% automatically too!)
        let (ach, _) = db
            .with_conn(|conn| {
                create_local_achievement(
                    conn,
                    &CreateLocalAchievementInput {
                        game_id: game.id.clone(),
                        external_key: Some("steel_soul".to_string()),
                        name: "Steel Soul".to_string(),
                        description: Some("Complete Steel Soul mode".to_string()),
                        is_hidden: Some(false),
                        max_progress: Some(1),
                        unlock_now: Some(true),
                    },
                    None,
                )
            })
            .expect("create ach");

        db.with_conn(|conn| toggle_showcase(conn, &ach.id))
            .expect("pin");

        // Also add a locked official definition to verify passport totals
        db.with_conn(|conn| {
            upsert_achievement_definition(
                conn,
                &UpsertAchievementDef {
                    game_id: game.id.clone(),
                    external_key: "pantheon_5".to_string(),
                    source: "official_steam".to_string(),
                    name: "Embrace the Void".to_string(),
                    description: "Ascend the Pantheon of Hallownest".to_string(),
                    icon_unlocked_path: None,
                    icon_locked_path: None,
                    global_unlock_percent: Some(0.8),
                    is_hidden: false,
                    max_progress: 1,
                },
            )
        })
        .expect("official def");

        let rewind = db
            .with_conn(|conn| get_annual_rewind(conn, None))
            .expect("rewind");
        assert_eq!(rewind.total_playtime_seconds, 7200);
        assert_eq!(rewind.unique_games_played, 1);
        assert_eq!(rewind.perfect_games_earned, 1);
        assert_eq!(rewind.gamer_archetype, "INKO Completionist");
        assert_eq!(rewind.monthly_breakdown.len(), 12);
        assert!(rewind.rarest_trophy.is_some());
        assert_eq!(
            rewind.top_game.as_ref().map(|g| g.title.as_str()),
            Some("Hollow Knight")
        );

        let passport = db.with_conn(get_passport_overview).expect("passport");
        assert_eq!(passport.total_games, 1);
        assert_eq!(passport.total_playtime_seconds, 7200);
        assert_eq!(passport.favorite_games.len(), 1);
        assert_eq!(passport.showcased_trophies.len(), 1);
        assert_eq!(passport.rare_trophies.len(), 1); // INKO trophy is rare!
        assert_eq!(passport.favorite_genre.as_deref(), Some("Metroidvania"));
        assert_eq!(passport.profile.level, 2);
    }
}
