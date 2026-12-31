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

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGameInput {
    pub title: String,
    pub platform: String,
    pub platform_app_id: Option<String>,
    pub executable_path: Option<String>,
    pub install_dir: Option<String>,
    pub launch_args: Option<String>,
}
