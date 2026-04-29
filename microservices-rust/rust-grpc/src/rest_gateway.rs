use axum::Json;
use tracing::info;
use uuid::Uuid;

use crate::models::{CreateOrderRequest, CreateOrderResponse, OrderItem, OrderResponse};

pub async fn create_order_rest(
    Json(payload): Json<CreateOrderRequest>,
) -> Json<CreateOrderResponse> {
    info!("REST: Creating order for {}", payload.customer);

    let order_id = Uuid::new_v4().to_string();

    Json(CreateOrderResponse {
        order_id,
        status: "created".to_string(),
    })
}

pub async fn get_orders_rest(
    axum::extract::Path(customer): axum::extract::Path<String>,
) -> Json<OrderResponse> {
    info!("REST: Getting orders for {}", customer);

    Json(OrderResponse { orders: vec![] })
}
