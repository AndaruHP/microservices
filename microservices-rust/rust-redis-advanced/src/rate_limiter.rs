use deadpool_redis::Pool;
use crate::models::{RateLimitResponse, ApiResponse};
use axum::{
    extract::{Path, Json, State},
    http::StatusCode,
};

const RATE_LIMIT: i64 = 10;
const RATE_WINDOW: u64 = 60;

pub async fn check_rate_limit(
    State(pool): State<Pool>,
    Path(client_id): Path<String>,
) -> (StatusCode, Json<ApiResponse<RateLimitResponse>>) {
    let mut conn = match pool.get().await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Redis error: {}", e))),
            );
        }
    };

    let key = format!("rate_limit:{}", client_id);

    let count: Result<i64, _> = redis::cmd("INCR")
        .arg(&key)
        .query_async(&mut *conn)
        .await;

    let count = count.unwrap_or(1);

    if count == 1 {
        let _: () = redis::cmd("EXPIRE")
            .arg(&key)
            .arg(RATE_WINDOW)
            .query_async(&mut *conn)
            .await
            .unwrap_or_default();
    }

    let allowed = count <= RATE_LIMIT;
    let remaining = if allowed { RATE_LIMIT - count } else { 0 };

    (
        StatusCode::OK,
        Json(ApiResponse::success(
            RateLimitResponse {
                client_id,
                allowed,
                remaining,
                limit: RATE_LIMIT,
            },
            if allowed {
                "Request allowed".to_string()
            } else {
                "Rate limit exceeded".to_string()
            },
        )),
    )
}
