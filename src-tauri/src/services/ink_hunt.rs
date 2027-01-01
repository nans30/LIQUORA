use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate, Utc};
use rusqlite::{params, Connection};

use crate::db::queries::achievements::recompute_profile_xp;
use crate::error::{AppError, AppResult};
use crate::models::workshop::{InkHuntChallenge, InkHuntOverview};
use crate::services::achievements::rarity::INKO_PERFECT_EXTERNAL_KEY;

pub fn get_ink_hunt_overview(conn: &Connection) -> AppResult<InkHuntOverview> {
    let today = Utc::now().date_naive();
    build_hunt_overview_for_date(conn, today)
}

pub fn claim_weekly_challenge(conn: &Connection, challenge_id: &str) -> AppResult<InkHuntOverview> {
    let today = Utc::now().date_naive();
    let overview = build_hunt_overview_for_date(conn, today)?;

    let challenge = overview
        .challenges
        .iter()
        .find(|c| c.id == challenge_id)
        .ok_or_else(|| {
            AppError::NotFound(format!("INK Hunt challenge '{challenge_id}' not found"))
        })?;

    if !challenge.completed {
        return Err(AppError::Validation(format!(
            "Challenge '{}' is not completed yet ({}/{} {}).",
            challenge.title, challenge.current_value, challenge.target_value, challenge.unit
        )));
    }

    if challenge.claimed {
        return Err(AppError::Validation(
            "This weekly challenge reward has already been claimed.".to_string(),
        ));
    }

    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO ink_hunt_claims (week_key, challenge_id, title, xp_awarded, claimed_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            overview.week_key,
            challenge.id,
            challenge.title,
            challenge.xp_reward,
            now
        ],
    )?;

    recompute_profile_xp(conn)?;
    build_hunt_overview_for_date(conn, today)
}

fn build_hunt_overview_for_date(conn: &Connection, today: NaiveDate) -> AppResult<InkHuntOverview> {
    let iso = today.iso_week();
    let week_key = format!("{:04}-W{:02}", iso.year(), iso.week());
    let days_from_monday = today.weekday().num_days_from_monday() as i64;
    let week_start = today - Duration::days(days_from_monday);
    let week_end = week_start + Duration::days(6);

    let start_str = week_start.format("%Y-%m-%d").to_string();
    let end_str = week_end.format("%Y-%m-%d").to_string();

    let (week_seconds, distinct_games): (i64, i64) = conn.query_row(
        "SELECT COALESCE(SUM(duration_seconds), 0), COUNT(DISTINCT game_id)
         FROM play_sessions
         WHERE substr(started_at, 1, 10) >= ?1
           AND substr(started_at, 1, 10) <= ?2
           AND duration_seconds > 0",
        params![start_str, end_str],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let week_trophies: i64 = conn.query_row(
        "SELECT COUNT(u.id)
         FROM achievement_unlocks u
         INNER JOIN achievements a ON a.id = u.achievement_id
         WHERE substr(u.unlocked_at, 1, 10) >= ?1
           AND substr(u.unlocked_at, 1, 10) <= ?2
           AND a.external_key != ?3",
        params![start_str, end_str, INKO_PERFECT_EXTERNAL_KEY],
        |row| row.get(0),
    )?;

    let week_backups: i64 = conn.query_row(
        "SELECT COUNT(*)
         FROM save_backups
         WHERE substr(created_at, 1, 10) >= ?1
           AND substr(created_at, 1, 10) <= ?2",
        params![start_str, end_str],
        |row| row.get(0),
    )?;

    let mut claim_stmt = conn.prepare(
        "SELECT challenge_id, claimed_at, xp_awarded FROM ink_hunt_claims WHERE week_key = ?1",
    )?;
    let claimed_map: HashMap<String, (String, i64)> = claim_stmt
        .query_map(params![week_key], |row| {
            Ok((
                row.get::<_, String>(0)?,
                (row.get::<_, String>(1)?, row.get::<_, i64>(2)?),
            ))
        })?
        .collect::<Result<HashMap<_, _>, _>>()?;
    drop(claim_stmt);

    let total_hunt_xp_all_time: i64 = conn.query_row(
        "SELECT COALESCE(SUM(xp_awarded), 0) FROM ink_hunt_claims",
        [],
        |row| row.get(0),
    )?;

    let week_minutes = week_seconds / 60;

    let specs = [
        (
            "flow_60m",
            "Flow Session",
            "Log at least 60 minutes of local tracked playtime this week.",
            "playtime",
            week_minutes,
            60i64,
            "min",
            50i64,
        ),
        (
            "trophies_3",
            "Trophy Hunter",
            "Unlock 3 INK Trophies (Steam or local) during this week.",
            "trophies",
            week_trophies,
            3i64,
            "trophies",
            100i64,
        ),
        (
            "worlds_2",
            "World Hopper",
            "Jump into at least 2 different games from your library this week.",
            "variety",
            distinct_games,
            2i64,
            "games",
            75i64,
        ),
        (
            "vault_1",
            "Vault Keeper",
            "Protect your progress with at least 1 INK Vault save backup this week.",
            "vault",
            week_backups,
            1i64,
            "backup",
            50i64,
        ),
    ];

    let mut challenges = Vec::with_capacity(specs.len());
    let mut weekly_xp_earned = 0i64;

    for (id, title, desc, category, current, target, unit, xp_reward) in specs {
        let claim = claimed_map.get(id);
        let claimed = claim.is_some();
        if let Some((_, awarded)) = claim {
            weekly_xp_earned += *awarded;
        }
        challenges.push(InkHuntChallenge {
            id: id.to_string(),
            week_key: week_key.clone(),
            title: title.to_string(),
            description: desc.to_string(),
            category: category.to_string(),
            current_value: current.min(target),
            target_value: target,
            unit: unit.to_string(),
            xp_reward,
            completed: current >= target,
            claimed,
            claimed_at: claim.map(|(ts, _)| ts.clone()),
        });
    }

    let completed_count = challenges.iter().filter(|c| c.completed).count();
    let claimed_count = challenges.iter().filter(|c| c.claimed).count();
    let total_count = challenges.len();

    Ok(InkHuntOverview {
        week_key,
        week_start_date: start_str,
        week_end_date: end_str,
        completed_count,
        claimed_count,
        total_count,
        weekly_xp_earned,
        total_hunt_xp_all_time,
        challenges,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::insert_game;
    use crate::db::queries::profile::get_profile;
    use crate::db::queries::sessions::{finish_session, start_session};
    use crate::db::Database;
    use crate::models::game::NewGameInput;

    #[test]
    fn tracks_weekly_ink_hunt_progress_and_claims_xp_once() {
        let db = Database::open_in_memory().expect("db");
        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Hades II".to_string(),
                        platform: "local".to_string(),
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
                )
            })
            .expect("insert");

        // Premature claim must fail
        let early = db
            .with_conn(|conn| claim_weekly_challenge(conn, "flow_60m"))
            .expect_err("must reject incomplete challenge");
        assert_eq!(early.code(), "VALIDATION_ERROR");

        // Play 65 minutes -> completes flow_60m
        let sid = db
            .with_conn(|conn| start_session(conn, &game.id, "liquora", "hades2.exe", 42))
            .expect("start");
        db.with_conn(|conn| finish_session(conn, &sid, 3900, false, Some(0)))
            .expect("finish");

        let before = db.with_conn(get_ink_hunt_overview).expect("overview");
        let flow = before
            .challenges
            .iter()
            .find(|c| c.id == "flow_60m")
            .expect("flow");
        assert!(flow.completed);
        assert!(!flow.claimed);

        let after = db
            .with_conn(|conn| claim_weekly_challenge(conn, "flow_60m"))
            .expect("claim");
        assert_eq!(after.weekly_xp_earned, 50);
        assert_eq!(after.claimed_count, 1);

        let profile = db.with_conn(get_profile).expect("profile");
        assert_eq!(profile.xp, 50);

        // Duplicate claim rejected
        let dup = db
            .with_conn(|conn| claim_weekly_challenge(conn, "flow_60m"))
            .expect_err("must reject duplicate claim");
        assert_eq!(dup.code(), "VALIDATION_ERROR");
    }
}
