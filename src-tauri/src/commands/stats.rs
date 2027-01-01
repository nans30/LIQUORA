use tauri::State;

use crate::db::queries::{rewind_passport, statistics};
use crate::error::AppResult;
use crate::models::stats::{AnnualRewindReport, GamingStatisticsOverview, PassportOverview};
use crate::state::AppState;

#[tauri::command]
pub fn get_gaming_statistics_overview(
    state: State<'_, AppState>,
) -> AppResult<GamingStatisticsOverview> {
    state
        .db
        .with_conn(statistics::get_gaming_statistics_overview)
}

#[tauri::command]
pub fn get_annual_rewind(
    state: State<'_, AppState>,
    year: Option<i32>,
) -> AppResult<AnnualRewindReport> {
    state
        .db
        .with_conn(|conn| rewind_passport::get_annual_rewind(conn, year))
}

#[tauri::command]
pub fn get_passport_overview(state: State<'_, AppState>) -> AppResult<PassportOverview> {
    state.db.with_conn(rewind_passport::get_passport_overview)
}
