use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub product_id: String,
    pub quantity: u32,
    pub total_price: f64,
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
    pub product_id: String,
    pub quantity: u32,
}

#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub id: String,
    pub message: String,
    pub order: Order,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub id: String,
    pub name: String,
    pub stock: u32,
    pub price: f64,
}

#[derive(Debug, Deserialize)]
pub struct CreateInventoryRequest {
    pub name: String,
    pub stock: u32,
    pub price: f64,
}

#[derive(Debug, Serialize)]
pub struct InventoryResponse {
    pub id: String,
    pub message: String,
    pub item: InventoryItem,
}

impl Order {
    pub fn new(product_id: String, quantity: u32, total_price: f64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            product_id,
            quantity,
            total_price,
            status: OrderStatus::Pending,
            created_at: Utc::now(),
        }
    }
}

impl InventoryItem {
    pub fn new(name: String, stock: u32, price: f64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            stock,
            price,
        }
    }
}
