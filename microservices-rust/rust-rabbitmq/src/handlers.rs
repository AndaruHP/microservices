use axum::Json;
use tracing::info;
use uuid::Uuid;

use crate::models::{ApiResponse, CreateMessageRequest, MessageEvent};
use crate::producer::RabbitMqProducer;

pub async fn create_message(
    producer: axum::extract::State<RabbitMqProducer>,
    Json(payload): Json<CreateMessageRequest>,
) -> Result<Json<ApiResponse>, (axum::http::StatusCode, String)> {
    info!("Creating message: {}", payload.content);

    let message_id = Uuid::new_v4().to_string();
    let event = MessageEvent {
        message_id: message_id.clone(),
        content: payload.content.clone(),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };

    producer
        .publish(&event)
        .await
        .map_err(|e| {
            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                e.to_string(),
            )
        })?;

    Ok(Json(ApiResponse {
        success: true,
        message: format!("Message {} published to RabbitMQ", message_id),
        message_id: Some(message_id),
    }))
}
