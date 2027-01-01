use serde::{Deserialize, Serialize};

fn default_installed_status() -> String {
    "installed".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlatformDetectedGame {
    pub title: String,
    pub platform: String,
    pub platform_app_id: String,
    pub install_dir: String,
    pub executable_path: Option<String>,
    pub launch_uri: Option<String>,
    pub size_bytes: i64,
    pub game_version: Option<String>,
    #[serde(default = "default_installed_status")]
    pub status: String,
    #[serde(default)]
    pub platform_playtime_seconds: i64,
    #[serde(default)]
    pub account_owner: Option<String>,
    pub already_imported: bool,
    pub duplicate_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlatformStatusSummary {
    pub platform: String,
    pub label: String,
    pub detected_launcher: bool,
    pub games_found: usize,
    pub new_games: usize,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformDetectionReport {
    pub platforms: Vec<PlatformStatusSummary>,
    pub games: Vec<PlatformDetectedGame>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPlatformGameInput {
    pub title: String,
    pub platform: String,
    pub platform_app_id: String,
    pub install_dir: String,
    pub executable_path: Option<String>,
    pub launch_uri: Option<String>,
    pub size_bytes: i64,
    pub game_version: Option<String>,
    #[serde(default = "default_installed_status")]
    pub status: String,
    #[serde(default)]
    pub platform_playtime_seconds: i64,
    #[serde(default)]
    pub account_owner: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SteamIntegrationConfig {
    pub steam_id: String,
    pub has_api_key: bool,
    #[serde(default)]
    pub detected_local_steam_id: Option<String>,
    #[serde(default)]
    pub detected_local_persona: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSteamIntegrationInput {
    pub steam_id: String,
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SteamPlaytimeSyncReport {
    pub owned_games_fetched: usize,
    pub matched_local_games: usize,
    pub updated_games: usize,
    pub total_platform_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OneClickSyncReport {
    pub installed_imported: usize,
    pub uninstalled_imported: usize,
    pub queued_for_enrichment: usize,
    pub total_library_games: usize,
}
