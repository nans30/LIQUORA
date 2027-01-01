use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePalette {
    pub bg_main: String,
    pub bg_secondary: String,
    pub bg_card: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub accent_cyan: String,
    pub accent_purple: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeDefinition {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub built_in: bool,
    pub palette: ThemePalette,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopPluginRecord {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub kind: String,
    pub entry_path: String,
    pub enabled: bool,
    pub sandbox_mode: String,
    pub installed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopOverview {
    pub plugins_dir: String,
    pub active_theme_id: String,
    pub themes: Vec<ThemeDefinition>,
    pub plugins: Vec<WorkshopPluginRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InkHuntChallenge {
    pub id: String,
    pub week_key: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub current_value: i64,
    pub target_value: i64,
    pub unit: String,
    pub xp_reward: i64,
    pub completed: bool,
    pub claimed: bool,
    pub claimed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InkHuntOverview {
    pub week_key: String,
    pub week_start_date: String,
    pub week_end_date: String,
    pub completed_count: usize,
    pub claimed_count: usize,
    pub total_count: usize,
    pub weekly_xp_earned: i64,
    pub total_hunt_xp_all_time: i64,
    pub challenges: Vec<InkHuntChallenge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopIntegrationStatus {
    pub auto_start_enabled: bool,
    pub portable_active: bool,
    pub portable_flag_path: String,
    pub discord_rpc_enabled: bool,
    pub discord_connected: bool,
    pub minimize_to_tray: bool,
    pub tray_active: bool,
}
