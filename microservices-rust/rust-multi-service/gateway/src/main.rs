use axum::{routing::get, Router, Json};
use axum::http::StatusCode;
use tower_http::trace::TraceLayer;
use tower_http::cors::CorsLayer;
use std::net::SocketAddr;
use serde::Serialize;

#[derive(Serialize)]
struct GatewayStatus {
    order_service: String,
    inventory_service: String,
    message: String,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("Starting gateway on port 8096");

    let app = Router::new()
        .route("/status", get(gateway_status))
        .route("/orders", axum::routing::post(proxy_to_order_service))
        .route("/orders/{id}", get(proxy_to_order_service))
        .route("/inventory", axum::routing::post(proxy_to_inventory_service))
        .route("/inventory/{id}", get(proxy_to_inventory_service))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([0, 0, 0, 0], 8096));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    tracing::info!("Gateway listening on {}", addr);
    axum::serve(listener, app).await.unwrap();
}

async fn gateway_status() -> Json<GatewayStatus> {
    Json(GatewayStatus {
        order_service: "http://localhost:8094".to_string(),
        inventory_service: "http://localhost:8095".to_string(),
        message: "Gateway is running. Proxies to order-service and inventory-service.".to_string(),
    })
}

async fn proxy_to_order_service(
    method: axum::http::Method,
    uri: axum::extract::OriginalUri,
    body: Option<axum::body::Bytes>,
) -> (StatusCode, Json<serde_json::Value>) {
    let client = reqwest::Client::new();
    let url = format!("http://localhost:8094{}", uri.path_and_query().map(|p| p.as_str()).unwrap_or(""));

    let mut request = match method {
        axum::http::Method::POST => client.post(&url),
        axum::http::Method::GET => client.get(&url),
        _ => return (StatusCode::METHOD_NOT_ALLOWED, Json(serde_json::json!({"error": "Method not allowed"}))),
    };

    if let Some(bytes) = body {
        request = request.body(bytes);
    }

    match request.send().await {
        Ok(response) => {
            let status = StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            match response.json::<serde_json::Value>().await {
                Ok(json) => (status, Json(json)),
                Err(_) => (status, Json(serde_json::json!({"error": "Failed to parse response"}))),
            }
        }
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error": format!("Order service unavailable: {}", e)})),
        ),
    }
}

async fn proxy_to_inventory_service(
    method: axum::http::Method,
    uri: axum::extract::OriginalUri,
    body: Option<axum::body::Bytes>,
) -> (StatusCode, Json<serde_json::Value>) {
    let client = reqwest::Client::new();
    let url = format!("http://localhost:8095{}", uri.path_and_query().map(|p| p.as_str()).unwrap_or(""));

    let mut request = match method {
        axum::http::Method::POST => client.post(&url),
        axum::http::Method::GET => client.get(&url),
        _ => return (StatusCode::METHOD_NOT_ALLOWED, Json(serde_json::json!({"error": "Method not allowed"}))),
    };

    if let Some(bytes) = body {
        request = request.body(bytes);
    }

    match request.send().await {
        Ok(response) => {
            let status = StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            match response.json::<serde_json::Value>().await {
                Ok(json) => (status, Json(json)),
                Err(_) => (status, Json(serde_json::json!({"error": "Failed to parse response"}))),
            }
        }
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({"error": format!("Inventory service unavailable: {}", e)})),
        ),
    }
}
