use shared::{Order, InventoryItem};
use anyhow::Result;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct OrderRepository {
    orders: Arc<Mutex<HashMap<String, Order>>>,
}

impl OrderRepository {
    pub fn new() -> Self {
        Self {
            orders: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn create(&self, order: Order) -> Result<Order> {
        let mut orders = self.orders.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        let id = order.id.clone();
        orders.insert(id.clone(), order.clone());
        tracing::info!("Order created: {}", id);
        Ok(order)
    }

    pub fn get(&self, id: &str) -> Result<Option<Order>> {
        let orders = self.orders.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        Ok(orders.get(id).cloned())
    }
}

pub async fn check_inventory(product_id: &str, quantity: u32) -> Result<(bool, f64)> {
    let client = reqwest::Client::new();
    let response = client
        .get(format!("http://localhost:8095/inventory/{}", product_id))
        .send()
        .await?;

    if response.status().is_success() {
        let item: InventoryItem = response.json().await?;
        let available = item.stock >= quantity;
        let total_price = item.price * quantity as f64;
        Ok((available, total_price))
    } else {
        Ok((false, 0.0))
    }
}
