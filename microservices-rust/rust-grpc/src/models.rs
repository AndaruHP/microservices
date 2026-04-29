use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateOrderRequest {
    pub customer: String,
    pub item: String,
    pub quantity: u32,
}

#[derive(Debug, Serialize)]
pub struct CreateOrderResponse {
    pub order_id: String,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub orders: Vec<OrderItem>,
}

#[derive(Debug, Serialize)]
pub struct OrderItem {
    pub order_id: String,
    pub customer: String,
    pub item: String,
    pub quantity: u32,
    pub timestamp: String,
}
