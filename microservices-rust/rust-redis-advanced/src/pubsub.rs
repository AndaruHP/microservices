use deadpool_redis::Pool;
use crate::models::{Notification, ApiResponse};
use axum::{
    extract::{Json, State},
    http::StatusCode,
};

pub async fn notify(
    State(pool): State<Pool>,
    Json(notification): Json<Notification>,
) -> (StatusCode, Json<ApiResponse<String>>) {
    let mut conn = match pool.get().await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Redis error: {}", e))),
            );
        }
    };

    let result: Result<i32, _> = redis::cmd("PUBLISH")
        .arg(&notification.channel)
        .arg(&notification.message)
        .query_async(&mut *conn)
        .await;

    match result {
        Ok(subscribers) => (
            StatusCode::OK,
            Json(ApiResponse::success(
                format!("Message published to {} subscribers", subscribers),
                "Notification sent".to_string(),
            )),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Failed to publish: {}", e))),
        ),
    }
}
