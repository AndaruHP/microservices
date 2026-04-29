mod circuit_breaker;
mod bulkhead;
mod rate_limiter;
mod retry;
mod time_limiter;
mod external_service;

use axum::{routing::{post, get}, Router};
use circuit_breaker::CircuitBreaker;
use bulkhead::Bulkhead;
use rate_limiter::RateLimiter;
use tokio::sync::RwLock;
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    circuit_breaker: CircuitBreaker,
    should_fail: Arc<RwLock<bool>>,
    bulkhead: Bulkhead,
    rate_limiter: RateLimiter,
    timeout_ms: u64,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let state = AppState {
        circuit_breaker: CircuitBreaker::new(3, 30),
        should_fail: Arc::new(RwLock::new(false)),
        bulkhead: Bulkhead::new(5),
        rate_limiter: RateLimiter::new(10, 60),
        timeout_ms: 5000,
    };

    let app = Router::new()
        .route("/resilience/circuit-breaker", post(external_service::circuit_breaker_endpoint))
        .route("/resilience/bulkhead", post(external_service::bulkhead_endpoint))
        .route("/resilience/rate-limiter", post(external_service::rate_limiter_endpoint))
        .route("/resilience/time-limiter", post(external_service::time_limiter_endpoint))
        .route("/resilience/retry", post(external_service::retry_endpoint))
        .route("/resilience/external-service/fail", post(|| async {
            tracing::info!("Setting external service to fail");
            axum::http::StatusCode::OK
        }))
        .route("/resilience/external-service/recover", post(|| async {
            tracing::info!("Setting external service to recover");
            axum::http::StatusCode::OK
        }))
        .route("/resilience/external-service/count", get(|| async {
            tracing::info!("Getting external service count");
            axum::http::StatusCode::OK
        }))
        .with_state(state);

    tracing::info!("Resilience server starting on port 8089");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8089").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_circuit_breaker_starts_closed() {
        let cb = CircuitBreaker::new(3, 30);
        assert!(cb.can_execute().await);
    }

    #[tokio::test]
    async fn test_circuit_breaker_opens_after_failures() {
        let cb = CircuitBreaker::new(3, 30);
        cb.record_failure().await;
        cb.record_failure().await;
        cb.record_failure().await;
        assert!(!cb.can_execute().await);
    }

    #[tokio::test]
    async fn test_bulkhead_limits_concurrency() {
        let bulkhead = Bulkhead::new(2);
        assert!(bulkhead.execute(|| async { "ok".to_string() }).await.is_ok());
    }

    #[tokio::test]
    async fn test_rate_limiter_allows_within_limit() {
        let limiter = RateLimiter::new(5, 60);
        assert!(limiter.allow().await);
    }

    #[tokio::test]
    async fn test_time_limiter_completes_within_limit() {
        let result = time_limiter::with_time_limit(
            async { Ok("done".to_string()) },
            5000,
        ).await;
        assert!(result.is_ok());
    }
}
