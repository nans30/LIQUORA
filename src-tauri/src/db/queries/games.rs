use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::game::{GameRecord, NewGameInput};

const VALID_PLATFORMS: &[&str] = &[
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

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let sort_title = title.to_lowercase();

    conn.execute(
        "INSERT INTO games (
            id, title, sort_title, platform, platform_app_id,
            executable_path, install_dir, launch_args, added_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![
            id,
            title,
            sort_title,
            input.platform,
            input.platform_app_id,
            input.executable_path,
            input.install_dir,
            input.launch_args,
            now
        ],
    )?;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::system::get_library_summary;
    use crate::db::Database;

    #[test]
    fn game_insert_prevents_duplicates_and_updates_summary() {
        let db = Database::open_in_memory().expect("db");

        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Hollow Knight".to_string(),
                        platform: "steam".to_string(),
                        platform_app_id: Some("367520".to_string()),
                        executable_path: Some(
                            "D:\\Games\\HollowKnight\\hollow_knight.exe".to_string(),
                        ),
                        install_dir: Some("D:\\Games\\HollowKnight".to_string()),
                        launch_args: None,
                    },
                )
            })
            .expect("insert first game");

        assert_eq!(game.title, "Hollow Knight");
        assert_eq!(game.status, "installed");

        let summary = db.with_conn(get_library_summary).expect("summary");
        assert_eq!(summary.total_games, 1);
        assert_eq!(summary.installed_games, 1);

        // Duplicate platform + app_id must fail unique index
        let dup_err = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Hollow Knight Duplicate".to_string(),
                        platform: "steam".to_string(),
                        platform_app_id: Some("367520".to_string()),
                        executable_path: None,
                        install_dir: None,
                        launch_args: None,
                    },
                )
            })
            .expect_err("duplicate steam app id must fail");
        assert_eq!(dup_err.code(), "DATABASE_ERROR");
    }
}
