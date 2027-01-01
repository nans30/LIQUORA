use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameRecord {
    pub id: String,
    pub title: String,
    pub sort_title: String,
    pub platform: String,
    pub platform_app_id: Option<String>,
    pub executable_path: Option<String>,
    pub install_dir: Option<String>,
    pub launch_args: Option<String>,
    pub status: String,
    pub local_playtime_seconds: i64,
    pub platform_playtime_seconds: i64,
    pub last_played_at: Option<String>,
    pub is_favorite: bool,
    pub is_hidden: bool,
    pub added_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameCardItem {
    pub id: String,
    pub title: String,
    pub platform: String,
    pub platform_app_id: Option<String>,
    #[serde(default)]
    pub account_owner: Option<String>,
    pub status: String,
    pub release_year: Option<i64>,
    pub genres: Vec<String>,
    pub developer: Option<String>,
    pub local_playtime_seconds: i64,
    pub platform_playtime_seconds: i64,
    pub total_playtime_seconds: i64,
    pub last_played_at: Option<String>,
    pub is_favorite: bool,
    pub is_hidden: bool,
    pub added_at: String,
    pub cover_path: Option<String>,
    pub banner_path: Option<String>,
    pub logo_path: Option<String>,
    pub executable_path: Option<String>,
    pub install_dir: Option<String>,
    pub collection_ids: Vec<String>,
    pub achievements_unlocked: i64,
    pub achievements_total: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameMediaItem {
    pub id: String,
    pub game_id: String,
    pub kind: String,
    pub source: String,
    pub file_path: Option<String>,
    pub remote_url: Option<String>,
    pub is_primary: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RequirementSpec {
    pub os: Option<String>,
    pub processor: Option<String>,
    pub memory: Option<String>,
    pub graphics: Option<String>,
    pub storage: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SystemRequirements {
    pub minimum: Option<RequirementSpec>,
    pub recommended: Option<RequirementSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameDetail {
    pub id: String,
    pub title: String,
    pub platform: String,
    pub platform_app_id: Option<String>,
    #[serde(default)]
    pub account_owner: Option<String>,
    pub executable_path: Option<String>,
    pub install_dir: Option<String>,
    pub launch_args: Option<String>,
    pub working_dir: Option<String>,
    pub emulator_profile_id: Option<String>,
    pub rom_path: Option<String>,
    pub launch_uri: Option<String>,
    pub status: String,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub release_year: Option<i64>,
    pub genres: Vec<String>,
    pub system_requirements: Option<SystemRequirements>,
    pub game_size_bytes: i64,
    pub game_version: Option<String>,
    pub save_game_dir: Option<String>,
    pub personal_notes: String,
    pub local_playtime_seconds: i64,
    pub platform_playtime_seconds: i64,
    pub total_playtime_seconds: i64,
    pub last_played_at: Option<String>,
    pub is_favorite: bool,
    pub is_hidden: bool,
    pub added_at: String,
    pub updated_at: String,
    pub cover_path: Option<String>,
    pub banner_path: Option<String>,
    pub logo_path: Option<String>,
    pub media: Vec<GameMediaItem>,
    pub collection_ids: Vec<String>,
    pub achievements_unlocked: i64,
    pub achievements_total: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryQueryInput {
    pub search: Option<String>,
    pub platform: Option<String>,
    pub genre: Option<String>,
    pub year: Option<i64>,
    pub status: Option<String>,
    pub favorites_only: Option<bool>,
    pub hidden_only: Option<bool>,
    pub collection_id: Option<String>,
    pub sort_by: Option<String>,
    pub sort_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFilterOptions {
    pub platforms: Vec<String>,
    pub genres: Vec<String>,
    pub years: Vec<i64>,
    pub statuses: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGameInput {
    pub title: String,
    pub platform: String,
    pub platform_app_id: Option<String>,
    pub executable_path: Option<String>,
    pub install_dir: Option<String>,
    pub launch_args: Option<String>,
    pub emulator_profile_id: Option<String>,
    pub rom_path: Option<String>,
    pub launch_uri: Option<String>,
    pub game_size_bytes: Option<i64>,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub release_year: Option<i64>,
    pub genres: Option<Vec<String>>,
    pub game_version: Option<String>,
    pub save_game_dir: Option<String>,
    pub cover_path: Option<String>,
    pub banner_path: Option<String>,
    pub logo_path: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGameInput {
    pub id: String,
    pub title: String,
    pub platform: String,
    pub platform_app_id: Option<String>,
    pub executable_path: Option<String>,
    pub install_dir: Option<String>,
    pub launch_args: Option<String>,
    pub working_dir: Option<String>,
    pub emulator_profile_id: Option<String>,
    pub rom_path: Option<String>,
    pub launch_uri: Option<String>,
    pub status: String,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub release_year: Option<i64>,
    pub genres: Vec<String>,
    pub system_requirements: Option<SystemRequirements>,
    pub game_size_bytes: Option<i64>,
    pub game_version: Option<String>,
    pub save_game_dir: Option<String>,
    pub personal_notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertMediaInput {
    pub game_id: String,
    pub kind: String,
    pub file_path: Option<String>,
    pub remote_url: Option<String>,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResult {
    pub game_id: String,
    pub launched: bool,
    pub process_id: Option<u32>,
    pub message: String,
}
