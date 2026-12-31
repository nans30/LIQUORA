use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection};

use crate::error::AppResult;
use crate::models::scanner::VerificationReport;

struct VerifiableGame {
    id: String,
    title: String,
    status: String,
    executable_path: Option<String>,
    rom_path: Option<String>,
    install_dir: Option<String>,
}

pub fn verify_library_installations(conn: &Connection) -> AppResult<VerificationReport> {
    let mut stmt = conn.prepare(
        "SELECT id, title, status, executable_path, rom_path, install_dir
         FROM games
         WHERE status IN ('installed', 'missing')",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(VerifiableGame {
            id: row.get(0)?,
            title: row.get(1)?,
            status: row.get(2)?,
            executable_path: row.get(3)?,
            rom_path: row.get(4)?,
            install_dir: row.get(5)?,
        })
    })?;

    let mut games = Vec::new();
    for row in rows {
        games.push(row?);
    }

    let now = Utc::now().to_rfc3339();
    let mut report = VerificationReport {
        checked_count: 0,
        installed_count: 0,
        newly_missing_count: 0,
        restored_count: 0,
        missing_titles: Vec::new(),
    };

    for game in games {
        let target_path = game
            .rom_path
            .as_deref()
            .filter(|p| !p.trim().is_empty())
            .or_else(|| {
                game.executable_path
                    .as_deref()
                    .filter(|p| !p.trim().is_empty())
            })
            .or_else(|| game.install_dir.as_deref().filter(|p| !p.trim().is_empty()));

        let Some(path_str) = target_path else {
            continue;
        };

        report.checked_count += 1;
        let exists = Path::new(path_str).exists();

        if exists {
            report.installed_count += 1;
            if game.status == "missing" {
                conn.execute(
                    "UPDATE games SET status = 'installed', updated_at = ?1 WHERE id = ?2",
                    params![now, game.id],
                )?;
                report.restored_count += 1;
            }
        } else {
            report.missing_titles.push(game.title.clone());
            if game.status == "installed" {
                conn.execute(
                    "UPDATE games SET status = 'missing', updated_at = ?1 WHERE id = ?2",
                    params![now, game.id],
                )?;
                report.newly_missing_count += 1;
            }
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::db::queries::games::{get_game_by_id, insert_game};
    use crate::db::Database;
    use crate::models::game::NewGameInput;
    use tempfile::tempdir;

    #[test]
    fn verifier_marks_deleted_exe_missing_and_restores_when_returned() {
        let dir = tempdir().expect("tempdir");
        let exe_path = dir.path().join("game.exe");
        fs::write(&exe_path, b"binary").expect("write exe");

        let db = Database::open_in_memory().expect("db");
        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Verify Test".to_string(),
                        platform: "local".to_string(),
                        platform_app_id: None,
                        executable_path: Some(exe_path.display().to_string()),
                        install_dir: Some(dir.path().display().to_string()),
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

        let first = db
            .with_conn(verify_library_installations)
            .expect("verify 1");
        assert_eq!(first.installed_count, 1);
        assert_eq!(first.newly_missing_count, 0);

        fs::remove_file(&exe_path).expect("delete exe");
        let second = db
            .with_conn(verify_library_installations)
            .expect("verify 2");
        assert_eq!(second.newly_missing_count, 1);
        assert_eq!(second.missing_titles, vec!["Verify Test"]);
        assert_eq!(
            db.with_conn(|conn| get_game_by_id(conn, &game.id))
                .expect("get")
                .status,
            "missing"
        );

        fs::write(&exe_path, b"binary").expect("restore exe");
        let third = db
            .with_conn(verify_library_installations)
            .expect("verify 3");
        assert_eq!(third.restored_count, 1);
        assert_eq!(
            db.with_conn(|conn| get_game_by_id(conn, &game.id))
                .expect("get")
                .status,
            "installed"
        );
    }
}
