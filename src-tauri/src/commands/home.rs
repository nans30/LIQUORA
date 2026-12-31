use tauri::State;

use crate::db::queries::games;
use crate::error::AppResult;
use crate::models::home::HomeFeed;
use crate::state::AppState;

#[tauri::command]
pub fn get_home_feed(state: State<'_, AppState>) -> AppResult<HomeFeed> {
    state.db.with_conn(games::get_home_feed)
}
