use axum::body::to_bytes;
use axum::http::StatusCode;
use axum::response::Response;
use reqwest::Client;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::config::GatewayConfig;

#[derive(Clone)]
pub struct GatewayState {
    pub config: Arc<GatewayConfig>,
    pub circuit_breaker: Arc<Mutex<CircuitBreaker>>,
    pub client: Client,
}

#[derive(Clone)]
pub struct CircuitBreaker {
    failure_count: u32,
    threshold: u32,
    is_open: bool,
    last_failure: Option<std::time::Instant>,
}

impl CircuitBreaker {
    pub fn new(threshold: u32) -> Self {
        CircuitBreaker {
            failure_count: 0,
            threshold,
            is_open: false,
            last_failure: None,
        }
    }

    pub fn can_execute(&mut self) -> bool {
        if !self.is_open {
            return true;
        }
        if let Some(last) = self.last_failure {
            if last.elapsed() > std::time::Duration::from_secs(30) {
                self.is_open = false;
                self.failure_count = 0;
                return true;
            }
        }
        false
    }

    pub fn record_success(&mut self) {
        self.failure_count = 0;
        self.is_open = false;
    }

    pub fn record_failure(&mut self) {
        self.failure_count += 1;
        self.last_failure = Some(std::time::Instant::now());
        if self.failure_count >= self.threshold {
            self.is_open = true;
            tracing::error!("Circuit breaker OPEN after {} failures", self.failure_count);
        }
    }
}

pub async fn proxy_request(
    axum::extract::State(state): axum::extract::State<GatewayState>,
    req: axum::extract::Request,
) -> Result<Response, StatusCode> {
    let path = req.uri().path().to_string();
    let method = req.method().clone();

    let route = state
        .config
        .routes
        .iter()
        .find(|r| path.starts_with(&r.prefix));

    let route = match route {
        Some(r) => r,
        None => return Err(StatusCode::NOT_FOUND),
    };

    let target_path = path.strip_prefix(&route.prefix).unwrap_or("");
    let target_url = format!("{}{}", route.target, target_path);

    let client = &state.client;
    let mut request_builder = match method {
        axum::http::Method::GET => client.get(&target_url),
        axum::http::Method::POST => client.post(&target_url),
        axum::http::Method::PUT => client.put(&target_url),
        axum::http::Method::DELETE => client.delete(&target_url),
        axum::http::Method::PATCH => client.patch(&target_url),
        _ => return Err(StatusCode::METHOD_NOT_ALLOWED),
    };

    for (key, value) in req.headers().iter() {
        if key.as_str() != "host" {
            request_builder = request_builder.header(key.as_str(), value.to_str().unwrap_or(""));
        }
    }

    let body_bytes = match to_bytes(req.into_body(), 1024 * 1024 * 10).await {
        Ok(b) => b,
        Err(_) => return Err(StatusCode::BAD_REQUEST),
    };

    if !body_bytes.is_empty() {
        request_builder = request_builder.body(body_bytes.to_vec());
    }

    match request_builder.send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            let mut builder = Response::builder().status(status);
            for (key, value) in resp.headers() {
                if let Ok(v) = value.to_str() {
                    builder = builder.header(key.as_str(), v);
                }
            }
            match resp.bytes().await {
                Ok(bytes) => {
                    let body = axum::body::Body::from(bytes.to_vec());
                    Ok(builder.body(body).unwrap())
                }
                Err(_) => Ok(Response::builder()
                    .status(StatusCode::BAD_GATEWAY)
                    .body(axum::body::Body::from("Failed to read response"))
                    .unwrap()),
            }
        }
        Err(e) => {
            tracing::error!(error = %e, target_url = %target_url, "Proxy request failed");
            Err(StatusCode::BAD_GATEWAY)
        }
    }
}

pub fn create_router(config: GatewayConfig) -> axum::Router {
    let state = GatewayState {
        config: std::sync::Arc::new(config.clone()),
        circuit_breaker: std::sync::Arc::new(tokio::sync::Mutex::new(
            CircuitBreaker::new(config.circuit_breaker_threshold),
        )),
        client: Client::builder()
            .timeout(std::time::Duration::from_millis(config.timeout_ms))
            .build()
            .expect("Failed to create HTTP client"),
    };

    let cors = tower_http::cors::CorsLayer::new()
        .allow_origin(tower_http::cors::Any)
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::PATCH,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers(tower_http::cors::Any);

    axum::Router::new()
        .route("/api/orders", axum::routing::get(proxy_request))
        .route("/api/orders/{id}", axum::routing::get(proxy_request))
        .route("/api/users", axum::routing::get(proxy_request))
        .route("/api/users/{id}", axum::routing::get(proxy_request))
        .route("/api/products", axum::routing::get(proxy_request))
        .route("/api/products/{id}", axum::routing::get(proxy_request))
        .layer(cors)
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state)
}
