use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MetadataSearchCandidate {
    pub provider: String,
    pub external_id: String,
    pub title: String,
    pub release_year: Option<i64>,
    pub thumbnail_url: Option<String>,
    pub subtitle: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameMetadataPayload {
    pub provider: String,
    pub external_id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub release_year: Option<i64>,
    pub genres: Vec<String>,
    pub save_game_dir: Option<String>,
    pub cover_url: Option<String>,
    pub banner_url: Option<String>,
    pub logo_url: Option<String>,
    pub screenshot_urls: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MetadataProvidersConfig {
    pub has_steamgriddb_key: bool,
    pub has_rawg_key: bool,
    pub has_igdb_credentials: bool,
    pub artwork_cache_bytes: u64,
    pub artwork_cached_files: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveMetadataProvidersInput {
    pub steamgriddb_api_key: Option<String>,
    pub rawg_api_key: Option<String>,
    pub igdb_client_id: Option<String>,
    pub igdb_client_secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DownloadJobRecord {
    pub id: String,
    pub game_id: Option<String>,
    pub game_title: Option<String>,
    pub job_type: String,
    pub provider: String,
    pub status: String,
    pub progress: f64,
    pub error_message: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadsOverview {
    pub queue_paused: bool,
    pub active_jobs: Vec<DownloadJobRecord>,
    pub history_jobs: Vec<DownloadJobRecord>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyManualMatchInput {
    pub game_id: String,
    pub provider: String,
    pub external_id: String,
    pub download_artwork: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueueBatchResult {
    pub queued_count: usize,
    pub skipped_count: usize,
}
