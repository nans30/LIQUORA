use serde::{Deserialize, Serialize};

use super::game::GameCardItem;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DailyPlaytimePoint {
    pub date: String,
    pub day_label: String,
    pub seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecentAchievementItem {
    pub id: String,
    pub game_id: String,
    pub game_title: String,
    pub name: String,
    pub description: String,
    pub rarity_tier: String,
    pub xp_value: i64,
    pub unlocked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeFeed {
    pub featured: Option<GameCardItem>,
    pub continue_playing: Vec<GameCardItem>,
    pub recently_played: Vec<GameCardItem>,
    pub favorite_games: Vec<GameCardItem>,
    pub recently_added: Vec<GameCardItem>,
    pub weekly_playtime: Vec<DailyPlaytimePoint>,
    pub weekly_total_seconds: i64,
    pub recent_achievements: Vec<RecentAchievementItem>,
}
