use std::fs;
use std::time::Instant;

use chrono::Utc;
use liquora_lib::db::queries::achievements::create_local_achievement;
use liquora_lib::db::queries::collections::{create_collection, set_game_collections};
use liquora_lib::db::queries::games::{
    get_home_feed, get_library_filters, insert_game, list_games,
};
use liquora_lib::db::queries::profile::get_profile;
use liquora_lib::db::queries::sessions::{finish_session, start_session, update_session_heartbeat};
use liquora_lib::db::queries::statistics::get_gaming_statistics_overview;
use liquora_lib::db::Database;
use liquora_lib::models::achievement::CreateLocalAchievementInput;
use liquora_lib::models::collection::{CreateCollectionInput, SetGameCollectionsInput};
use liquora_lib::models::game::{LibraryQueryInput, NewGameInput};
use liquora_lib::services::cloud_sync::{export_encrypted_sync_file, import_encrypted_sync_file};
use liquora_lib::services::ink_hunt::{claim_weekly_challenge, get_ink_hunt_overview};
use liquora_lib::services::vault::archiver::{
    create_save_backup, restore_save_backup, verify_backup_integrity,
};
use rusqlite::params;
use tempfile::tempdir;

#[test]
fn stress_test_ten_thousand_games_and_query_plan_audit() {
    let tmp = tempdir().expect("tmp dir");
    let db = Database::open_file(&tmp.path().join("stress-10k.db")).expect("open stress db");
    let platforms = ["steam", "epic", "gog", "local", "emulator"];
    let genres = [
        r#"["RPG","Action"]"#,
        r#"["Indie","Platformer"]"#,
        r#"["Strategy","Simulation"]"#,
        r#"["Horror","Adventure"]"#,
    ];
    let now = Utc::now().to_rfc3339();

    let insert_start = Instant::now();
    db.with_conn(|conn| {
        conn.execute_batch("BEGIN IMMEDIATE;")?;
        {
            let mut stmt = conn.prepare_cached(
                "INSERT INTO games (
                    id, title, sort_title, platform, status, is_favorite, is_hidden,
                    local_playtime_seconds, platform_playtime_seconds, release_year,
                    genres_json, added_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, 'installed', ?5, 0, ?6, 0, ?7, ?8, ?9, ?9)",
            )?;
            for i in 0..10_500usize {
                let id = format!("stress-game-{i:05}");
                let title = format!("LIQUORA Stress Title {i:05}");
                let sort_title = title.to_lowercase();
                let platform = platforms[i % platforms.len()];
                let fav: i64 = if i % 250 == 0 { 1 } else { 0 };
                let playtime: i64 = ((i % 120) * 60) as i64;
                let year: i64 = 2005 + (i % 22) as i64;
                let genre = genres[i % genres.len()];
                stmt.execute(params![
                    id, title, sort_title, platform, fav, playtime, year, genre, now
                ])?;
            }
        }
        conn.execute_batch("COMMIT;")?;
        Ok(())
    })
    .expect("bulk insert 10,500 games");

    let insert_ms = insert_start.elapsed().as_millis();
    assert!(
        insert_ms < 10_000,
        "Bulk inserting 10,500 games took too long: {insert_ms}ms"
    );

    // Audit SQLite EXPLAIN QUERY PLAN for indexed lookup paths
    db.with_conn(|conn| {
        let mut plan_stmt = conn.prepare(
            "EXPLAIN QUERY PLAN SELECT id, title FROM games WHERE platform = 'steam' ORDER BY sort_title ASC",
        )?;
        let plans: Vec<String> = plan_stmt
            .query_map([], |row| row.get::<_, String>(3))?
            .collect::<Result<Vec<_>, _>>()?;
        assert!(
            plans
                .iter()
                .any(|p| p.contains("INDEX") || p.contains("SEARCH")),
            "Expected indexed scan for platform query, got: {plans:?}"
        );

        let mut sess_plan = conn.prepare(
            "EXPLAIN QUERY PLAN SELECT id FROM play_sessions WHERE game_id = 'stress-game-00001'",
        )?;
        let sess_plans: Vec<String> = sess_plan
            .query_map([], |row| row.get::<_, String>(3))?
            .collect::<Result<Vec<_>, _>>()?;
        assert!(
            sess_plans
                .iter()
                .any(|p| p.contains("INDEX") || p.contains("SEARCH")),
            "Expected indexed scan for play_sessions.game_id, got: {sess_plans:?}"
        );
        Ok(())
    })
    .expect("query plan audit");

    // Measure filtered Library query latency on 10,500 games
    let query_start = Instant::now();
    let filtered = db
        .with_conn(|conn| {
            list_games(
                conn,
                &LibraryQueryInput {
                    search: Some("0500".into()),
                    platform: Some("steam".into()),
                    genre: None,
                    year: None,
                    status: None,
                    favorites_only: Some(false),
                    hidden_only: Some(false),
                    collection_id: None,
                    sort_by: Some("playtime".into()),
                    sort_dir: Some("desc".into()),
                },
            )
        })
        .expect("filtered list_games");
    let query_ms = query_start.elapsed().as_millis();
    assert!(!filtered.is_empty());
    assert!(
        query_ms < 1_000,
        "Filtered query across 10,500 games took too long: {query_ms}ms"
    );

    // Measure Home Feed + Filters + Statistics aggregation
    let home = db.with_conn(get_home_feed).expect("home feed");
    assert_eq!(home.recently_added.len(), 10);
    let filters = db.with_conn(get_library_filters).expect("library filters");
    assert_eq!(filters.platforms.len(), 5);
    let stats = db
        .with_conn(get_gaming_statistics_overview)
        .expect("statistics overview");
    assert_eq!(stats.total_games, 10_500);
}

#[test]
fn end_to_end_full_liquora_lifecycle_test() {
    let tmp = tempdir().expect("tmp dir");
    let db_path = tmp.path().join("liquora-e2e.db");
    let save_dir = tmp.path().join("game-saves");
    let vault_data_dir = tmp.path().join("vault-data");
    let enc_sync_file = tmp.path().join("backup.liquora.enc");
    fs::create_dir_all(&save_dir).expect("save dir");
    fs::write(save_dir.join("slot1.sav"), b"LEVEL=42;GOLD=9999").expect("write save");

    let db = Database::open_file(&db_path).expect("open file db");

    // 1. Add game + collection
    let game = db
        .with_conn(|conn| {
            let col = create_collection(
                conn,
                &CreateCollectionInput {
                    name: "E2E Favorites".into(),
                    description: Some("Verified lifecycle titles".into()),
                    accent_color: Some("#00E5FF".into()),
                },
            )?;
            let g = insert_game(
                conn,
                &NewGameInput {
                    title: "Hollow Knight".into(),
                    platform: "local".into(),
                    platform_app_id: None,
                    executable_path: Some(r"C:\Games\HollowKnight\hollow_knight.exe".into()),
                    install_dir: Some(r"C:\Games\HollowKnight".into()),
                    launch_args: None,
                    emulator_profile_id: None,
                    rom_path: None,
                    launch_uri: None,
                    description: Some("Underground metroidvania".into()),
                    developer: Some("Team Cherry".into()),
                    publisher: Some("Team Cherry".into()),
                    release_date: Some("2017-02-24".into()),
                    release_year: Some(2017),
                    genres: Some(vec!["Metroidvania".into(), "Indie".into()]),
                    cover_path: None,
                    banner_path: None,
                    logo_path: None,
                    save_game_dir: Some(save_dir.to_string_lossy().to_string()),
                    game_version: Some("1.5.78".into()),
                    game_size_bytes: Some(9_000_000_000),
                },
            )?;
            set_game_collections(
                conn,
                &SetGameCollectionsInput {
                    game_id: g.id.clone(),
                    collection_ids: vec![col.id],
                },
            )?;
            Ok(g)
        })
        .expect("setup game and collection");

    // 2. Track play session (start -> heartbeat -> finalize)
    let duration_secs = db
        .with_conn(|conn| {
            let session_id = start_session(conn, &game.id, "liquora", "hollow_knight.exe", 4242)?;
            update_session_heartbeat(conn, &session_id, 1800)?;
            finish_session(conn, &session_id, 3_900, false, Some(0))
        })
        .expect("play session");
    assert_eq!(duration_secs, 3_900);

    // 3. Unlock local INK Trophy -> triggers INKO 100% Perfect Game (+500 XP)
    db.with_conn(|conn| {
        create_local_achievement(
            conn,
            &CreateLocalAchievementInput {
                game_id: game.id.clone(),
                external_key: Some("true_ending".into()),
                name: "True Ending".into(),
                description: Some("Defeat the Radiance".into()),
                is_hidden: Some(false),
                max_progress: Some(1),
                unlock_now: Some(true),
            },
            None,
        )?;
        Ok(())
    })
    .expect("create and unlock trophy");

    // 4. INK Vault backup -> SHA-256 verify -> mutate save -> restore with safety snapshot
    let backup = db
        .with_conn(|conn| create_save_backup(conn, &vault_data_dir, &game.id, Some("Before boss")))
        .expect("vault backup");
    let verify = db
        .with_conn(|conn| verify_backup_integrity(conn, &backup.id))
        .expect("verify backup");
    assert!(verify.valid);

    fs::write(save_dir.join("slot1.sav"), b"CORRUPTED").expect("corrupt save");
    let restore = db
        .with_conn(|conn| restore_save_backup(conn, &vault_data_dir, &backup.id))
        .expect("restore backup");
    assert!(restore.safety_snapshot_id.is_some());
    assert_eq!(
        fs::read(save_dir.join("slot1.sav")).expect("read restored save"),
        b"LEVEL=42;GOLD=9999"
    );

    // 5. INK Hunt weekly challenge claim -> verify XP grows in INK Passport
    let hunt_before = db.with_conn(get_ink_hunt_overview).expect("hunt overview");
    let completed = hunt_before
        .challenges
        .iter()
        .find(|c| c.completed && !c.claimed)
        .expect("at least one weekly challenge completed from E2E actions");
    let xp_before = db.with_conn(get_profile).expect("profile").xp;
    let hunt_after = db
        .with_conn(|conn| claim_weekly_challenge(conn, &completed.id))
        .expect("claim challenge");
    let xp_after = db.with_conn(get_profile).expect("profile after").xp;
    assert!(hunt_after.claimed_count >= 1);
    assert!(xp_after > xp_before);

    // 6. Encrypted zero-knowledge INK Sync export -> import into clean DB
    let push = db
        .with_conn(|conn| {
            export_encrypted_sync_file(conn, "e2e-zero-knowledge-key", &enc_sync_file)
        })
        .expect("encrypted export");
    let fresh_db = Database::open_file(&tmp.path().join("fresh-restore.db")).expect("fresh db");
    let pull = fresh_db
        .with_conn(|conn| {
            import_encrypted_sync_file(conn, "e2e-zero-knowledge-key", &enc_sync_file)
        })
        .expect("encrypted import");
    assert_eq!(pull.payload_sha256, push.payload_sha256);
    assert_eq!(pull.games_imported, 1);
    assert!(pull.achievements_imported >= 1);
}
