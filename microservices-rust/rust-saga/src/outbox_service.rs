use serde_json::Value;
use uuid::Uuid;

use crate::models::OutboxEvent;
use crate::repository::OutboxRepository;

#[derive(Clone)]
pub struct OutboxService {
    repository: OutboxRepository,
}

impl OutboxService {
    pub fn new(repository: OutboxRepository) -> Self {
        OutboxService { repository }
    }

    pub async fn publish(&self, event_type: &str, aggregate_id: &str, payload: &Value) -> Result<(), String> {
        let event = OutboxEvent {
            id: Uuid::new_v4().to_string(),
            event_type: event_type.to_string(),
            aggregate_id: aggregate_id.to_string(),
            payload: payload.to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            processed: false,
        };
        self.repository.save(event).await
    }

    pub async fn get_unprocessed(&self) -> Vec<OutboxEvent> {
        self.repository.find_unprocessed().await
    }

    pub async fn mark_processed(&self, id: &str) -> Result<(), String> {
        self.repository.mark_processed(id).await
    }
}
