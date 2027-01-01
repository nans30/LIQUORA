use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementRecord {
    pub id: String,
    pub game_id: String,
    pub game_title: String,
    pub game_platform: String,
    pub external_key: String,
    pub source: String,
    pub name: String,
    pub description: String,
    pub icon_unlocked_path: Option<String>,
    pub icon_locked_path: Option<String>,
    pub global_unlock_percent: Option<f64>,
    pub rarity_tier: String,
    pub xp_value: i64,
    pub is_hidden: bool,
    pub max_progress: i64,
    pub current_progress: i64,
    pub unlocked: bool,
    pub unlocked_at: Option<String>,
    pub screenshot_path: Option<String>,
    pub is_showcased: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAchievementSummary {
    pub game_id: String,
    pub game_title: String,
    pub platform: String,
    pub unlocked_count: i64,
    pub total_count: i64,
    pub completion_percent: f64,
    pub is_perfect_game: bool,
    pub has_inko_trophy: bool,
    pub earned_xp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementOverview {
    pub total_achievements: i64,
    pub unlocked_achievements: i64,
    pub completion_percent: f64,
    pub total_xp: i64,
    pub profile_level: i64,
    pub perfect_games_count: i64,
    pub rare_unlocked_count: i64,
    pub official_unlocked_count: i64,
    pub local_unlocked_count: i64,
    pub perfect_games: Vec<GameAchievementSummary>,
    pub showcased: Vec<AchievementRecord>,
    pub recent_unlocks: Vec<AchievementRecord>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementQueryInput {
    pub search: Option<String>,
    pub game_id: Option<String>,
    pub source: Option<String>,
    pub rarity: Option<String>,
    pub status: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLocalAchievementInput {
    pub game_id: String,
    pub external_key: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub is_hidden: Option<bool>,
    pub max_progress: Option<i64>,
    pub unlock_now: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAchievementProgressInput {
    pub achievement_id: String,
    pub current_progress: i64,
    pub unlock: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementUnlockedEvent {
    pub achievement_id: String,
    pub game_id: String,
    pub game_title: String,
    pub name: String,
    pub description: String,
    pub source: String,
    pub rarity_tier: String,
    pub xp_value: i64,
    pub unlocked_at: String,
    pub screenshot_path: Option<String>,
    pub is_inko_perfect: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamAchievementSyncReport {
    pub game_id: String,
    pub schema_count: usize,
    pub percentages_updated: usize,
    pub newly_unlocked: usize,
    pub inko_awarded: bool,
    pub used_cache: bool,
    pub unlocked_events: Vec<AchievementUnlockedEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPluginMatch {
    pub kind: String,
    pub json_path: Option<String>,
    pub ini_section: Option<String>,
    pub ini_key: Option<String>,
    pub contains_text: Option<String>,
    pub equals_value: Option<String>,
    pub min_number: Option<f64>,
    pub relative_file: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPluginRule {
    pub external_key: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub is_hidden: bool,
    #[serde(default = "default_max_progress")]
    pub max_progress: i64,
    pub match_rule: LocalPluginMatch,
}

fn default_max_progress() -> i64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub author: String,
    pub game_id: Option<String>,
    pub game_title_contains: Option<String>,
    pub executable_name: Option<String>,
    pub target_file: String,
    pub rules: Vec<LocalPluginRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub entry_path: String,
    pub enabled: bool,
    pub rules_count: usize,
    pub target_file: String,
    pub game_match_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPluginScanReport {
    pub plugins_evaluated: usize,
    pub achievements_registered: usize,
    pub newly_unlocked: usize,
    pub progress_updated: usize,
    pub inko_awarded: usize,
    pub unlocked_events: Vec<AchievementUnlockedEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedAchievementItem {
    pub game_id: String,
    pub game_title: String,
    pub game_platform: String,
    pub platform_app_id: Option<String>,
    pub external_key: String,
    pub source: String,
    pub name: String,
    pub description: String,
    pub global_unlock_percent: Option<f64>,
    pub rarity_tier: String,
    pub xp_value: i64,
    pub is_hidden: bool,
    pub max_progress: i64,
    pub current_progress: i64,
    pub unlocked: bool,
    pub unlocked_at: Option<String>,
    pub is_showcased: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementExportBundle {
    pub format: String,
    pub schema_version: u32,
    pub exported_at: String,
    pub items: Vec<ExportedAchievementItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementImportReport {
    pub imported_definitions: usize,
    pub imported_unlocks: usize,
    pub skipped_duplicates: usize,
    pub unmatched_games: usize,
}
