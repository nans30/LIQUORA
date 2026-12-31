use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EmulatorProfile {
    pub id: String,
    pub name: String,
    pub executable_path: String,
    pub default_args_template: String,
    pub rom_extensions: Vec<String>,
    pub working_dir: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEmulatorProfileInput {
    pub name: String,
    pub executable_path: String,
    pub default_args_template: Option<String>,
    pub rom_extensions: Vec<String>,
    pub working_dir: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEmulatorProfileInput {
    pub id: String,
    pub name: String,
    pub executable_path: String,
    pub default_args_template: String,
    pub rom_extensions: Vec<String>,
    pub working_dir: Option<String>,
}
