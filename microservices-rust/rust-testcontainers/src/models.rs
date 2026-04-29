use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub stock: u32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    pub price: f64,
    pub stock: u32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub name: Option<String>,
    pub price: Option<f64>,
    pub stock: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct ProductResponse {
    pub id: String,
    pub message: String,
    pub product: Product,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

impl Product {
    pub fn new(name: String, price: f64, stock: u32) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            price,
            stock,
            created_at: Utc::now(),
        }
    }
}
