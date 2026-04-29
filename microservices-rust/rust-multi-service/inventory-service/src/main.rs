use shared::{InventoryItem, CreateInventoryRequest, InventoryResponse};
use axum::{extract::{State, Path}, Json, http::StatusCode};
use anyhow::Result;

mod repo;

#[derive(Clone)]
pub struct AppState {
    pub repo: repo::InventoryRepository,
}

async fn create_item(
    State(state): State<AppState>,
    Json(request): Json<CreateInventoryRequest>,
) -> (StatusCode, Json<InventoryResponse>) {
    let item = InventoryItem::new(request.name, request.stock, request.price);

    match state.repo.create(item.clone()) {
        Ok(created) => (
            StatusCode::CREATED,
            Json(InventoryResponse {
                id: created.id.clone(),
                message: "Inventory item created".to_string(),
                item: created,
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(InventoryResponse {
                id: String::new(),
                message: format!("Failed: {}", e),
                item,
            }),
        ),
    }
}

async fn get_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> (StatusCode, Json<Option<InventoryItem>>) {
    match state.repo.get(&id) {
        Ok(item) => (StatusCode::OK, Json(item)),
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

    tracing::info!("Starting inventory-service on port 8095");

    let app_state = AppState {
        repo: repo::InventoryRepository::new(),
    };

    let app = axum::Router::new()
        .route("/inventory", axum::routing::post(create_item))
        .route("/inventory/{id}", axum::routing::get(get_item))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(app_state);

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], 8095));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("Inventory service listening on {}", addr);
    axum::serve(listener, app).await.unwrap();
}
