use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateMessageRequest {
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse {
    pub success: bool,
    pub message: String,
    pub message_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MessageEvent {
    pub message_id: String,
    pub content: String,
    pub timestamp: String,
}

#[derive(Error, Debug)]
pub enum AppError {
    #[error("RabbitMQ error: {0}")]
    RabbitMqError(String),
    #[error("Serialization error: {0}")]
    SerializationError(String),
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self {
            AppError::RabbitMqError(e) => {
                (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.clone())
            }
            AppError::SerializationError(e) => {
                (axum::http::StatusCode::BAD_REQUEST, e.clone())
            }
        };
        (status, message).into_response()
    }
}
