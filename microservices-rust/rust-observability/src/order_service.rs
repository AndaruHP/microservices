use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::models::Order;
use anyhow::Result;

#[derive(Clone)]
pub struct OrderService {
    orders: Arc<Mutex<HashMap<String, Order>>>,
}

impl OrderService {
    pub fn new() -> Self {
        Self {
            orders: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn create_order(&self, order: Order) -> Result<Order> {
        let mut orders = self.orders.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        let order_id = order.id.clone();
        orders.insert(order_id.clone(), order.clone());
        tracing::info!("Order created: {}", order_id);
        Ok(order)
    }

    pub fn get_order(&self, order_id: &str) -> Result<Option<Order>> {
        let orders = self.orders.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        Ok(orders.get(order_id).cloned())
    }

    pub fn count_orders(&self) -> Result<usize> {
        let orders = self.orders.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        Ok(orders.len())
    }
}
