use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserProfile {
    pub id: String,
    pub username: String,
    pub bio: String,
    pub avatar_path: Option<String>,
    pub banner_path: Option<String>,
    pub xp: i64,
    pub level: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileInput {
    pub username: String,
    pub bio: String,
    pub avatar_path: Option<String>,
    pub banner_path: Option<String>,
}
