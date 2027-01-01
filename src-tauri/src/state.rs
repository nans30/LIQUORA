use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use directories::ProjectDirs;
use tracing::info;

use crate::db::queries::sessions;
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::models::playtime::RecoveredSessionsReport;
use crate::services::desktop::{is_portable_mode_active, DiscordRpcManager};
use crate::services::download_manager::DownloadManager;
use crate::services::playtime_tracker::PlaytimeTracker;
use crate::services::watcher::DirectoryWatcher;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub log_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub database_file: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> AppResult<Self> {
        let (data_dir, cache_dir) = if is_portable_mode_active() {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(PathBuf::from))
                .unwrap_or_else(|| PathBuf::from("."));
            let portable_root = exe_dir.join("data");
            (portable_root.clone(), portable_root.join("cache"))
        } else {
            let project_dirs = ProjectDirs::from("app", "liquora", "LIQUORA").ok_or_else(|| {
                AppError::Internal("unable to resolve platform application directories".to_string())
            })?;
            (
                project_dirs.data_dir().to_path_buf(),
                project_dirs.cache_dir().to_path_buf(),
            )
        };

        let log_dir = data_dir.join("logs");
        let database_file = data_dir.join("liquora.db");

        Ok(Self {
            data_dir,
            log_dir,
            cache_dir,
            database_file,
        })
    }
}

pub struct AppState {
    pub db: Arc<Database>,
    pub paths: AppPaths,
    pub watcher: DirectoryWatcher,
    pub playtime_tracker: Arc<PlaytimeTracker>,
    pub download_manager: Arc<DownloadManager>,
    pub discord_rpc: Arc<DiscordRpcManager>,
    pub recovered_on_boot: RecoveredSessionsReport,
    pub started_at: Instant,
    pub startup_ms: u64,
}

impl AppState {
    pub fn initialize() -> AppResult<Self> {
        let started_at = Instant::now();
        let paths = AppPaths::resolve()?;
        crate::logging::init_logging(&paths.log_dir);
        std::fs::create_dir_all(&paths.cache_dir)?;

        let db = Arc::new(Database::open_file(&paths.database_file)?);
        let recovered_on_boot = db.with_conn(sessions::recover_orphaned_sessions)?;
        if recovered_on_boot.recovered_count > 0 {
            info!(
                recovered = recovered_on_boot.recovered_count,
                seconds = recovered_on_boot.total_recovered_seconds,
                "Recovered orphaned playtime sessions after previous crash"
            );
        }

        // Fast local backfill & cleanup of Steam multi-account ownership on boot (<5ms, 100% offline)
        let steam_owners = crate::services::platforms::steam::build_steam_app_account_owners();
        let _ = db.with_conn(|conn| {
            // Remove uninstalled entries that belonged solely to deleted/orphaned Steam userdata folders
            let _ = conn.execute(
                "DELETE FROM games WHERE platform = 'steam' AND status = 'uninstalled' AND account_owner LIKE 'Steam #%'",
                [],
            );
            let _ = conn.execute(
                "UPDATE games SET account_owner = NULL WHERE platform = 'steam' AND account_owner LIKE '%Steam #%'",
                [],
            );
            for (app_id, (_, owner_label)) in &steam_owners {
                let _ = conn.execute(
                    "UPDATE games SET account_owner = ?1 WHERE platform = 'steam' AND platform_app_id = ?2",
                    rusqlite::params![owner_label, app_id],
                );
            }
            Ok(())
        });

        let startup_ms = started_at.elapsed().as_millis() as u64;

        Ok(Self {
            db,
            paths,
            watcher: DirectoryWatcher::new(),
            playtime_tracker: Arc::new(PlaytimeTracker::new()),
            download_manager: Arc::new(DownloadManager::new()),
            discord_rpc: Arc::new(DiscordRpcManager::new()),
            recovered_on_boot,
            started_at,
            startup_ms,
        })
    }

    pub fn uptime_ms(&self) -> u64 {
        self.started_at.elapsed().as_millis() as u64
    }
}
