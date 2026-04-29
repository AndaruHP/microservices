use axum::http::StatusCode;
use axum::Json;
use crate::models::HealthResponse;
use std::time::Instant;

#[derive(Clone)]
pub struct HealthChecker {
    start_time: Instant,
}

impl HealthChecker {
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
        }
    }

    pub fn check(&self) -> HealthResponse {
        HealthResponse {
            status: "healthy".to_string(),
            uptime_seconds: self.start_time.elapsed().as_secs(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

pub async fn health_handler(
    state: axum::extract::State<HealthChecker>,
) -> (StatusCode, Json<HealthResponse>) {
    let health = state.check();
    (StatusCode::OK, Json(health))
}
