mod models;
mod tracing_setup;
mod order_service;
mod order_handler;

use axum::{routing::{post, get}, Router};
use tower_http::trace::TraceLayer;
use tower_http::cors::CorsLayer;
use std::net::SocketAddr;

use order_service::OrderService;
use order_handler::AppState;

#[tokio::main]
async fn main() {
    let _tracer = tracing_setup::init_tracing("rust-tracing")
        .expect("Failed to initialize tracing");

    tracing::info!("Starting rust-tracing service on port 8092");

    let order_service = OrderService::new();
    let app_state = AppState {
        service: order_service,
    };

    let app = Router::new()
        .route("/orders", post(order_handler::create_order))
        .route("/orders/{orderId}", get(order_handler::get_order))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(tower_http::trace::DefaultMakeSpan::new()
                    .include_headers(true))
                .on_response(tower_http::trace::DefaultOnResponse::new()
                    .include_headers(true))
        )
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8092));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app).await.unwrap();
}
