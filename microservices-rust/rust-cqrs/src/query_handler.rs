use axum::{
    extract::{Path, Json, State},
    http::StatusCode,
};
use crate::aggregate::ProductAggregate;
use crate::event_store::EventStore;
use crate::models::{ApiResponse, Product};

pub async fn get_product(
    State(event_store): State<EventStore>,
    Path(id): Path<String>,
) -> (StatusCode, Json<ApiResponse<Product>>) {
    let events = event_store.get_events(&id).await;
    let mut aggregate = ProductAggregate::new();
    aggregate.load(&events);

    match aggregate.get_product() {
        Some(product) => (
            StatusCode::OK,
            Json(ApiResponse::success(product.clone(), "Product found".to_string())),
        ),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Product not found".to_string())),
        ),
    }
}

pub async fn list_products(
    State(event_store): State<EventStore>,
) -> (StatusCode, Json<ApiResponse<Vec<Product>>>) {
    let product_ids = event_store.get_all_product_ids().await;
    let mut products = Vec::new();

    for id in product_ids {
        let events = event_store.get_events(&id).await;
        let mut aggregate = ProductAggregate::new();
        aggregate.load(&events);
        if let Some(product) = aggregate.get_product() {
            products.push(product.clone());
        }
    }

    (
        StatusCode::OK,
        Json(ApiResponse::success(products, "Products retrieved".to_string())),
    )
}
