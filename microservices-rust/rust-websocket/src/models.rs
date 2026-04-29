use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateRoomRequest {
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ChatMessage {
    pub room: String,
    pub user: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Room error: {0}")]
    RoomError(String),
    #[error("WebSocket error: {0}")]
    WebSocketError(String),
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self {
            AppError::RoomError(e) => (axum::http::StatusCode::BAD_REQUEST, e.clone()),
            AppError::WebSocketError(e) => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.clone()),
        };
        (status, message).into_response()
    }
}
