use deadpool_redis::Pool;
use uuid::Uuid;
use crate::models::{LockResponse, ApiResponse};
use axum::{
    extract::{Path, Json, State},
    http::StatusCode,
};

pub async fn acquire_lock(
    State(pool): State<Pool>,
    Path(lock_key): Path<String>,
) -> (StatusCode, Json<ApiResponse<LockResponse>>) {
    let mut conn = match pool.get().await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Redis error: {}", e))),
            );
        }
    };

    let token = Uuid::new_v4().to_string();
    let lock_key_full = format!("lock:{}", lock_key);

    let result: Result<Option<String>, _> = redis::cmd("SET")
        .arg(&lock_key_full)
        .arg(&token)
        .arg("NX")
        .arg("EX")
        .arg("10")
        .query_async(&mut *conn)
        .await;

    match result {
        Ok(Some(_)) => (
            StatusCode::OK,
            Json(ApiResponse::success(
                LockResponse {
                    lock_key,
                    acquired: true,
                    token: Some(token),
                },
                "Lock acquired".to_string(),
            )),
        ),
        _ => (
            StatusCode::CONFLICT,
            Json(ApiResponse::success(
                LockResponse {
                    lock_key,
                    acquired: false,
                    token: None,
                },
                "Lock already held".to_string(),
            )),
        ),
    }
}

pub async fn execute_with_lock(
    State(pool): State<Pool>,
    Path(lock_key): Path<String>,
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

    let token = Uuid::new_v4().to_string();
    let lock_key_full = format!("lock:{}", lock_key);

    let result: Result<Option<String>, _> = redis::cmd("SET")
        .arg(&lock_key_full)
        .arg(&token)
        .arg("NX")
        .arg("EX")
        .arg("10")
        .query_async(&mut *conn)
        .await;

    match result {
        Ok(Some(_)) => {
            tracing::info!("Executing critical section for lock: {}", lock_key);

            let _: () = redis::cmd("DEL")
                .arg(&lock_key_full)
                .query_async(&mut *conn)
                .await
                .unwrap_or_default();

            (
                StatusCode::OK,
                Json(ApiResponse::success(
                    format!("Executed with lock: {}", lock_key),
                    "Lock acquired, executed, and released".to_string(),
                )),
            )
        }
        _ => (
            StatusCode::CONFLICT,
            Json(ApiResponse::error("Could not acquire lock".to_string())),
        ),
    }
}
