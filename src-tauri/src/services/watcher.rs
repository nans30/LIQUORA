use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tracing::{info, warn};

use crate::models::scanner::ScanDirectory;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanDirChangedEvent {
    pub path: String,
    pub kind: String,
}

pub struct DirectoryWatcher {
    watcher: Mutex<Option<RecommendedWatcher>>,
}

impl Default for DirectoryWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl DirectoryWatcher {
    pub fn new() -> Self {
        Self {
            watcher: Mutex::new(None),
        }
    }

    pub fn sync_watches(&self, app_handle: AppHandle, directories: &[ScanDirectory]) {
        let enabled_dirs: Vec<(PathBuf, bool)> = directories
            .iter()
            .filter(|d| d.enabled)
            .map(|d| (PathBuf::from(&d.path), d.recursive))
            .filter(|(p, _)| p.exists() && p.is_dir())
            .collect();

        let Ok(mut guard) = self.watcher.lock() else {
            return;
        };

        // Drop previous watcher cleanly before creating a fresh one
        *guard = None;

        if enabled_dirs.is_empty() {
            return;
        }

        let last_emit = Arc::new(Mutex::new(
            Instant::now()
                .checked_sub(Duration::from_secs(10))
                .unwrap_or_else(Instant::now),
        ));
        let emit_guard = Arc::clone(&last_emit);

        let created = notify::recommended_watcher(move |res: notify::Result<Event>| {
            let Ok(event) = res else {
                return;
            };
            let interesting = matches!(
                event.kind,
                EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(_)
            );
            if !interesting {
                return;
            }

            let should_emit = emit_guard
                .lock()
                .map(|mut ts| {
                    if ts.elapsed() >= Duration::from_millis(1500) {
                        *ts = Instant::now();
                        true
                    } else {
                        false
                    }
                })
                .unwrap_or(false);

            if !should_emit {
                return;
            }

            let changed_path = event
                .paths
                .first()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            let kind = format!("{:?}", event.kind);
            let _ = app_handle.emit(
                "liquora://scan-dir-changed",
                ScanDirChangedEvent {
                    path: changed_path,
                    kind,
                },
            );
        });

        match created {
            Ok(mut watcher) => {
                for (path, recursive) in enabled_dirs {
                    let mode = if recursive {
                        RecursiveMode::Recursive
                    } else {
                        RecursiveMode::NonRecursive
                    };
                    if let Err(err) = watcher.watch(&path, mode) {
                        warn!(path = %path.display(), error = %err, "Failed to watch scan directory");
                    } else {
                        info!(path = %path.display(), recursive = recursive, "Watching scan directory");
                    }
                }
                *guard = Some(watcher);
            }
            Err(err) => {
                warn!(error = %err, "Failed to initialize notify filesystem watcher");
            }
        }
    }
}
