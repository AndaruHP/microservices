use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::models::ProductEvent;

#[derive(Clone)]
pub struct EventStore {
    events: Arc<RwLock<HashMap<String, Vec<ProductEvent>>>>,
}

impl EventStore {
    pub fn new() -> Self {
        Self {
            events: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn append(&self, product_id: &str, event: ProductEvent) {
        let mut events = self.events.write().await;
        events
            .entry(product_id.to_string())
            .or_insert_with(Vec::new)
            .push(event);
    }

    pub async fn get_events(&self, product_id: &str) -> Vec<ProductEvent> {
        let events = self.events.read().await;
        events
            .get(product_id)
            .cloned()
            .unwrap_or_default()
    }

    pub async fn get_all_product_ids(&self) -> Vec<String> {
        let events = self.events.read().await;
        events.keys().cloned().collect()
    }
}
