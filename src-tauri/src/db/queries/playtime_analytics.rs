use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate, Utc};
use rusqlite::{params, Connection};

use crate::error::{AppError, AppResult};
use crate::models::playtime::{
    ImportPlatformPlaytimeInput, PlaytimeAnalytics, PlaytimePeriodBucket,
};

pub fn import_platform_playtime(
    conn: &Connection,
    input: &ImportPlatformPlaytimeInput,
) -> AppResult<i64> {
    if input.platform_playtime_seconds < 0 {
        return Err(AppError::Validation(
            "platform playtime cannot be negative".to_string(),
        ));
    }

    let now = Utc::now().to_rfc3339();
    let affected = conn.execute(
        "UPDATE games
         SET platform_playtime_seconds = ?1, updated_at = ?2
         WHERE id = ?3",
        params![input.platform_playtime_seconds, now, input.game_id],
    )?;

    if affected == 0 {
        return Err(AppError::NotFound(format!(
            "game '{}' not found",
            input.game_id
        )));
    }

    Ok(input.platform_playtime_seconds)
}

pub fn get_playtime_analytics(conn: &Connection, period: &str) -> AppResult<PlaytimeAnalytics> {
    let normalized = match period {
        "daily" | "weekly" | "monthly" | "yearly" => period,
        _ => {
            return Err(AppError::Validation(format!(
                "unsupported playtime period '{period}'; expected daily, weekly, monthly, or yearly"
            )));
        }
    };

    let today = Utc::now().date_naive();
    let buckets = match normalized {
        "daily" => query_daily_buckets(conn, today, 14)?,
        "weekly" => query_weekly_buckets(conn, today, 12)?,
        "monthly" => query_monthly_buckets(conn, today, 12)?,
        "yearly" => query_yearly_buckets(conn, today, 5)?,
        _ => Vec::new(),
    };

    let period_total_seconds: i64 = buckets.iter().map(|b| b.seconds).sum();
    let period_sessions_count: i64 = buckets.iter().map(|b| b.sessions_count).sum();

    let (local_total_seconds, platform_total_seconds): (i64, i64) = conn.query_row(
        "SELECT COALESCE(SUM(local_playtime_seconds), 0), COALESCE(SUM(platform_playtime_seconds), 0) FROM games",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let (longest_session_seconds, recovered_sessions_count, crashed_sessions_count): (
        i64,
        i64,
        i64,
    ) = conn.query_row(
        "SELECT
            COALESCE(MAX(duration_seconds), 0),
            COALESCE(SUM(CASE WHEN recovered = 1 THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN crashed = 1 THEN 1 ELSE 0 END), 0)
         FROM play_sessions",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;

    Ok(PlaytimeAnalytics {
        period: normalized.to_string(),
        buckets,
        period_total_seconds,
        period_sessions_count,
        local_total_seconds,
        platform_total_seconds,
        longest_session_seconds,
        recovered_sessions_count,
        crashed_sessions_count,
    })
}

fn query_daily_buckets(
    conn: &Connection,
    today: NaiveDate,
    days: i64,
) -> AppResult<Vec<PlaytimePeriodBucket>> {
    let start = today - Duration::days(days - 1);
    let start_iso = start.format("%Y-%m-%d").to_string();

    let mut map: HashMap<String, (i64, i64)> = HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT substr(started_at, 1, 10) AS day, COALESCE(SUM(duration_seconds), 0), COUNT(*)
         FROM play_sessions
         WHERE substr(started_at, 1, 10) >= ?1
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
        let (key, secs, count) = row?;
        map.insert(key, (secs, count));
    }

    let mut buckets = Vec::with_capacity(days as usize);
    for offset in 0..days {
        let d = start + Duration::days(offset);
        let key = d.format("%Y-%m-%d").to_string();
        let label = d.format("%d %b").to_string();
        let (seconds, sessions_count) = map.get(&key).copied().unwrap_or((0, 0));
        buckets.push(PlaytimePeriodBucket {
            key,
            label,
            seconds,
            sessions_count,
        });
    }
    Ok(buckets)
}

fn query_weekly_buckets(
    conn: &Connection,
    today: NaiveDate,
    weeks: i64,
) -> AppResult<Vec<PlaytimePeriodBucket>> {
    let total_days = weeks * 7;
    let start = today - Duration::days(total_days - 1);
    let start_iso = start.format("%Y-%m-%d").to_string();

    let mut stmt = conn.prepare(
        "SELECT substr(started_at, 1, 10) AS day, duration_seconds
         FROM play_sessions
         WHERE substr(started_at, 1, 10) >= ?1",
    )?;
    let rows = stmt.query_map(params![start_iso], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;

    let mut totals = vec![(0i64, 0i64); weeks as usize];
    for row in rows {
        let (day_str, secs) = row?;
        if let Ok(d) = NaiveDate::parse_from_str(&day_str, "%Y-%m-%d") {
            let diff = (d - start).num_days();
            if diff >= 0 && diff < total_days {
                let idx = (diff / 7) as usize;
                totals[idx].0 += secs;
                totals[idx].1 += 1;
            }
        }
    }

    let mut buckets = Vec::with_capacity(weeks as usize);
    for w in 0..weeks {
        let week_start = start + Duration::days(w * 7);
        let key = week_start.format("%Y-%m-%d").to_string();
        let label = if w == weeks - 1 {
            "This Wk".to_string()
        } else {
            week_start.format("%d %b").to_string()
        };
        let (seconds, sessions_count) = totals[w as usize];
        buckets.push(PlaytimePeriodBucket {
            key,
            label,
            seconds,
            sessions_count,
        });
    }
    Ok(buckets)
}

fn query_monthly_buckets(
    conn: &Connection,
    today: NaiveDate,
    months: usize,
) -> AppResult<Vec<PlaytimePeriodBucket>> {
    let mut month_keys: Vec<(String, String)> = Vec::with_capacity(months);
    let mut year = today.year();
    let mut month = today.month() as i32;

    for _ in 0..months {
        let key = format!("{year:04}-{month:02}");
        let label = match month {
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
        .to_string();
        month_keys.push((key, label));
        month -= 1;
        if month == 0 {
            month = 12;
            year -= 1;
        }
    }
    month_keys.reverse();

    let earliest_key = month_keys
        .first()
        .map(|(k, _)| k.clone())
        .unwrap_or_default();

    let mut map: HashMap<String, (i64, i64)> = HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT substr(started_at, 1, 7) AS ym, COALESCE(SUM(duration_seconds), 0), COUNT(*)
         FROM play_sessions
         WHERE substr(started_at, 1, 7) >= ?1
         GROUP BY ym",
    )?;
    let rows = stmt.query_map(params![earliest_key], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
        ))
    })?;
    for row in rows {
        let (key, secs, count) = row?;
        map.insert(key, (secs, count));
    }

    Ok(month_keys
        .into_iter()
        .map(|(key, label)| {
            let (seconds, sessions_count) = map.get(&key).copied().unwrap_or((0, 0));
            PlaytimePeriodBucket {
                key,
                label,
                seconds,
                sessions_count,
            }
        })
        .collect())
}

fn query_yearly_buckets(
    conn: &Connection,
    today: NaiveDate,
    years: i32,
) -> AppResult<Vec<PlaytimePeriodBucket>> {
    let start_year = today.year() - (years - 1);
    let mut map: HashMap<String, (i64, i64)> = HashMap::new();

    let mut stmt = conn.prepare(
        "SELECT substr(started_at, 1, 4) AS yr, COALESCE(SUM(duration_seconds), 0), COUNT(*)
         FROM play_sessions
         WHERE substr(started_at, 1, 4) >= ?1
         GROUP BY yr",
    )?;
    let rows = stmt.query_map(params![format!("{start_year:04}")], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
        ))
    })?;
    for row in rows {
        let (key, secs, count) = row?;
        map.insert(key, (secs, count));
    }

    let mut buckets = Vec::with_capacity(years as usize);
    for yr in start_year..=today.year() {
        let key = format!("{yr:04}");
        let (seconds, sessions_count) = map.get(&key).copied().unwrap_or((0, 0));
        buckets.push(PlaytimePeriodBucket {
            key: key.clone(),
            label: key,
            seconds,
            sessions_count,
        });
    }
    Ok(buckets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::{get_game_by_id, insert_game};
    use crate::db::queries::sessions::{finish_session, start_session};
    use crate::db::Database;
    use crate::models::game::NewGameInput;

    #[test]
    fn analytics_periods_and_platform_playtime_stay_separate() {
        let db = Database::open_in_memory().expect("db");

        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Dead Cells".to_string(),
                        platform: "steam".to_string(),
                        platform_app_id: Some("588650".to_string()),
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
                )
            })
            .expect("insert game");

        let sid = db
            .with_conn(|conn| start_session(conn, &game.id, "liquora", "deadcells.exe", 777))
            .expect("start");
        db.with_conn(|conn| finish_session(conn, &sid, 1800, false, Some(0)))
            .expect("finish");

        db.with_conn(|conn| {
            import_platform_playtime(
                conn,
                &ImportPlatformPlaytimeInput {
                    game_id: game.id.clone(),
                    platform_playtime_seconds: 36_000,
                },
            )
        })
        .expect("import platform playtime");

        let updated = db
            .with_conn(|conn| get_game_by_id(conn, &game.id))
            .expect("get game");
        assert_eq!(updated.local_playtime_seconds, 1800);
        assert_eq!(updated.platform_playtime_seconds, 36_000);

        for (period, expected_len) in [
            ("daily", 14usize),
            ("weekly", 12usize),
            ("monthly", 12usize),
            ("yearly", 5usize),
        ] {
            let stats = db
                .with_conn(|conn| get_playtime_analytics(conn, period))
                .expect("analytics");
            assert_eq!(stats.buckets.len(), expected_len);
            assert_eq!(stats.period_total_seconds, 1800);
            assert_eq!(stats.local_total_seconds, 1800);
            assert_eq!(stats.platform_total_seconds, 36_000);
            assert_eq!(stats.longest_session_seconds, 1800);
        }
    }
}
