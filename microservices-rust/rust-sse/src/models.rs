use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    #[serde(rename = "type")]
    pub event_type: String,
    pub data: String,
    pub timestamp: String,
}

impl Event {
    pub fn new(event_type: String, data: String) -> Self {
        Event {
            id: Uuid::new_v4().to_string(),
            event_type,
            data,
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }
}
