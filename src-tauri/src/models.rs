use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: i64,
    pub content: String,
    pub urgency: String,
    pub source: String,
    pub detail: String,
    pub completed: bool,
    pub deleted: bool,
    pub created_at: i64,
    pub completed_at: Option<i64>,
    pub deleted_at: Option<i64>,
}

pub fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn validate_urgency(u: &str) -> Result<(), String> {
    match u {
        "high" | "medium" | "low" => Ok(()),
        _ => Err(format!("invalid urgency: {}", u)),
    }
}
