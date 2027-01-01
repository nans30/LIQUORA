use serde::{Deserialize, Serialize};

use crate::models::achievement::AchievementRecord;
use crate::models::game::GameCardItem;
use crate::models::profile::UserProfile;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapDayCell {
    pub date: String,
    pub seconds: i64,
    pub sessions_count: i64,
    pub level: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MostPlayedGameItem {
    pub game_id: String,
    pub title: String,
    pub platform: String,
    pub cover_path: Option<String>,
    pub local_playtime_seconds: i64,
    pub platform_playtime_seconds: i64,
    pub total_playtime_seconds: i64,
    pub sessions_count: i64,
    pub last_played_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenreStatItem {
    pub genre: String,
    pub game_count: i64,
    pub playtime_seconds: i64,
    pub share_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyGamingReport {
    pub month_key: String,
    pub month_label: String,
    pub playtime_seconds: i64,
    pub previous_month_seconds: i64,
    pub delta_percent: Option<f64>,
    pub sessions_count: i64,
    pub unique_games_played: i64,
    pub achievements_unlocked: i64,
    pub active_days: i64,
    pub top_game_id: Option<String>,
    pub top_game_title: Option<String>,
    pub top_game_seconds: i64,
    pub busiest_day_date: Option<String>,
    pub busiest_day_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GamingStatisticsOverview {
    pub total_games: i64,
    pub installed_games: i64,
    pub total_playtime_seconds: i64,
    pub local_playtime_seconds: i64,
    pub platform_playtime_seconds: i64,
    pub total_achievements: i64,
    pub unlocked_achievements: i64,
    pub completion_rate_percent: f64,
    pub perfect_games_count: i64,
    pub longest_session_seconds: i64,
    pub longest_session_game_id: Option<String>,
    pub longest_session_game_title: Option<String>,
    pub longest_session_date: Option<String>,
    pub current_streak_days: i64,
    pub best_streak_days: i64,
    pub active_days_last_year: i64,
    pub heatmap_days: Vec<HeatmapDayCell>,
    pub most_played_games: Vec<MostPlayedGameItem>,
    pub favorite_genres: Vec<GenreStatItem>,
    pub monthly_report: MonthlyGamingReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RewindTopGame {
    pub game_id: String,
    pub title: String,
    pub platform: String,
    pub cover_path: Option<String>,
    pub banner_path: Option<String>,
    pub playtime_seconds: i64,
    pub sessions_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RewindMonthPoint {
    pub month: u32,
    pub label: String,
    pub playtime_seconds: i64,
    pub sessions_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnualRewindReport {
    pub year: i32,
    pub available_years: Vec<i32>,
    pub total_playtime_seconds: i64,
    pub total_sessions: i64,
    pub unique_games_played: i64,
    pub new_games_added: i64,
    pub achievements_unlocked: i64,
    pub xp_earned: i64,
    pub perfect_games_earned: i64,
    pub active_days_count: i64,
    pub longest_streak_days: i64,
    pub longest_session_seconds: i64,
    pub longest_session_game_title: Option<String>,
    pub busiest_month_label: Option<String>,
    pub busiest_month_seconds: i64,
    pub top_game: Option<RewindTopGame>,
    pub top_games: Vec<RewindTopGame>,
    pub top_genres: Vec<GenreStatItem>,
    pub rarest_trophy: Option<AchievementRecord>,
    pub monthly_breakdown: Vec<RewindMonthPoint>,
    pub gamer_archetype: String,
    pub archetype_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassportOverview {
    pub profile: UserProfile,
    pub xp_into_current_level: i64,
    pub xp_for_next_level: i64,
    pub total_games: i64,
    pub total_playtime_seconds: i64,
    pub unlocked_achievements: i64,
    pub total_achievements: i64,
    pub completion_rate_percent: f64,
    pub perfect_games_count: i64,
    pub current_streak_days: i64,
    pub best_streak_days: i64,
    pub favorite_genre: Option<String>,
    pub showcased_trophies: Vec<AchievementRecord>,
    pub rare_trophies: Vec<AchievementRecord>,
    pub favorite_games: Vec<GameCardItem>,
}
