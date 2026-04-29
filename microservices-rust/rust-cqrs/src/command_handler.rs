use axum::{
    extract::{Path, Json, State},
    http::StatusCode,
};
use uuid::Uuid;
use crate::aggregate::ProductAggregate;
use crate::event_store::EventStore;
use crate::models::{
    ApiResponse, CreateProductCommand, UpdateProductCommand, Product,
};

pub async fn create_product(
    State(event_store): State<EventStore>,
    Json(cmd): Json<CreateProductCommand>,
) -> (StatusCode, Json<ApiResponse<Product>>) {
    let product_id = Uuid::new_v4().to_string();
    let mut aggregate = ProductAggregate::new();
    let event = aggregate.create(product_id, cmd.name.clone(), cmd.price, cmd.quantity);

    let pid = event.product_id();
    event_store.append(&pid, event).await;

    let product = aggregate.get_product().unwrap().clone();
    (
        StatusCode::CREATED,
        Json(ApiResponse::success(product, "Product created successfully".to_string())),
    )
}

pub async fn update_product(
    State(event_store): State<EventStore>,
    Path(id): Path<String>,
    Json(cmd): Json<UpdateProductCommand>,
) -> (StatusCode, Json<ApiResponse<Product>>) {
    let events = event_store.get_events(&id).await;
    let mut aggregate = ProductAggregate::new();
    aggregate.load(&events);

    if aggregate.get_product().is_none() {
        return (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Product not found".to_string())),
        );
    }

    if let Some(event) = aggregate.update(&id, cmd.name.clone(), cmd.price, cmd.quantity) {
        event_store.append(&id, event).await;
    }

    let product = aggregate.get_product().unwrap().clone();
    (
        StatusCode::OK,
        Json(ApiResponse::success(product, "Product updated successfully".to_string())),
    )
}

pub async fn delete_product(
    State(event_store): State<EventStore>,
    Path(id): Path<String>,
) -> (StatusCode, Json<ApiResponse<()>>) {
    let events = event_store.get_events(&id).await;
    let mut aggregate = ProductAggregate::new();
    aggregate.load(&events);

    if aggregate.get_product().is_none() {
        return (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Product not found".to_string())),
        );
    }

    if let Some(event) = aggregate.delete(&id) {
        event_store.append(&id, event).await;
    }

    (
        StatusCode::OK,
        Json(ApiResponse::success((), "Product deleted successfully".to_string())),
    )
}
