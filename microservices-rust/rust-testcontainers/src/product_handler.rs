use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use crate::models::{CreateProductRequest, UpdateProductRequest, Product, ProductResponse, ErrorResponse};
use crate::product_service::ProductService;

#[derive(Clone)]
pub struct AppState {
    pub service: ProductService,
}

pub async fn create_product(
    State(state): State<AppState>,
    Json(request): Json<CreateProductRequest>,
) -> (StatusCode, Json<Result<ProductResponse, ErrorResponse>>) {
    match state.service.create_product(request.name, request.price, request.stock) {
        Ok(product) => {
            let response = ProductResponse {
                id: product.id.clone(),
                message: "Product created successfully".to_string(),
                product,
            };
            (StatusCode::CREATED, Json(Ok(response)))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Err(ErrorResponse { error: e.to_string() })),
        ),
    }
}

pub async fn get_product(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> (StatusCode, Json<Result<Product, ErrorResponse>>) {
    match state.service.get_product(&id) {
        Ok(Some(product)) => (StatusCode::OK, Json(Ok(product))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(Err(ErrorResponse { error: "Product not found".to_string() })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Err(ErrorResponse { error: e.to_string() })),
        ),
    }
}

pub async fn update_product(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Json(request): Json<UpdateProductRequest>,
) -> (StatusCode, Json<Result<Product, ErrorResponse>>) {
    match state.service.update_product(&id, request) {
        Ok(Some(product)) => (StatusCode::OK, Json(Ok(product))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(Err(ErrorResponse { error: "Product not found".to_string() })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Err(ErrorResponse { error: e.to_string() })),
        ),
    }
}

pub async fn delete_product(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> (StatusCode, Json<Result<String, ErrorResponse>>) {
    match state.service.delete_product(&id) {
        Ok(true) => (StatusCode::OK, Json(Ok("Product deleted".to_string()))),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(Err(ErrorResponse { error: "Product not found".to_string() })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Err(ErrorResponse { error: e.to_string() })),
        ),
    }
}
