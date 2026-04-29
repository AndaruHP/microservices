use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub quantity: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProductCommand {
    pub name: String,
    pub price: f64,
    pub quantity: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProductCommand {
    pub name: Option<String>,
    pub price: Option<f64>,
    pub quantity: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProductEvent {
    ProductCreated {
        product_id: String,
        name: String,
        price: f64,
        quantity: i32,
        timestamp: DateTime<Utc>,
    },
    ProductUpdated {
        product_id: String,
        name: Option<String>,
        price: Option<f64>,
        quantity: Option<i32>,
        timestamp: DateTime<Utc>,
    },
    ProductDeleted {
        product_id: String,
        timestamp: DateTime<Utc>,
    },
}

impl ProductEvent {
    pub fn product_id(&self) -> String {
        match self {
            ProductEvent::ProductCreated { product_id, .. } => product_id.clone(),
            ProductEvent::ProductUpdated { product_id, .. } => product_id.clone(),
            ProductEvent::ProductDeleted { product_id, .. } => product_id.clone(),
        }
    }

    pub fn timestamp(&self) -> DateTime<Utc> {
        match self {
            ProductEvent::ProductCreated { timestamp, .. } => *timestamp,
            ProductEvent::ProductUpdated { timestamp, .. } => *timestamp,
            ProductEvent::ProductDeleted { timestamp, .. } => *timestamp,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T, message: String) -> Self {
        Self { success: true, data: Some(data), message }
    }

    pub fn error(message: String) -> Self {
        Self { success: false, data: None, message }
    }
}
