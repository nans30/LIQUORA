use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub language: String,
    pub sidebar_collapsed: bool,
    pub reduced_motion: bool,
    pub notification_position: String,
    pub achievement_sound: bool,
    pub ink_memory_enabled: bool,
    pub auto_backup_saves: bool,
    pub auto_start_windows: bool,
    pub background_tracking: bool,
    pub portable_mode: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            sidebar_collapsed: false,
            reduced_motion: false,
            notification_position: "bottom-right".to_string(),
            achievement_sound: true,
            ink_memory_enabled: true,
            auto_backup_saves: true,
            auto_start_windows: false,
            background_tracking: true,
            portable_mode: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingInput {
    pub key: String,
    pub value: serde_json::Value,
}
