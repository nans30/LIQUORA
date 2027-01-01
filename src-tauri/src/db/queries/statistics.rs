use std::collections::{BTreeSet, HashMap};

use chrono::{Datelike, Duration, NaiveDate, Utc};
use rusqlite::{params, Connection};

use crate::error::AppResult;
use crate::models::stats::{
    GamingStatisticsOverview, GenreStatItem, HeatmapDayCell, MonthlyGamingReport,
    MostPlayedGameItem,
};
use crate::services::achievements::rarity::INKO_PERFECT_EXTERNAL_KEY;

pub fn get_gaming_statistics_overview(conn: &Connection) -> AppResult<GamingStatisticsOverview> {
    let today = Utc::now().date_naive();

    let (total_games, installed_games, local_playtime_seconds, platform_playtime_seconds): (
        i64,
        i64,
        i64,
        i64,
    ) = conn.query_row(
        "SELECT
            SUM(CASE WHEN is_hidden = 0 THEN 1 ELSE 0 END),
            SUM(CASE WHEN is_hidden = 0 AND status = 'installed' THEN 1 ELSE 0 END),
            COALESCE(SUM(local_playtime_seconds), 0),
            COALESCE(SUM(platform_playtime_seconds), 0)
         FROM games",
        [],
        |row| {
            Ok((
                row.get::<_, Option<i64>>(0)?.unwrap_or(0),
                row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                row.get(2)?,
                row.get(3)?,
            ))
        },
    )?;

    let (total_achievements, unlocked_achievements): (i64, i64) = conn.query_row(
        "SELECT COUNT(a.id), COUNT(u.id)
         FROM achievements a
         LEFT JOIN achievement_unlocks u ON u.achievement_id = a.id
         WHERE a.external_key != ?1",
        params![INKO_PERFECT_EXTERNAL_KEY],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let completion_rate_percent = if total_achievements > 0 {
        ((unlocked_achievements as f64 / total_achievements as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    let perfect_games_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM (
            SELECT a.game_id
            FROM achievements a
            LEFT JOIN achievement_unlocks u ON u.achievement_id = a.id
            WHERE a.external_key != ?1
            GROUP BY a.game_id
            HAVING COUNT(a.id) > 0 AND COUNT(a.id) = COUNT(u.id)
        )",
        params![INKO_PERFECT_EXTERNAL_KEY],
        |row| row.get(0),
    )?;

    let longest_row: Result<(i64, String, String, String), rusqlite::Error> = conn.query_row(
        "SELECT s.duration_seconds, s.game_id, g.title, s.started_at
         FROM play_sessions s
         INNER JOIN games g ON g.id = s.game_id
         WHERE s.duration_seconds > 0
         ORDER BY s.duration_seconds DESC, s.started_at DESC
         LIMIT 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    );

    let (
        longest_session_seconds,
        longest_session_game_id,
        longest_session_game_title,
        longest_session_date,
    ) = match longest_row {
        Ok((secs, gid, title, started)) => (secs, Some(gid), Some(title), Some(started)),
        Err(_) => (0, None, None, None),
    };

    let (current_streak_days, best_streak_days) = compute_gaming_streaks(conn, today)?;
    let heatmap_days = build_activity_heatmap(conn, today, 364)?;
    let active_days_last_year = heatmap_days.iter().filter(|d| d.seconds > 0).count() as i64;
    let most_played_games = query_most_played_games(conn, 10)?;
    let favorite_genres = query_favorite_genres(conn, 8)?;
    let monthly_report = build_monthly_gaming_report(conn, today)?;

    Ok(GamingStatisticsOverview {
        total_games,
        installed_games,
        total_playtime_seconds: local_playtime_seconds + platform_playtime_seconds,
        local_playtime_seconds,
        platform_playtime_seconds,
        total_achievements,
        unlocked_achievements,
        completion_rate_percent,
        perfect_games_count,
        longest_session_seconds,
        longest_session_game_id,
        longest_session_game_title,
        longest_session_date,
        current_streak_days,
        best_streak_days,
        active_days_last_year,
        heatmap_days,
        most_played_games,
        favorite_genres,
        monthly_report,
    })
}

pub fn compute_gaming_streaks(conn: &Connection, today: NaiveDate) -> AppResult<(i64, i64)> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT substr(started_at, 1, 10) AS day
         FROM play_sessions
         WHERE duration_seconds > 0
         ORDER BY day ASC",
    )?;
    let days: BTreeSet<NaiveDate> = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .filter_map(|r| r.ok())
        .filter_map(|s| NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok())
        .collect();

    Ok(streaks_from_dates(&days, today))
}

pub fn streaks_from_dates(days: &BTreeSet<NaiveDate>, today: NaiveDate) -> (i64, i64) {
    if days.is_empty() {
        return (0, 0);
    }

    // Best streak across all recorded dates
    let mut best = 0i64;
    let mut run = 0i64;
    let mut prev: Option<NaiveDate> = None;
    for &d in days {
        if let Some(p) = prev {
            if (d - p).num_days() == 1 {
                run += 1;
            } else {
                run = 1;
            }
        } else {
            run = 1;
        }
        if run > best {
            best = run;
        }
        prev = Some(d);
    }

    // Current streak anchored at today or yesterday
    let mut current = 0i64;
    let anchor = if days.contains(&today) {
        Some(today)
    } else if days.contains(&(today - Duration::days(1))) {
        Some(today - Duration::days(1))
    } else {
        None
    };

    if let Some(mut cursor) = anchor {
        while days.contains(&cursor) {
            current += 1;
            cursor -= Duration::days(1);
        }
    }

    (current, best)
}

pub fn build_activity_heatmap(
    conn: &Connection,
    today: NaiveDate,
    total_days: i64,
) -> AppResult<Vec<HeatmapDayCell>> {
    let start = today - Duration::days(total_days - 1);
    let start_iso = start.format("%Y-%m-%d").to_string();

    let mut map: HashMap<String, (i64, i64)> = HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT substr(started_at, 1, 10) AS day, COALESCE(SUM(duration_seconds), 0), COUNT(*)
         FROM play_sessions
         WHERE substr(started_at, 1, 10) >= ?1 AND duration_seconds > 0
         GROUP BY day",
    )?;
    let rows = stmt.query_map(params![start_iso], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
        ))
    })?;
    for row in rows {
        let (day, secs, cnt) = row?;
        map.insert(day, (secs, cnt));
    }

    let max_secs = map.values().map(|(s, _)| *s).max().unwrap_or(0);
    let mut cells = Vec::with_capacity(total_days as usize);

    for offset in 0..total_days {
        let d = start + Duration::days(offset);
        let key = d.format("%Y-%m-%d").to_string();
        let (seconds, sessions_count) = map.get(&key).copied().unwrap_or((0, 0));
        let level = compute_heatmap_level(seconds, max_secs);
        cells.push(HeatmapDayCell {
            date: key,
            seconds,
            sessions_count,
            level,
        });
    }

    Ok(cells)
}

fn compute_heatmap_level(seconds: i64, max_seconds: i64) -> u8 {
    if seconds <= 0 || max_seconds <= 0 {
        return 0;
    }
    let ratio = seconds as f64 / max_seconds as f64;
    if ratio >= 0.75 {
        4
    } else if ratio >= 0.50 {
        3
    } else if ratio >= 0.25 {
        2
    } else {
        1
    }
}

pub fn query_most_played_games(
    conn: &Connection,
    limit: i64,
) -> AppResult<Vec<MostPlayedGameItem>> {
    let mut stmt = conn.prepare(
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
            g.local_playtime_seconds,
            g.platform_playtime_seconds,
            (g.local_playtime_seconds + g.platform_playtime_seconds) AS total_seconds,
            (SELECT COUNT(*) FROM play_sessions s WHERE s.game_id = g.id) AS sessions_count,
            g.last_played_at
         FROM games g
         WHERE (g.local_playtime_seconds + g.platform_playtime_seconds) > 0
         ORDER BY total_seconds DESC, g.sort_title COLLATE NOCASE ASC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |row| {
        Ok(MostPlayedGameItem {
            game_id: row.get(0)?,
            title: row.get(1)?,
            platform: row.get(2)?,
            cover_path: row.get(3)?,
            local_playtime_seconds: row.get(4)?,
            platform_playtime_seconds: row.get(5)?,
            total_playtime_seconds: row.get(6)?,
            sessions_count: row.get(7)?,
            last_played_at: row.get(8)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn query_favorite_genres(conn: &Connection, limit: usize) -> AppResult<Vec<GenreStatItem>> {
    let mut stmt = conn.prepare(
        "SELECT genres_json, (local_playtime_seconds + platform_playtime_seconds)
         FROM games
         WHERE is_hidden = 0",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;

    let mut counts: HashMap<String, (String, i64, i64)> = HashMap::new();
    let mut total_playtime_weight = 0i64;
    let mut total_count_weight = 0i64;

    for row in rows {
        let (genres_json, playtime) = row?;
        let parsed: Vec<String> = serde_json::from_str(&genres_json).unwrap_or_default();
        for raw_genre in parsed {
            let trimmed = raw_genre.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = trimmed.to_lowercase();
            let entry = counts
                .entry(key)
                .or_insert_with(|| (trimmed.to_string(), 0, 0));
            entry.1 += 1;
            entry.2 += playtime.max(0);
            total_count_weight += 1;
            total_playtime_weight += playtime.max(0);
        }
    }

    let mut items: Vec<GenreStatItem> = counts
        .into_values()
        .map(|(genre, game_count, playtime_seconds)| {
            let share_percent = if total_playtime_weight > 0 {
                ((playtime_seconds as f64 / total_playtime_weight as f64) * 1000.0).round() / 10.0
            } else if total_count_weight > 0 {
                ((game_count as f64 / total_count_weight as f64) * 1000.0).round() / 10.0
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

    items.sort_by(|a, b| {
        b.playtime_seconds
            .cmp(&a.playtime_seconds)
            .then_with(|| b.game_count.cmp(&a.game_count))
            .then_with(|| a.genre.to_lowercase().cmp(&b.genre.to_lowercase()))
    });
    items.truncate(limit);
    Ok(items)
}

pub fn build_monthly_gaming_report(
    conn: &Connection,
    today: NaiveDate,
) -> AppResult<MonthlyGamingReport> {
    let year = today.year();
    let month = today.month();
    let month_key = format!("{year:04}-{month:02}");
    let month_label = format!("{} {year}", month_full_name(month));

    let (prev_year, prev_month) = if month == 1 {
        (year - 1, 12)
    } else {
        (year, month - 1)
    };
    let prev_month_key = format!("{prev_year:04}-{prev_month:02}");

    let (playtime_seconds, sessions_count, unique_games_played, active_days): (
        i64,
        i64,
        i64,
        i64,
    ) = conn.query_row(
        "SELECT
            COALESCE(SUM(duration_seconds), 0),
            COUNT(*),
            COUNT(DISTINCT game_id),
            COUNT(DISTINCT substr(started_at, 1, 10))
         FROM play_sessions
         WHERE substr(started_at, 1, 7) = ?1 AND duration_seconds > 0",
        params![month_key],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?;

    let previous_month_seconds: i64 = conn.query_row(
        "SELECT COALESCE(SUM(duration_seconds), 0)
         FROM play_sessions
         WHERE substr(started_at, 1, 7) = ?1 AND duration_seconds > 0",
        params![prev_month_key],
        |row| row.get(0),
    )?;

    let delta_percent = if previous_month_seconds > 0 {
        let diff = playtime_seconds - previous_month_seconds;
        Some(((diff as f64 / previous_month_seconds as f64) * 1000.0).round() / 10.0)
    } else {
        None
    };

    let achievements_unlocked: i64 = conn.query_row(
        "SELECT COUNT(u.id)
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         WHERE substr(u.unlocked_at, 1, 7) = ?1 AND a.external_key != ?2",
        params![month_key, INKO_PERFECT_EXTERNAL_KEY],
        |row| row.get(0),
    )?;

    let top_game_row: Result<(String, String, i64), rusqlite::Error> = conn.query_row(
        "SELECT g.id, g.title, COALESCE(SUM(s.duration_seconds), 0) AS secs
         FROM play_sessions s
         INNER JOIN games g ON g.id = s.game_id
         WHERE substr(s.started_at, 1, 7) = ?1 AND s.duration_seconds > 0
         GROUP BY g.id
         ORDER BY secs DESC
         LIMIT 1",
        params![month_key],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    );
    let (top_game_id, top_game_title, top_game_seconds) = match top_game_row {
        Ok((id, title, secs)) => (Some(id), Some(title), secs),
        Err(_) => (None, None, 0),
    };

    let busiest_day_row: Result<(String, i64), rusqlite::Error> = conn.query_row(
        "SELECT substr(started_at, 1, 10) AS day, COALESCE(SUM(duration_seconds), 0) AS secs
         FROM play_sessions
         WHERE substr(started_at, 1, 7) = ?1 AND duration_seconds > 0
         GROUP BY day
         ORDER BY secs DESC
         LIMIT 1",
        params![month_key],
        |row| Ok((row.get(0)?, row.get(1)?)),
    );
    let (busiest_day_date, busiest_day_seconds) = match busiest_day_row {
        Ok((day, secs)) => (Some(day), secs),
        Err(_) => (None, 0),
    };

    Ok(MonthlyGamingReport {
        month_key,
        month_label,
        playtime_seconds,
        previous_month_seconds,
        delta_percent,
        sessions_count,
        unique_games_played,
        achievements_unlocked,
        active_days,
        top_game_id,
        top_game_title,
        top_game_seconds,
        busiest_day_date,
        busiest_day_seconds,
    })
}

pub fn month_full_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        _ => "December",
    }
}

pub fn month_short_name(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::insert_game;
    use crate::db::queries::sessions::{finish_session, start_session};
    use crate::db::Database;
    use crate::models::game::NewGameInput;

    #[test]
    fn computes_streaks_accurately_across_gaps() {
        let today = NaiveDate::from_ymd_opt(2027, 1, 10).expect("date");
        let dates: BTreeSet<NaiveDate> = [
            NaiveDate::from_ymd_opt(2027, 1, 1).expect("d"),
            NaiveDate::from_ymd_opt(2027, 1, 2).expect("d"),
            NaiveDate::from_ymd_opt(2027, 1, 3).expect("d"),
            NaiveDate::from_ymd_opt(2027, 1, 4).expect("d"),
            // gap on Jan 5-7
            NaiveDate::from_ymd_opt(2027, 1, 8).expect("d"),
            NaiveDate::from_ymd_opt(2027, 1, 9).expect("d"),
            NaiveDate::from_ymd_opt(2027, 1, 10).expect("d"),
        ]
        .into_iter()
        .collect();

        let (current, best) = streaks_from_dates(&dates, today);
        assert_eq!(current, 3);
        assert_eq!(best, 4);
    }

    #[test]
    fn aggregates_statistics_heatmap_genres_and_monthly_report() {
        let db = Database::open_in_memory().expect("db");
        let g1 = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Elden Ring".to_string(),
                        platform: "steam".to_string(),
                        platform_app_id: Some("1245620".to_string()),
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
                        genres: Some(vec!["Action RPG".to_string(), "Souls-like".to_string()]),
                        game_version: None,
                        save_game_dir: None,
                        cover_path: None,
                        banner_path: None,
                        logo_path: None,
                    },
                )
            })
            .expect("g1");

        let sid = db
            .with_conn(|conn| start_session(conn, &g1.id, "liquora", "eldenring.exe", 99))
            .expect("start");
        db.with_conn(|conn| finish_session(conn, &sid, 5400, false, Some(0)))
            .expect("finish");

        let overview = db
            .with_conn(get_gaming_statistics_overview)
            .expect("overview");
        assert_eq!(overview.total_games, 1);
        assert_eq!(overview.total_playtime_seconds, 5400);
        assert_eq!(overview.longest_session_seconds, 5400);
        assert_eq!(
            overview.longest_session_game_title.as_deref(),
            Some("Elden Ring")
        );
        assert_eq!(overview.current_streak_days, 1);
        assert_eq!(overview.best_streak_days, 1);
        assert_eq!(overview.heatmap_days.len(), 364);
        assert_eq!(overview.active_days_last_year, 1);
        assert_eq!(overview.most_played_games.len(), 1);
        assert_eq!(overview.favorite_genres.len(), 2);
        assert_eq!(overview.monthly_report.playtime_seconds, 5400);
        assert_eq!(
            overview.monthly_report.top_game_title.as_deref(),
            Some("Elden Ring")
        );
    }
}
