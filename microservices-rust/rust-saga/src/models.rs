use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderStatus {
    Pending,
    Processing,
    PaymentConfirmed,
    InventoryReserved,
    ShippingScheduled,
    Completed,
    PaymentFailed,
    InventoryFailed,
    ShippingFailed,
    Compensating,
    Compensated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub customer_id: String,
    pub product_id: String,
    pub quantity: i32,
    pub total_price: f64,
    pub status: OrderStatus,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderRequest {
    pub customer_id: String,
    pub product_id: String,
    pub quantity: i32,
    pub total_price: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboxEvent {
    pub id: String,
    pub event_type: String,
    pub aggregate_id: String,
    pub payload: String,
    pub created_at: String,
    pub processed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SagaStep {
    pub step_name: String,
    pub status: String,
    pub compensated: bool,
    pub error: Option<String>,
}

impl std::fmt::Display for OrderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderStatus::Pending => write!(f, "pending"),
            OrderStatus::Processing => write!(f, "processing"),
            OrderStatus::PaymentConfirmed => write!(f, "payment_confirmed"),
            OrderStatus::InventoryReserved => write!(f, "inventory_reserved"),
            OrderStatus::ShippingScheduled => write!(f, "shipping_scheduled"),
            OrderStatus::Completed => write!(f, "completed"),
            OrderStatus::PaymentFailed => write!(f, "payment_failed"),
            OrderStatus::InventoryFailed => write!(f, "inventory_failed"),
            OrderStatus::ShippingFailed => write!(f, "shipping_failed"),
            OrderStatus::Compensating => write!(f, "compensating"),
            OrderStatus::Compensated => write!(f, "compensated"),
        }
    }
}
