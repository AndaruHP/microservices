use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use crate::models::{CreateOrderRequest, Order, OrderResponse};
use crate::order_service::OrderService;

#[derive(Clone)]
pub struct AppState {
    pub service: OrderService,
}

#[tracing::instrument(skip_all, fields(product = %request.product), ret)]
pub async fn create_order(
    State(state): State<AppState>,
    Json(request): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<OrderResponse>), (StatusCode, String)> {
    tracing::info!(
        product = %request.product,
        quantity = request.quantity,
        price = request.price,
        "Processing new order"
    );

    let order = Order::new(request.product, request.quantity, request.price);
    let order_id = order.id.clone();

    match state.service.create_order(order.clone()) {
        Ok(created_order) => {
            tracing::info!(order_id = %order_id, "Order persisted");
            let response = OrderResponse {
                id: created_order.id.clone(),
                message: "Order created successfully".to_string(),
                order: created_order,
            };
            Ok((StatusCode::CREATED, Json(response)))
        }
        Err(e) => {
            tracing::error!(error = %e, "Failed to create order");
            Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
        }
    }
}

#[tracing::instrument(skip_all, fields(order_id = %order_id))]
pub async fn get_order(
    Path(order_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<Order>, (StatusCode, String)> {
    tracing::info!("Fetching order");

    match state.service.get_order(&order_id) {
        Ok(Some(order)) => {
            tracing::info!("Order found");
            Ok(Json(order))
        }
        Ok(None) => {
            tracing::warn!("Order not found");
            Err((StatusCode::NOT_FOUND, "Order not found".to_string()))
        }
        Err(e) => {
            tracing::error!(error = %e, "Error fetching order");
            Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
        }
    }
}
