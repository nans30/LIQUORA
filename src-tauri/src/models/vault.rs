use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveBackupRecord {
    pub id: String,
    pub game_id: String,
    pub game_title: String,
    pub platform: String,
    pub label: String,
    pub archive_path: String,
    pub sha256: String,
    pub size_bytes: i64,
    pub created_at: String,
    pub archive_exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultGameEntry {
    pub game_id: String,
    pub title: String,
    pub platform: String,
    pub save_game_dir: Option<String>,
    pub backup_count: i64,
    pub total_backup_bytes: i64,
    pub latest_backup_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultOverview {
    pub vault_dir: String,
    pub total_backups: i64,
    pub total_size_bytes: i64,
    pub protected_games_count: i64,
    pub games: Vec<VaultGameEntry>,
    pub backups: Vec<SaveBackupRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedSavePathCandidate {
    pub path: String,
    pub source: String,
    pub exists: bool,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupVerifyResult {
    pub backup_id: String,
    pub valid: bool,
    pub expected_sha256: String,
    pub actual_sha256: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreBackupReport {
    pub restored_backup_id: String,
    pub target_dir: String,
    pub restored_files_count: usize,
    pub safety_snapshot_id: Option<String>,
    pub safety_snapshot_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryBackupExportReport {
    pub file_path: String,
    pub games_count: usize,
    pub collections_count: usize,
    pub emulators_count: usize,
    pub achievements_count: usize,
    pub bytes_written: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryBackupImportReport {
    pub games_imported: usize,
    pub games_skipped: usize,
    pub collections_imported: usize,
    pub emulators_imported: usize,
    pub scan_dirs_imported: usize,
    pub achievements_imported: usize,
    pub unlocks_imported: usize,
}
