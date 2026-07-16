use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct GetQuery {
    pub visitor: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PostBody {
    pub emoji: String,
    pub visitor: String,
}

#[derive(Debug, Serialize)]
pub struct ReactionsResponse {
    pub slug: String,
    pub counts: serde_json::Map<String, serde_json::Value>,
    pub reacted: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ToggleResponse {
    pub slug: String,
    pub emoji: String,
    pub count: i64,
    pub reacted: bool,
}
