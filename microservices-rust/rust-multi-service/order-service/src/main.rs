use shared::{Order, CreateOrderRequest, OrderResponse};
use axum::{extract::{State, Path}, Json, http::StatusCode};
use anyhow::Result;

mod repo;

#[derive(Clone)]
pub struct AppState {
    pub repo: repo::OrderRepository,
}

async fn create_order(
    State(state): State<AppState>,
    Json(request): Json<CreateOrderRequest>,
) -> (StatusCode, Json<OrderResponse>) {
    let (available, total_price) = match repo::check_inventory(&request.product_id, request.quantity).await {
        Ok(result) => result,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(OrderResponse {
                    id: String::new(),
                    message: format!("Inventory check failed: {}", e),
                    order: Order::new(request.product_id.clone(), request.quantity, 0.0),
                }),
            );
        }
    };

    if !available {
        return (
            StatusCode::BAD_REQUEST,
            Json(OrderResponse {
                id: String::new(),
                message: "Insufficient inventory".to_string(),
                order: Order::new(request.product_id, request.quantity, 0.0),
            }),
        );
    }

    let order = Order::new(request.product_id, request.quantity, total_price);

    match state.repo.create(order.clone()) {
        Ok(created) => (
            StatusCode::CREATED,
            Json(OrderResponse {
                id: created.id.clone(),
                message: "Order created successfully".to_string(),
                order: created,
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(OrderResponse {
                id: String::new(),
                message: format!("Failed to create order: {}", e),
                order,
            }),
        ),
    }
}

async fn get_order(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> (StatusCode, Json<Option<Order>>) {
    match state.repo.get(&id) {
        Ok(order) => (StatusCode::OK, Json(order)),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(None)),
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("Starting order-service on port 8094");

    let app_state = AppState {
        repo: repo::OrderRepository::new(),
    };

    let app = axum::Router::new()
        .route("/orders", axum::routing::post(create_order))
        .route("/orders/{id}", axum::routing::get(get_order))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(app_state);

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], 8094));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("Order service listening on {}", addr);
    axum::serve(listener, app).await.unwrap();
}
