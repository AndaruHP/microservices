mod event_listener;
mod models;
mod outbox_service;
mod repository;
mod saga_service;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use models::CreateOrderRequest;
use outbox_service::OutboxService;
use repository::{OrderRepository, OutboxRepository};
use saga_service::SagaService;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing_subscriber::prelude::*;

#[derive(Clone)]
struct AppState {
    order_repo: OrderRepository,
    outbox_repo: OutboxRepository,
    outbox_service: OutboxService,
    saga_service: SagaService,
}

async fn create_order(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(request): Json<CreateOrderRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let state = state.lock().await;
    let order = state.saga_service.execute_order_saga(request).await
        .map_err(|e| (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e }))
        ))?;

    Ok(Json(serde_json::json!({
        "order": order,
        "message": "Order created successfully"
    })))
}

async fn get_order(
    State(state): State<Arc<Mutex<AppState>>>,
    axum::extract::Path(order_id): axum::extract::Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let state = state.lock().await;
    let order = state.order_repo.find_by_id(&order_id).await
        .map_err(|e| (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e }))
        ))?;

    match order {
        Some(o) => Ok(Json(serde_json::json!({ "order": o }))),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Order not found" }))
        )),
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_saga=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let order_repo = OrderRepository::new();
    let outbox_repo = OutboxRepository::new();
    let outbox_service = OutboxService::new(outbox_repo.clone());
    let saga_service = SagaService::new(order_repo.clone(), outbox_service.clone());

    let app_state = Arc::new(tokio::sync::Mutex::new(AppState {
        order_repo: order_repo.clone(),
        outbox_repo: outbox_repo.clone(),
        outbox_service: outbox_service.clone(),
        saga_service: saga_service.clone(),
    }));

    let event_listener = event_listener::EventListener::new(outbox_service);
    tokio::spawn(async move {
        event_listener.start_polling().await;
    });

    let app = Router::new()
        .route("/orders", post(create_order))
        .route("/orders/{order_id}", get(get_order))
        .with_state(app_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8086));
    tracing::info!("Saga service listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    fn make_state() -> Arc<Mutex<AppState>> {
        let order_repo = OrderRepository::new();
        let outbox_repo = OutboxRepository::new();
        let outbox_service = OutboxService::new(outbox_repo.clone());
        let saga_service = SagaService::new(order_repo.clone(), outbox_service.clone());
        Arc::new(Mutex::new(AppState {
            order_repo,
            outbox_repo,
            outbox_service,
            saga_service,
        }))
    }

    #[tokio::test]
    async fn test_create_order_success() {
        let state = make_state();
        let app = Router::new()
            .route("/orders", post(create_order))
            .with_state(state);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/orders")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"customer_id":"c1","product_id":"p1","quantity":1,"total_price":10.0}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_create_order_invalid_amount() {
        let state = make_state();
        let app = Router::new()
            .route("/orders", post(create_order))
            .with_state(state);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/orders")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"customer_id":"c1","product_id":"p1","quantity":1,"total_price":0}"#))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_get_order_not_found() {
        let state = make_state();
        let app = Router::new()
            .route("/orders/{order_id}", get(get_order))
            .with_state(state);

        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/orders/nonexistent")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
