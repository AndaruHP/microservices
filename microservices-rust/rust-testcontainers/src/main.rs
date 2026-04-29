mod models;
mod product_service;
mod product_handler;
mod repository;

use axum::{routing::{post, get, put, delete}, Router};
use tower_http::trace::TraceLayer;
use tower_http::cors::CorsLayer;
use std::net::SocketAddr;

use product_service::ProductService;
use product_handler::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("Starting rust-testcontainers service on port 8093");

    let product_service = ProductService::new();
    let app_state = AppState {
        service: product_service,
    };

    let app = Router::new()
        .route("/products", post(product_handler::create_product))
        .route("/products/{id}", get(product_handler::get_product))
        .route("/products/{id}", put(product_handler::update_product))
        .route("/products/{id}", delete(product_handler::delete_product))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8093));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("Server listening on {}", addr);
    axum::serve(listener, app).await.unwrap();
}
