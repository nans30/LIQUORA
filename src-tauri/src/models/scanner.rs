use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ScanDirectory {
    pub id: String,
    pub path: String,
    pub platform_hint: String,
    pub recursive: bool,
    pub enabled: bool,
    pub last_scanned_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddScanDirectoryInput {
    pub path: String,
    pub platform_hint: Option<String>,
    pub recursive: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DetectedGameCandidate {
    pub suggested_title: String,
    pub executable_path: String,
    pub install_dir: String,
    pub platform: String,
    pub size_bytes: i64,
    pub already_imported: bool,
    pub duplicate_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCandidateInput {
    pub title: String,
    pub executable_path: String,
    pub install_dir: String,
    pub platform: String,
    pub size_bytes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub imported_count: usize,
    pub skipped_duplicates: usize,
    pub errors: Vec<String>,
    pub imported_game_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerificationReport {
    pub checked_count: usize,
    pub installed_count: usize,
    pub newly_missing_count: usize,
    pub restored_count: usize,
    pub missing_titles: Vec<String>,
}
