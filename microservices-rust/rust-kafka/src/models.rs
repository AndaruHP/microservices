use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateOrderRequest {
    pub item: String,
    pub quantity: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse {
    pub success: bool,
    pub message: String,
    pub order_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OrderEvent {
    pub order_id: String,
    pub item: String,
    pub quantity: u32,
    pub timestamp: String,
}

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Kafka producer error: {0}")]
    ProducerError(String),
    #[error("Kafka consumer error: {0}")]
    ConsumerError(String),
    #[error("Serialization error: {0}")]
    SerializationError(String),
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self {
            AppError::ProducerError(e) => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.clone()),
            AppError::ConsumerError(e) => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.clone()),
            AppError::SerializationError(e) => (axum::http::StatusCode::BAD_REQUEST, e.clone()),
        };
        (status, message).into_response()
    }
}
