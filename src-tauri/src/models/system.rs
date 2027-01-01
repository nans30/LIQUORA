use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SystemHealth {
    pub app_version: String,
    pub database_path: String,
    pub database_size_bytes: u64,
    pub schema_version: i64,
    pub journal_mode: String,
    pub startup_ms: u64,
    pub uptime_ms: u64,
    pub process_memory_bytes: u64,
    pub table_count: i64,
    pub platform_os: String,
    pub offline_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySummary {
    pub total_games: i64,
    pub installed_games: i64,
    pub favorite_games: i64,
    pub total_collections: i64,
    pub total_playtime_seconds: i64,
    pub total_achievements_unlocked: i64,
    pub total_save_backups: i64,
    pub scan_directory_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppBootstrap {
    pub health: SystemHealth,
    pub settings: super::settings::AppSettings,
    pub profile: super::profile::UserProfile,
    pub summary: LibrarySummary,
}
