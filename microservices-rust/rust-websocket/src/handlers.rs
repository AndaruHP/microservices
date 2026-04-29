use axum::Json;
use tracing::info;

use crate::models::{ApiResponse, CreateRoomRequest};
use crate::room::{create_room, delete_room, list_rooms};

pub async fn create_room_handler(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    Json(payload): Json<CreateRoomRequest>,
) -> Result<Json<ApiResponse>, (axum::http::StatusCode, String)> {
    info!("Creating room: {}", payload.name);
    create_room(&state.rooms, payload.name.clone())
        .await
        .map_err(|e| (axum::http::StatusCode::BAD_REQUEST, e))?;

    Ok(Json(ApiResponse {
        success: true,
        message: format!("Room '{}' created", payload.name),
    }))
}

pub async fn list_rooms_handler(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
) -> Json<Vec<String>> {
    Json(list_rooms(&state.rooms).await)
}

pub async fn delete_room_handler(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    axum::extract::Path(name): axum::extract::Path<String>,
) -> Result<Json<ApiResponse>, (axum::http::StatusCode, String)> {
    info!("Deleting room: {}", name);
    delete_room(&state.rooms, &name)
        .await
        .map_err(|e| (axum::http::StatusCode::NOT_FOUND, e))?;

    Ok(Json(ApiResponse {
        success: true,
        message: format!("Room '{}' deleted", name),
    }))
}
