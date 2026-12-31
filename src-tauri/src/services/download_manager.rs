use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::{AppHandle, Emitter};
use tokio::sync::Notify;
use tracing::{info, warn};

use crate::db::queries::downloads;
use crate::db::Database;
use crate::error::AppResult;
use crate::models::metadata::{DownloadsOverview, EnqueueBatchResult};
use crate::services::metadata;

pub struct DownloadManager {
    paused: AtomicBool,
    wake: Notify,
}

impl Default for DownloadManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DownloadManager {
    pub fn new() -> Self {
        Self {
            paused: AtomicBool::new(false),
            wake: Notify::new(),
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    pub fn pause_queue(&self, app_handle: Option<&AppHandle>) {
        self.paused.store(true, Ordering::SeqCst);
        emit_update(app_handle);
    }

    pub fn resume_queue(&self, app_handle: Option<&AppHandle>) {
        self.paused.store(false, Ordering::SeqCst);
        self.wake.notify_one();
        emit_update(app_handle);
    }

    pub fn notify_worker(&self) {
        self.wake.notify_one();
    }

    pub fn overview(&self, db: &Database) -> AppResult<DownloadsOverview> {
        let paused = self.is_paused();
        db.with_conn(|conn| downloads::list_downloads_overview(conn, paused))
    }

    pub fn enqueue_game_metadata(
        &self,
        db: &Database,
        game_id: &str,
        provider: &str,
        app_handle: Option<&AppHandle>,
    ) -> AppResult<bool> {
        let created = db
            .with_conn(|conn| downloads::enqueue_job(conn, Some(game_id), "metadata", provider))?
            .is_some();
        if created {
            self.notify_worker();
            emit_update(app_handle);
        }
        Ok(created)
    }

    pub fn enqueue_missing_metadata_batch(
        &self,
        db: &Database,
        app_handle: Option<&AppHandle>,
    ) -> AppResult<EnqueueBatchResult> {
        let game_ids: Vec<String> = db.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT g.id
                 FROM games g
                 WHERE g.is_hidden = 0
                   AND (
                       g.description IS NULL OR g.description = ''
                       OR NOT EXISTS (
                           SELECT 1 FROM game_media m WHERE m.game_id = g.id AND m.kind = 'cover'
                       )
                   )
                 ORDER BY g.added_at DESC",
            )?;
            let ids = stmt
                .query_map([], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(ids)
        })?;

        let mut queued_count = 0usize;
        let mut skipped_count = 0usize;
        for gid in game_ids {
            let added = db
                .with_conn(|conn| downloads::enqueue_job(conn, Some(&gid), "metadata", "auto"))?
                .is_some();
            if added {
                queued_count += 1;
            } else {
                skipped_count += 1;
            }
        }

        if queued_count > 0 {
            self.notify_worker();
            emit_update(app_handle);
        }

        Ok(EnqueueBatchResult {
            queued_count,
            skipped_count,
        })
    }

    pub fn spawn_worker(
        manager: Arc<Self>,
        db: Arc<Database>,
        cache_dir: PathBuf,
        app_handle: AppHandle,
    ) {
        let _ = db.with_conn(downloads::reset_interrupted_running_jobs);

        tauri::async_runtime::spawn(async move {
            loop {
                if manager.is_paused() {
                    manager.wake.notified().await;
                    continue;
                }

                let next_job = match db.with_conn(downloads::claim_next_queued_job) {
                    Ok(job) => job,
                    Err(err) => {
                        warn!(error = %err, "Failed to claim download job");
                        manager.wake.notified().await;
                        continue;
                    }
                };

                let Some(job) = next_job else {
                    manager.wake.notified().await;
                    continue;
                };

                emit_update(Some(&app_handle));

                let Some(ref game_id) = job.game_id else {
                    let _ = db.with_conn(|conn| {
                        downloads::fail_job(conn, &job.id, "Download job missing target game ID")
                    });
                    emit_update(Some(&app_handle));
                    continue;
                };

                let _ = db.with_conn(|conn| downloads::update_job_progress(conn, &job.id, 0.35));
                emit_update(Some(&app_handle));

                match metadata::auto_fetch_and_apply_metadata(&db, &cache_dir, game_id).await {
                    Ok(_) => {
                        let _ = db.with_conn(|conn| downloads::complete_job(conn, &job.id));
                        info!(job_id = %job.id, game_id = %game_id, "Metadata & artwork download completed");
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        let _ = db.with_conn(|conn| downloads::fail_job(conn, &job.id, &msg));
                        warn!(job_id = %job.id, error = %msg, "Metadata download failed");
                    }
                }

                emit_update(Some(&app_handle));
            }
        });
    }
}

fn emit_update(app_handle: Option<&AppHandle>) {
    if let Some(handle) = app_handle {
        let _ = handle.emit("liquora://downloads-updated", ());
    }
}
