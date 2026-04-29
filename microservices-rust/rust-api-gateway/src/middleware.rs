use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::body::Body;
use axum::extract::State;
use axum::middleware::Next;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::config::GatewayConfig;

#[derive(Clone)]
pub struct GatewayState {
    pub config: Arc<GatewayConfig>,
    pub circuit_breaker: Arc<Mutex<CircuitBreaker>>,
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

pub async fn circuit_breaker_middleware(
    State(state): State<GatewayState>,
    request: axum::extract::Request,
    next: Next,
) -> Response {
    let mut breaker = state.circuit_breaker.lock().await;
    if !breaker.can_execute() {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "Service temporarily unavailable (circuit breaker open)",
        )
            .into_response();
    }
    drop(breaker);

    let response = next.run(request).await;
    if response.status().is_server_error() {
        let mut breaker = state.circuit_breaker.lock().await;
        breaker.record_failure();
    } else {
        let mut breaker = state.circuit_breaker.lock().await;
        breaker.record_success();
    }
    response
}
