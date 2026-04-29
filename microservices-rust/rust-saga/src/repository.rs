use dashmap::DashMap;
use std::sync::Arc;

use crate::models::{Order, OrderStatus, OutboxEvent};

#[derive(Clone)]
pub struct OrderRepository {
    orders: Arc<DashMap<String, Order>>,
}

impl OrderRepository {
    pub fn new() -> Self {
        OrderRepository {
            orders: Arc::new(DashMap::new()),
        }
    }

    pub async fn save(&self, order: Order) -> Result<(), String> {
        tracing::info!(order_id = %order.id, status = ?order.status, "Saving order");
        self.orders.insert(order.id.clone(), order);
        Ok(())
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Order>, String> {
        Ok(self.orders.get(id).map(|o| o.value().clone()))
    }

    pub async fn update_status(&self, id: &str, status: OrderStatus) -> Result<(), String> {
        if let Some(mut order) = self.orders.get_mut(id) {
            order.status = status;
            order.updated_at = chrono::Utc::now().to_rfc3339();
            Ok(())
        } else {
            Err(format!("Order {} not found", id))
        }
    }
}

#[derive(Clone)]
pub struct OutboxRepository {
    events: Arc<DashMap<String, OutboxEvent>>,
}

impl OutboxRepository {
    pub fn new() -> Self {
        OutboxRepository {
            events: Arc::new(DashMap::new()),
        }
    }

    pub async fn save(&self, event: OutboxEvent) -> Result<(), String> {
        tracing::info!(event_id = %event.id, event_type = %event.event_type, "Saving outbox event");
        self.events.insert(event.id.clone(), event);
        Ok(())
    }

    pub async fn find_unprocessed(&self) -> Vec<OutboxEvent> {
        self.events
            .iter()
            .filter(|e| !e.value().processed)
            .map(|e| e.value().clone())
            .collect()
    }

    pub async fn mark_processed(&self, id: &str) -> Result<(), String> {
        if let Some(mut event) = self.events.get_mut(id) {
            event.processed = true;
            Ok(())
        } else {
            Err(format!("Outbox event {} not found", id))
        }
    }
}
