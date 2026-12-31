pub mod commands;
pub mod db;
pub mod error;
pub mod logging;
pub mod models;
pub mod services;
pub mod state;

use tauri::Manager;
use tracing::{error, info};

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
        ])
        .run(tauri::generate_context!())
        .expect("error while running LIQUORA desktop application");
}
