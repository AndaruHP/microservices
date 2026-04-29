use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use crate::models::{CreateOrderRequest, Order, OrderResponse, OrderCountResponse};
use crate::order_service::OrderService;
use crate::metrics::Metrics;

#[derive(Clone)]
pub struct AppState {
    pub service: OrderService,
    pub metrics: Metrics,
}

pub async fn create_order(
    State(state): State<AppState>,
    Json(request): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<OrderResponse>), (StatusCode, String)> {
    let order = Order::new(request.product, request.quantity, request.price);
    let total_value = order.price * order.quantity as f64;

    match state.service.create_order(order.clone()) {
        Ok(created_order) => {
            state.metrics.record_order_created();
            state.metrics.set_orders_total(state.service.count_orders().unwrap_or(0));
            state.metrics.record_order_value(total_value);

            let response = OrderResponse {
                id: created_order.id.clone(),
                message: "Order created successfully".to_string(),
                order: created_order,
            };
            Ok((StatusCode::CREATED, Json(response)))
        }
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

pub async fn get_order(
    Path(order_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<Order>, (StatusCode, String)> {
    match state.service.get_order(&order_id) {
        Ok(Some(order)) => Ok(Json(order)),
        Ok(None) => Err((StatusCode::NOT_FOUND, "Order not found".to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

pub async fn get_order_count(
    State(state): State<AppState>,
) -> Result<Json<OrderCountResponse>, (StatusCode, String)> {
    match state.service.count_orders() {
        Ok(count) => Ok(Json(OrderCountResponse { count })),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}
