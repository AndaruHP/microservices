use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub product: String,
    pub quantity: u32,
    pub price: f64,
    pub status: OrderStatus,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Shipped,
    Delivered,
    Cancelled,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    pub product: String,
    pub quantity: u32,
    pub price: f64,
}

#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub id: String,
    pub message: String,
    pub order: Order,
}

impl Order {
    pub fn new(product: String, quantity: u32, price: f64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            product,
            quantity,
            price,
            status: OrderStatus::Pending,
            created_at: Utc::now(),
        }
    }
}
