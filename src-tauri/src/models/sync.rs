use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSyncConfigInput {
    pub supabase_url: String,
    pub supabase_anon_key: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSyncStatus {
    pub enabled: bool,
    pub configured: bool,
    pub supabase_url: String,
    pub has_anon_key: bool,
    pub authenticated: bool,
    pub user_email: Option<String>,
    pub user_id: Option<String>,
    pub last_sync_at: Option<String>,
    pub last_sync_direction: Option<String>,
    pub last_sync_summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncryptedSyncEnvelope {
    pub version: u32,
    pub algorithm: String,
    pub kdf_iterations: u32,
    pub salt_b64: String,
    pub nonce_b64: String,
    pub ciphertext_b64: String,
    pub payload_sha256: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncPushReport {
    pub synced_at: String,
    pub payload_bytes: usize,
    pub encrypted_bytes: usize,
    pub payload_sha256: String,
    pub destination: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncPullReport {
    pub synced_at: String,
    pub payload_sha256: String,
    pub games_imported: usize,
    pub games_skipped: usize,
    pub collections_imported: usize,
    pub achievements_imported: usize,
    pub unlocks_imported: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSaveEntry {
    pub object_path: String,
    pub name: String,
    pub size_bytes: u64,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InkOverlayStatus {
    pub visible: bool,
    pub shortcut: String,
}
