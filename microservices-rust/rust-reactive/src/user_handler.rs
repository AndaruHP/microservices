use sqlx::{Pool, Postgres};
use crate::repository::UserRepository;
use crate::models::{User, CreateUserRequest, UpdateUserRequest, BulkUserRequest, ApiResponse};
use axum::{
    extract::{Query, Json, State},
    http::StatusCode,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

pub type AppState = Pool<Postgres>;

pub async fn create_user(
    State(pool): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> (StatusCode, Json<ApiResponse<User>>) {
    let repo = UserRepository::new(pool);
    match repo.create(&req).await {
        Ok(user) => (
            StatusCode::CREATED,
            Json(ApiResponse::success(user, "User created".to_string())),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Failed to create user: {}", e))),
        ),
    }
}

pub async fn get_user(
    State(pool): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> (StatusCode, Json<ApiResponse<User>>) {
    let repo = UserRepository::new(pool);
    match repo.get_by_id(&id).await {
        Ok(Some(user)) => (
            StatusCode::OK,
            Json(ApiResponse::success(user, "User found".to_string())),
        ),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("User not found".to_string())),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        ),
    }
}

pub async fn update_user(
    State(pool): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
    Json(req): Json<UpdateUserRequest>,
) -> (StatusCode, Json<ApiResponse<User>>) {
    let repo = UserRepository::new(pool);
    match repo.update(&id, &req).await {
        Ok(Some(user)) => (
            StatusCode::OK,
            Json(ApiResponse::success(user, "User updated".to_string())),
        ),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("User not found".to_string())),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        ),
    }
}

pub async fn delete_user(
    State(pool): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> (StatusCode, Json<ApiResponse<()>>) {
    let repo = UserRepository::new(pool);
    match repo.delete(&id).await {
        Ok(true) => (
            StatusCode::OK,
            Json(ApiResponse::success((), "User deleted".to_string())),
        ),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("User not found".to_string())),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        ),
    }
}

pub async fn search_users(
    State(pool): State<AppState>,
    Query(params): Query<SearchQuery>,
) -> (StatusCode, Json<ApiResponse<Vec<User>>>) {
    let repo = UserRepository::new(pool);
    match repo.search(&params.q).await {
        Ok(users) => (
            StatusCode::OK,
            Json(ApiResponse::success(users, "Search results".to_string())),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        ),
    }
}

pub async fn stream_users(
    State(pool): State<AppState>,
) -> (StatusCode, Json<ApiResponse<Vec<User>>>) {
    let repo = UserRepository::new(pool);
    match repo.get_all_stream().await {
        Ok(users) => (
            StatusCode::OK,
            Json(ApiResponse::success(users, "User stream".to_string())),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        ),
    }
}

pub async fn count_users(
    State(pool): State<AppState>,
) -> (StatusCode, Json<ApiResponse<i64>>) {
    let repo = UserRepository::new(pool);
    match repo.count().await {
        Ok(count) => (
            StatusCode::OK,
            Json(ApiResponse::success(count, "User count".to_string())),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        ),
    }
}

pub async fn bulk_create_users(
    State(pool): State<AppState>,
    Json(req): Json<BulkUserRequest>,
) -> (StatusCode, Json<ApiResponse<Vec<User>>>) {
    let repo = UserRepository::new(pool);
    match repo.bulk_create(&req.users).await {
        Ok(users) => (
            StatusCode::CREATED,
            Json(ApiResponse::success(users.clone(), format!("{} users created", users.len()))),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Bulk create failed: {}", e))),
        ),
    }
}
