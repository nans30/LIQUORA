use chrono::Utc;
use rusqlite::{params, Connection};

use crate::error::{AppError, AppResult};
use crate::models::profile::{UpdateProfileInput, UserProfile};

const LOCAL_PROFILE_ID: &str = "local";

pub fn ensure_default_profile(conn: &Connection) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT OR IGNORE INTO user_profile (id, username, bio, xp, level, created_at, updated_at)
         VALUES (?1, ?2, ?3, 0, 1, ?4, ?4)",
        params![LOCAL_PROFILE_ID, "Player", "", now],
    )?;
    Ok(())
}

pub fn get_profile(conn: &Connection) -> AppResult<UserProfile> {
    let profile = conn.query_row(
        "SELECT id, username, bio, avatar_path, banner_path, xp, level, created_at, updated_at
         FROM user_profile
         WHERE id = ?1",
        params![LOCAL_PROFILE_ID],
        |row| {
            Ok(UserProfile {
                id: row.get(0)?,
                username: row.get(1)?,
                bio: row.get(2)?,
                avatar_path: row.get(3)?,
                banner_path: row.get(4)?,
                xp: row.get(5)?,
                level: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        },
    )?;
    Ok(profile)
}

pub fn update_profile(conn: &Connection, input: &UpdateProfileInput) -> AppResult<UserProfile> {
    let username = input.username.trim();
    if username.is_empty() {
        return Err(AppError::Validation("username cannot be empty".to_string()));
    }
    if username.chars().count() > 40 {
        return Err(AppError::Validation(
            "username cannot exceed 40 characters".to_string(),
        ));
    }

    let bio = input.bio.trim();
    if bio.chars().count() > 280 {
        return Err(AppError::Validation(
            "bio cannot exceed 280 characters".to_string(),
        ));
    }

    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE user_profile
         SET username = ?1, bio = ?2, avatar_path = ?3, banner_path = ?4, updated_at = ?5
         WHERE id = ?6",
        params![
            username,
            bio,
            input.avatar_path,
            input.banner_path,
            now,
            LOCAL_PROFILE_ID
        ],
    )?;

    get_profile(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    #[test]
    fn offline_profile_updates_and_validates() {
        let db = Database::open_in_memory().expect("db");

        let initial = db.with_conn(get_profile).expect("initial profile");
        assert_eq!(initial.username, "Player");
        assert_eq!(initial.level, 1);
        assert_eq!(initial.xp, 0);

        let updated = db
            .with_conn(|conn| {
                update_profile(
                    conn,
                    &UpdateProfileInput {
                        username: "INKO_Runner".to_string(),
                        bio: "Offline-first library collector".to_string(),
                        avatar_path: None,
                        banner_path: None,
                    },
                )
            })
            .expect("update profile");

        assert_eq!(updated.username, "INKO_Runner");
        assert_eq!(updated.bio, "Offline-first library collector");

        let err = db
            .with_conn(|conn| {
                update_profile(
                    conn,
                    &UpdateProfileInput {
                        username: "   ".to_string(),
                        bio: String::new(),
                        avatar_path: None,
                        banner_path: None,
                    },
                )
            })
            .expect_err("blank username must fail");
        assert_eq!(err.code(), "VALIDATION_ERROR");
    }
}
