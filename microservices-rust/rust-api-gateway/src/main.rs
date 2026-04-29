mod config;
mod gateway;
mod middleware;

use config::GatewayConfig;
use std::net::SocketAddr;
use tracing_subscriber::prelude::*;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_api_gateway=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = GatewayConfig::default();
    tracing::info!("API Gateway configuration loaded");
    for route in &config.routes {
        tracing::info!("Route: {} -> {}", route.prefix, route.target);
    }

    let app = gateway::create_router(config);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("API Gateway listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_routes_registered() {
        let config = GatewayConfig::default();
        let app = gateway::create_router(config);

        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/orders")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    }
}
