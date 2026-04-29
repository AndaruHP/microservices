use axum::{
    extract::Json,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct ResilienceResponse {
    pub success: bool,
    pub message: String,
    pub details: Option<String>,
}

pub async fn circuit_breaker_endpoint(
    state: axum::extract::State<crate::AppState>,
) -> (StatusCode, Json<ResilienceResponse>) {
    let cb = &state.circuit_breaker;
    let can_execute = cb.can_execute().await;

    if !can_execute {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ResilienceResponse {
                success: false,
                message: "Circuit breaker is open".to_string(),
                details: Some(cb.get_state().await),
            }),
        );
    }

    let fail = *state.should_fail.read().await;
    if fail {
        cb.record_failure().await;
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ResilienceResponse {
                success: false,
                message: "External service failed".to_string(),
                details: Some(cb.get_state().await),
            }),
        )
    } else {
        cb.record_success().await;
        (
            StatusCode::OK,
            Json(ResilienceResponse {
                success: true,
                message: "External service succeeded".to_string(),
                details: Some(cb.get_state().await),
            }),
        )
    }
}

pub async fn bulkhead_endpoint(
    state: axum::extract::State<crate::AppState>,
) -> (StatusCode, Json<ResilienceResponse>) {
    let bulkhead = &state.bulkhead;
    let available = bulkhead.available_permits();
    let max = bulkhead.max_concurrent();

    match bulkhead.execute(|| async {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        "Processed".to_string()
    }).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ResilienceResponse {
                success: true,
                message: "Bulkhead: request processed".to_string(),
                details: Some(format!("{}/{} slots available", available, max)),
            }),
        ),
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ResilienceResponse {
                success: false,
                message: "Bulkhead limit reached".to_string(),
                details: Some(e),
            }),
        ),
    }
}

pub async fn rate_limiter_endpoint(
    state: axum::extract::State<crate::AppState>,
) -> (StatusCode, Json<ResilienceResponse>) {
    let limiter = &state.rate_limiter;
    let remaining = limiter.remaining().await;

    if limiter.allow().await {
        (
            StatusCode::OK,
            Json(ResilienceResponse {
                success: true,
                message: "Rate limiter: request allowed".to_string(),
                details: Some(format!("Remaining: {}", remaining)),
            }),
        )
    } else {
        (
            StatusCode::TOO_MANY_REQUESTS,
            Json(ResilienceResponse {
                success: false,
                message: "Rate limiter: request rejected".to_string(),
                details: Some("Rate limit exceeded".to_string()),
            }),
        )
    }
}

pub async fn time_limiter_endpoint(
    state: axum::extract::State<crate::AppState>,
) -> (StatusCode, Json<ResilienceResponse>) {
    let timeout_ms = state.timeout_ms;

    let future = async {
        tokio::time::sleep(tokio::time::Duration::from_millis(timeout_ms / 2)).await;
        Ok::<String, String>("Completed within time limit".to_string())
    };
    let result = crate::time_limiter::with_time_limit(future, timeout_ms).await;

    match result {
        Ok(msg) => (
            StatusCode::OK,
            Json(ResilienceResponse {
                success: true,
                message: "Time limiter: operation completed".to_string(),
                details: Some(msg),
            }),
        ),
        Err(e) => (
            StatusCode::GATEWAY_TIMEOUT,
            Json(ResilienceResponse {
                success: false,
                message: "Time limiter: operation timed out".to_string(),
                details: Some(e),
            }),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct RetryRequest {
    pub max_retries: u32,
}

pub async fn retry_endpoint(
    Json(req): Json<RetryRequest>,
) -> (StatusCode, Json<ResilienceResponse>) {
    let mut last_error = String::new();

    for attempt in 1..=req.max_retries {
        let success = attempt >= 3;
        if success {
            return (
                StatusCode::OK,
                Json(ResilienceResponse {
                    success: true,
                    message: "Retry: succeeded after attempts".to_string(),
                    details: Some(format!("Succeeded on attempt {}", attempt)),
                }),
            );
        }
        last_error = format!("Attempt {} failed", attempt);
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }

    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ResilienceResponse {
            success: false,
            message: "Retry: all attempts failed".to_string(),
            details: Some(last_error),
        }),
    )
}
