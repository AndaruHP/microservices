use deadpool_redis::Pool;
use crate::models::{DataEntry, ApiResponse};
use axum::{
    extract::{Path, Json, State},
    http::StatusCode,
};

pub async fn get_data(
    State(pool): State<Pool>,
    Path(key): Path<String>,
) -> (StatusCode, Json<ApiResponse<DataEntry>>) {
    let mut conn = match pool.get().await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Redis error: {}", e))),
            );
        }
    };

    let value: Result<Option<String>, _> = redis::cmd("GET")
        .arg(&key)
        .query_async(&mut *conn)
        .await;

    match value {
        Ok(Some(v)) => (
            StatusCode::OK,
            Json(ApiResponse::success(
                DataEntry { key, value: v, ttl: None },
                "Data retrieved".to_string(),
            )),
        ),
        _ => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Key not found".to_string())),
        ),
    }
}

pub async fn set_data(
    State(pool): State<Pool>,
    Path(key): Path<String>,
    Json(entry): Json<DataEntry>,
) -> (StatusCode, Json<ApiResponse<DataEntry>>) {
    let mut conn = match pool.get().await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Redis error: {}", e))),
            );
        }
    };

    let result: Result<(), ()> = if let Some(ttl) = entry.ttl {
        let _: Result<(), _> = redis::cmd("SETEX")
            .arg(&key)
            .arg(ttl)
            .arg(&entry.value)
            .query_async(&mut *conn)
            .await;
        Ok(())
    } else {
        let _: Result<(), _> = redis::cmd("SET")
            .arg(&key)
            .arg(&entry.value)
            .query_async(&mut *conn)
            .await;
        Ok(())
    };

    match result {
        Ok(()) => (
            StatusCode::OK,
            Json(ApiResponse::success(entry, "Data stored".to_string())),
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error("Failed to store data".to_string())),
        ),
    }
}

pub async fn delete_data(
    State(pool): State<Pool>,
    Path(key): Path<String>,
) -> (StatusCode, Json<ApiResponse<()>>) {
    let mut conn = match pool.get().await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Redis error: {}", e))),
            );
        }
    };

    let result: Result<i32, _> = redis::cmd("DEL")
        .arg(&key)
        .query_async(&mut *conn)
        .await;

    match result {
        Ok(1) => (
            StatusCode::OK,
            Json(ApiResponse::success((), "Data deleted".to_string())),
        ),
        _ => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Key not found".to_string())),
        ),
    }
}
