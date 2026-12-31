use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::Utc;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::{AppHandle, Emitter};
use tracing::{info, warn};

use crate::db::queries::{sessions, settings};
use crate::db::Database;
use crate::error::AppResult;
use crate::models::playtime::{ActiveSessionSnapshot, PlaytimeEventPayload};
use crate::services::process_matcher::{
    match_running_processes, MatchedProcess, RunningProcessInfo, TrackableGameTarget,
};

const POLL_INTERVAL_SECS: u64 = 3;
const HEARTBEAT_INTERVAL_SECS: u64 = 15;
const RAPID_CRASH_THRESHOLD_SECS: i64 = 15;
const LIQUORA_LAUNCH_WINDOW_SECS: u64 = 60;
const EXIT_GRACE_MISSES: u8 = 2;

#[derive(Debug, Clone)]
struct ActiveTrackedSession {
    session_id: String,
    game_id: String,
    game_title: String,
    platform: String,
    process_name: String,
    process_id: u32,
    launch_origin: String,
    started_at_iso: String,
    started_instant: Instant,
    last_heartbeat: Instant,
    consecutive_misses: u8,
}

pub struct PlaytimeTracker {
    active: Mutex<HashMap<String, ActiveTrackedSession>>,
    recent_launches: Mutex<HashMap<String, Instant>>,
}

impl Default for PlaytimeTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl PlaytimeTracker {
    pub fn new() -> Self {
        Self {
            active: Mutex::new(HashMap::new()),
            recent_launches: Mutex::new(HashMap::new()),
        }
    }

    pub fn register_liquora_launch(&self, game_id: &str) {
        if let Ok(mut guard) = self.recent_launches.lock() {
            guard.insert(game_id.to_string(), Instant::now());
        }
    }

    pub fn active_snapshots(&self) -> Vec<ActiveSessionSnapshot> {
        let Ok(guard) = self.active.lock() else {
            return Vec::new();
        };
        let mut items: Vec<ActiveSessionSnapshot> = guard
            .values()
            .map(|s| ActiveSessionSnapshot {
                session_id: s.session_id.clone(),
                game_id: s.game_id.clone(),
                game_title: s.game_title.clone(),
                platform: s.platform.clone(),
                process_name: s.process_name.clone(),
                process_id: s.process_id,
                launch_origin: s.launch_origin.clone(),
                started_at: s.started_at_iso.clone(),
                elapsed_seconds: s.started_instant.elapsed().as_secs() as i64,
            })
            .collect();
        items.sort_by(|a, b| a.started_at.cmp(&b.started_at));
        items
    }

    pub fn stop_session_manually(
        &self,
        db: &Database,
        game_id: &str,
        app_handle: Option<&AppHandle>,
    ) -> AppResult<i64> {
        let removed = self
            .active
            .lock()
            .ok()
            .and_then(|mut guard| guard.remove(game_id));

        let Some(session) = removed else {
            return Ok(0);
        };

        let elapsed = session.started_instant.elapsed().as_secs() as i64;
        let credited = db.with_conn(|conn| {
            sessions::finish_session(conn, &session.session_id, elapsed, false, None)
        })?;

        if let Some(handle) = app_handle {
            let active_count = self.active_snapshots().len();
            let _ = handle.emit(
                "liquora://playtime-updated",
                PlaytimeEventPayload {
                    kind: "session_ended".to_string(),
                    game_id: session.game_id,
                    game_title: session.game_title,
                    active_count,
                    duration_seconds: credited,
                    crashed: false,
                },
            );
        }

        Ok(credited)
    }

    pub fn spawn_background_loop(tracker: Arc<Self>, db: Arc<Database>, app_handle: AppHandle) {
        tauri::async_runtime::spawn(async move {
            let mut system = System::new();
            let mut interval = tokio::time::interval(Duration::from_secs(POLL_INTERVAL_SECS));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            loop {
                interval.tick().await;
                if let Err(err) = tracker.poll_system(&db, Some(&app_handle), &mut system) {
                    warn!(error = %err, "Playtime tracker tick encountered an error");
                }
            }
        });
    }

    pub fn poll_system(
        &self,
        db: &Database,
        app_handle: Option<&AppHandle>,
        system: &mut System,
    ) -> AppResult<()> {
        let bg_enabled = db
            .with_conn(settings::get_settings)
            .map(|s| s.background_tracking)
            .unwrap_or(true);

        let has_active_or_recent = self.active.lock().map(|g| !g.is_empty()).unwrap_or(false)
            || self
                .recent_launches
                .lock()
                .map(|g| !g.is_empty())
                .unwrap_or(false);

        if !bg_enabled && !has_active_or_recent {
            return Ok(());
        }

        let targets = load_trackable_targets(db)?;
        if targets.is_empty() && !has_active_or_recent {
            return Ok(());
        }

        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet),
        );

        let processes: Vec<RunningProcessInfo> = system
            .processes()
            .iter()
            .map(|(pid, proc_ref)| RunningProcessInfo {
                pid: pid.as_u32(),
                name: proc_ref.name().to_string_lossy().to_string(),
                exe_path: proc_ref.exe().map(|p| p.display().to_string()),
            })
            .collect();

        let matched = match_running_processes(&processes, &targets);
        self.reconcile_matches(db, app_handle, &matched)
    }

    pub fn reconcile_matches(
        &self,
        db: &Database,
        app_handle: Option<&AppHandle>,
        matched: &[MatchedProcess],
    ) -> AppResult<()> {
        let now = Instant::now();
        let matched_ids: HashSet<&str> = matched.iter().map(|m| m.game_id.as_str()).collect();

        // Expire stale recent_launches entries
        if let Ok(mut launches) = self.recent_launches.lock() {
            launches.retain(|_, ts| ts.elapsed() < Duration::from_secs(LIQUORA_LAUNCH_WINDOW_SECS));
        }

        // 1. Handle newly detected or continuing running games
        for m in matched {
            let already_tracked = self
                .active
                .lock()
                .map(|g| g.contains_key(&m.game_id))
                .unwrap_or(false);

            if already_tracked {
                let mut heartbeat_to_write: Option<(String, i64)> = None;
                if let Ok(mut guard) = self.active.lock() {
                    if let Some(session) = guard.get_mut(&m.game_id) {
                        session.consecutive_misses = 0;
                        session.process_id = m.pid;
                        session.process_name = m.process_name.clone();
                        if session.last_heartbeat.elapsed()
                            >= Duration::from_secs(HEARTBEAT_INTERVAL_SECS)
                        {
                            session.last_heartbeat = now;
                            heartbeat_to_write = Some((
                                session.session_id.clone(),
                                session.started_instant.elapsed().as_secs() as i64,
                            ));
                        }
                    }
                }
                if let Some((sid, elapsed)) = heartbeat_to_write {
                    let _ = db
                        .with_conn(|conn| sessions::update_session_heartbeat(conn, &sid, elapsed));
                }
            } else {
                let launch_origin = self
                    .recent_launches
                    .lock()
                    .ok()
                    .and_then(|mut g| g.remove(&m.game_id))
                    .map(|_| "liquora")
                    .unwrap_or("external");

                let session_id = db.with_conn(|conn| {
                    sessions::start_session(conn, &m.game_id, launch_origin, &m.process_name, m.pid)
                })?;

                let started_at_iso = Utc::now().to_rfc3339();
                if let Ok(mut guard) = self.active.lock() {
                    guard.insert(
                        m.game_id.clone(),
                        ActiveTrackedSession {
                            session_id,
                            game_id: m.game_id.clone(),
                            game_title: m.title.clone(),
                            platform: m.platform.clone(),
                            process_name: m.process_name.clone(),
                            process_id: m.pid,
                            launch_origin: launch_origin.to_string(),
                            started_at_iso,
                            started_instant: now,
                            last_heartbeat: now,
                            consecutive_misses: 0,
                        },
                    );
                }

                info!(
                    game_id = %m.game_id,
                    title = %m.title,
                    origin = launch_origin,
                    pid = m.pid,
                    "Started automatic playtime session"
                );

                if let Some(handle) = app_handle {
                    let active_count = self.active_snapshots().len();
                    let _ = handle.emit(
                        "liquora://playtime-updated",
                        PlaytimeEventPayload {
                            kind: "session_started".to_string(),
                            game_id: m.game_id.clone(),
                            game_title: m.title.clone(),
                            active_count,
                            duration_seconds: 0,
                            crashed: false,
                        },
                    );
                }
            }
        }

        // 2. Finalize sessions whose processes exited beyond grace threshold
        let mut to_finalize: Vec<ActiveTrackedSession> = Vec::new();
        if let Ok(mut guard) = self.active.lock() {
            let missing_keys: Vec<String> = guard
                .keys()
                .filter(|gid| !matched_ids.contains(gid.as_str()))
                .cloned()
                .collect();

            for key in missing_keys {
                if let Some(session) = guard.get_mut(&key) {
                    session.consecutive_misses += 1;
                    if session.consecutive_misses >= EXIT_GRACE_MISSES {
                        if let Some(removed) = guard.remove(&key) {
                            to_finalize.push(removed);
                        }
                    }
                }
            }
        }

        for ended in to_finalize {
            let elapsed = ended.started_instant.elapsed().as_secs() as i64;
            let crashed = ended.launch_origin == "liquora" && elapsed < RAPID_CRASH_THRESHOLD_SECS;
            let credited = db.with_conn(|conn| {
                sessions::finish_session(conn, &ended.session_id, elapsed, crashed, None)
            })?;

            info!(
                game_id = %ended.game_id,
                title = %ended.game_title,
                duration_seconds = credited,
                crashed = crashed,
                "Finished automatic playtime session"
            );

            if let Some(handle) = app_handle {
                let active_count = self.active_snapshots().len();
                let _ = handle.emit(
                    "liquora://playtime-updated",
                    PlaytimeEventPayload {
                        kind: "session_ended".to_string(),
                        game_id: ended.game_id,
                        game_title: ended.game_title,
                        active_count,
                        duration_seconds: credited,
                        crashed,
                    },
                );
            }
        }

        Ok(())
    }
}

fn load_trackable_targets(db: &Database) -> AppResult<Vec<TrackableGameTarget>> {
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT
                g.id,
                g.title,
                g.platform,
                COALESCE(g.executable_path, ep.executable_path) AS exe_path,
                g.install_dir
             FROM games g
             LEFT JOIN emulator_profiles ep ON ep.id = g.emulator_profile_id
             WHERE g.status = 'installed'
               AND (g.executable_path IS NOT NULL OR g.install_dir IS NOT NULL OR ep.executable_path IS NOT NULL)",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(TrackableGameTarget {
                game_id: row.get(0)?,
                title: row.get(1)?,
                platform: row.get(2)?,
                executable_path: row.get(3)?,
                install_dir: row.get(4)?,
            })
        })?;

        let mut targets = Vec::new();
        for row in rows {
            targets.push(row?);
        }
        Ok(targets)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::insert_game;
    use crate::db::queries::sessions::list_game_sessions;
    use crate::models::game::NewGameInput;

    #[test]
    fn tracker_reconciles_liquora_launch_grace_and_rapid_crash() {
        let db = Database::open_in_memory().expect("db");
        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "CrashProbe".to_string(),
                        platform: "local".to_string(),
                        platform_app_id: None,
                        executable_path: Some("D:\\Games\\CrashProbe\\probe.exe".to_string()),
                        install_dir: Some("D:\\Games\\CrashProbe".to_string()),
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

        let tracker = PlaytimeTracker::new();
        tracker.register_liquora_launch(&game.id);

        let matched = vec![MatchedProcess {
            game_id: game.id.clone(),
            title: game.title.clone(),
            platform: game.platform.clone(),
            pid: 5150,
            process_name: "probe.exe".to_string(),
        }];

        tracker
            .reconcile_matches(&db, None, &matched)
            .expect("tick 1 start");
        assert_eq!(tracker.active_snapshots().len(), 1);
        assert_eq!(tracker.active_snapshots()[0].launch_origin, "liquora");

        // First miss stays alive (splash-screen handoff grace)
        tracker
            .reconcile_matches(&db, None, &[])
            .expect("tick 2 grace");
        assert_eq!(tracker.active_snapshots().len(), 1);

        // Second miss finalizes & detects rapid crash (<15s since LIQUORA launch)
        tracker
            .reconcile_matches(&db, None, &[])
            .expect("tick 3 finalize");
        assert!(tracker.active_snapshots().is_empty());

        let history = db
            .with_conn(|conn| list_game_sessions(conn, &game.id, 5))
            .expect("history");
        assert_eq!(history.len(), 1);
        assert!(history[0].crashed);
        assert_eq!(history[0].launch_origin, "liquora");
    }
}
