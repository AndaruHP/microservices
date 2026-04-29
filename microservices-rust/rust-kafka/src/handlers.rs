use axum::Json;
use tracing::info;
use uuid::Uuid;

use crate::models::{ApiResponse, CreateOrderRequest, OrderEvent};
use crate::producer::KafkaProducer;

pub async fn create_order(
    Json(payload): Json<CreateOrderRequest>,
) -> Result<Json<ApiResponse>, (axum::http::StatusCode, String)> {
    info!("Creating order for item: {}", payload.item);

    let order_id = Uuid::new_v4().to_string();
    let event = OrderEvent {
        order_id: order_id.clone(),
        item: payload.item.clone(),
        quantity: payload.quantity.unwrap_or(1),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };

    info!("Order event created: {:?}", event);

    Ok(Json(ApiResponse {
        success: true,
        message: format!("Order {} created for {}", order_id, payload.item),
        order_id: Some(order_id),
    }))
}

pub async fn create_order_with_kafka(
    producer: axum::extract::State<KafkaProducer>,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<Json<ApiResponse>, (axum::http::StatusCode, String)> {
    info!("Creating order for item: {}", payload.item);

    let order_id = Uuid::new_v4().to_string();
    let event = OrderEvent {
        order_id: order_id.clone(),
        item: payload.item.clone(),
        quantity: payload.quantity.unwrap_or(1),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };

    producer
        .send_order("order-events", &event)
        .await
        .map_err(|e| {
            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                e.to_string(),
            )
        })?;

    info!("Order event sent to Kafka: {:?}", event);

    Ok(Json(ApiResponse {
        success: true,
        message: format!("Order {} produced to Kafka", order_id),
        order_id: Some(order_id),
    }))
}
