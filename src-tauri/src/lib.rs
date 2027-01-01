pub mod commands;
pub mod db;
pub mod error;
pub mod logging;
pub mod models;
pub mod services;
pub mod state;

use std::sync::Arc;

use tauri::Manager;
use tracing::{error, info};

use crate::db::queries::scan_dirs;
use crate::services::download_manager::DownloadManager;
use crate::services::playtime_tracker::PlaytimeTracker;
use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = match AppState::initialize() {
        Ok(state) => {
            info!(
                startup_ms = state.startup_ms,
                db = %state.paths.database_file.display(),
                "LIQUORA core ready"
            );
            state
        }
        Err(err) => {
            error!(error = %err, "Failed to initialize LIQUORA core");
            eprintln!("Fatal LIQUORA startup error: {err}");
            std::process::exit(1);
        }
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title("LIQUORA");
            }
            let state = app.state::<AppState>();
            if let Ok(dirs) = state.db.with_conn(scan_dirs::list_scan_directories) {
                state.watcher.sync_watches(app.handle().clone(), &dirs);
            }
            PlaytimeTracker::spawn_background_loop(
                Arc::clone(&state.playtime_tracker),
                Arc::clone(&state.db),
                app.handle().clone(),
            );
            DownloadManager::spawn_worker(
                Arc::clone(&state.download_manager),
                Arc::clone(&state.db),
                state.paths.cache_dir.clone(),
                app.handle().clone(),
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap::get_app_bootstrap,
            commands::bootstrap::get_system_health,
            commands::bootstrap::get_library_summary,
            commands::settings::get_settings,
            commands::settings::update_setting,
            commands::profile::get_profile,
            commands::profile::update_profile,
            commands::home::get_home_feed,
            commands::games::list_games,
            commands::games::get_library_filters,
            commands::games::get_game_detail,
            commands::games::create_game,
            commands::games::update_game,
            commands::games::update_game_notes,
            commands::games::toggle_game_favorite,
            commands::games::toggle_game_hidden,
            commands::games::delete_game,
            commands::games::upsert_game_media,
            commands::games::delete_game_media,
            commands::games::launch_game,
            commands::games::open_path_in_explorer,
            commands::collections::list_collections,
            commands::collections::create_collection,
            commands::collections::rename_collection,
            commands::collections::delete_collection,
            commands::collections::set_game_collections,
            commands::scanner::list_scan_directories,
            commands::scanner::add_scan_directory,
            commands::scanner::toggle_scan_directory,
            commands::scanner::delete_scan_directory,
            commands::scanner::scan_single_directory,
            commands::scanner::scan_all_directories,
            commands::scanner::import_detected_games,
            commands::scanner::import_executable_paths,
            commands::scanner::verify_library_installations,
            commands::emulators::list_emulator_profiles,
            commands::emulators::create_emulator_profile,
            commands::emulators::update_emulator_profile,
            commands::emulators::delete_emulator_profile,
            commands::playtime::get_active_sessions,
            commands::playtime::get_boot_recovery_report,
            commands::playtime::list_game_sessions,
            commands::playtime::list_recent_sessions,
            commands::playtime::get_playtime_analytics,
            commands::playtime::import_platform_playtime,
            commands::playtime::stop_tracked_session,
            commands::platforms::detect_installed_platforms,
            commands::platforms::import_platform_games,
            commands::platforms::get_steam_integration_config,
            commands::platforms::save_steam_integration_config,
            commands::platforms::sync_official_steam_playtime,
            commands::metadata::get_metadata_providers_config,
            commands::metadata::save_metadata_providers_config,
            commands::metadata::clear_artwork_cache,
            commands::metadata::search_metadata,
            commands::metadata::apply_manual_match,
            commands::metadata::get_downloads_overview,
            commands::metadata::enqueue_game_metadata_download,
            commands::metadata::enqueue_missing_metadata_batch,
            commands::metadata::pause_downloads_queue,
            commands::metadata::resume_downloads_queue,
            commands::metadata::pause_download_job,
            commands::metadata::resume_download_job,
            commands::metadata::cancel_download_job,
            commands::metadata::retry_download_job,
            commands::metadata::clear_download_history,
            commands::achievements::get_achievement_overview,
            commands::achievements::list_achievements,
            commands::achievements::get_game_achievement_summary,
            commands::achievements::create_local_achievement,
            commands::achievements::update_achievement_progress,
            commands::achievements::delete_local_achievement,
            commands::achievements::toggle_achievement_showcase,
            commands::achievements::sync_steam_achievements,
            commands::achievements::list_local_achievement_plugins,
            commands::achievements::install_local_achievement_plugin,
            commands::achievements::toggle_local_achievement_plugin,
            commands::achievements::delete_local_achievement_plugin,
            commands::achievements::scan_local_achievements,
            commands::achievements::export_achievements_json,
            commands::achievements::export_achievements_to_file,
            commands::achievements::import_achievements_json,
            commands::achievements::import_achievements_from_file,
            commands::stats::get_gaming_statistics_overview,
            commands::stats::get_annual_rewind,
            commands::stats::get_passport_overview,
            commands::vault::get_vault_overview,
            commands::vault::resolve_game_save_paths,
            commands::vault::set_game_save_dir,
            commands::vault::create_save_backup,
            commands::vault::verify_save_backup,
            commands::vault::restore_save_backup,
            commands::vault::delete_save_backup,
            commands::vault::export_full_library,
            commands::vault::import_full_library,
        ])
        .run(tauri::generate_context!())
        .expect("error while running LIQUORA desktop application");
}
