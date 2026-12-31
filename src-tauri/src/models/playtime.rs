use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlaySessionRecord {
    pub id: String,
    pub game_id: String,
    pub game_title: String,
    pub platform: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub heartbeat_at: Option<String>,
    pub duration_seconds: i64,
    pub launch_origin: String,
    pub source: String,
    pub process_name: Option<String>,
    pub process_id: Option<u32>,
    pub crashed: bool,
    pub recovered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSessionSnapshot {
    pub session_id: String,
    pub game_id: String,
    pub game_title: String,
    pub platform: String,
    pub process_name: String,
    pub process_id: u32,
    pub launch_origin: String,
    pub started_at: String,
    pub elapsed_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlaytimePeriodBucket {
    pub key: String,
    pub label: String,
    pub seconds: i64,
    pub sessions_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlaytimeAnalytics {
    pub period: String,
    pub buckets: Vec<PlaytimePeriodBucket>,
    pub period_total_seconds: i64,
    pub period_sessions_count: i64,
    pub local_total_seconds: i64,
    pub platform_total_seconds: i64,
    pub longest_session_seconds: i64,
    pub recovered_sessions_count: i64,
    pub crashed_sessions_count: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPlatformPlaytimeInput {
    pub game_id: String,
    pub platform_playtime_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecoveredSessionsReport {
    pub recovered_count: usize,
    pub total_recovered_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaytimeEventPayload {
    pub kind: String,
    pub game_id: String,
    pub game_title: String,
    pub active_count: usize,
    pub duration_seconds: i64,
    pub crashed: bool,
}
