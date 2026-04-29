mod models;
mod metrics;
mod health;
mod order_service;
mod order_handler;

use axum::{routing::{post, get}, Router};
use tower_http::trace::TraceLayer;
use tower_http::cors::CorsLayer;
use std::net::SocketAddr;

use metrics::AppMetrics;
use health::HealthChecker;
use order_service::OrderService;
use order_handler::AppState;

#[derive(Clone)]
struct FullState {
    app: AppState,
    health: HealthChecker,
}

impl axum::extract::FromRef<FullState> for AppState {
    fn from_ref(state: &FullState) -> Self {
        state.app.clone()
    }
}

impl axum::extract::FromRef<FullState> for HealthChecker {
    fn from_ref(state: &FullState) -> Self {
        state.health.clone()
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

    tracing::info!("Starting rust-observability service on port 8091");

    let metrics = std::sync::Arc::new(
        AppMetrics::new().expect("Failed to create metrics"),
    );
    let health_checker = HealthChecker::new();
    let order_service = OrderService::new();

    let app_state = AppState {
        service: order_service,
        metrics: metrics.clone(),
    };

    let full_state = FullState {
        app: app_state,
        health: health_checker,
    };

    let metrics_for_middleware = metrics.clone();

    let app = Router::new()
        .route("/orders", post(order_handler::create_order))
        .route("/orders/{orderId}", get(order_handler::get_order))
        .route("/orders/count", get(order_handler::get_order_count))
        .route("/health", get(health::health_handler))
        .route("/metrics", get(move || {
            let metrics = metrics.clone();
            async move {
                let encoder = prometheus::TextEncoder::new();
                let metric_families = metrics.registry.gather();
                let mut buffer = String::new();
                encoder.encode_utf8(&metric_families, &mut buffer).unwrap();
                buffer
            }
        }))
        .layer(
            TraceLayer::new_for_http()
                .on_response(move |response: &axum::response::Response, latency: std::time::Duration, _span: &tracing::Span| {
                    metrics_for_middleware.record_request_duration(latency.as_secs_f64());
                    metrics_for_middleware.increment_request_count();
                    tracing::info!(
                        status = response.status().as_u16(),
                        duration_ms = latency.as_millis(),
                        "Request completed"
                    );
                })
        )
        .layer(CorsLayer::permissive())
        .with_state(full_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8091));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("Server listening on {}", addr);
    axum::serve(listener, app).await.unwrap();
}
