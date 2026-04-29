mod models;
mod user_service;
mod user_handler;
mod repository;

use axum::{routing::{get, post, put, delete}, Router};
use sqlx::postgres::PgPoolOptions;
use user_service::UserService;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/reactive_db".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    let user_service = UserService::new(pool.clone());
    user_service.init_db().await.expect("Failed to initialize database");

    let app = Router::new()
        .route("/users", post(user_handler::create_user))
        .route("/users/{id}", get(user_handler::get_user))
        .route("/users/{id}", put(user_handler::update_user))
        .route("/users/{id}", delete(user_handler::delete_user))
        .route("/users/search", get(user_handler::search_users))
        .route("/users/stream", get(user_handler::stream_users))
        .route("/users/count", get(user_handler::count_users))
        .route("/users/bulk", post(user_handler::bulk_create_users))
        .with_state(pool);

    tracing::info!("Reactive server starting on port 8090");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8090").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_user_model_serialization() {
        use crate::models::{User, CreateUserRequest};
        use chrono::NaiveDateTime;

        let user = User {
            id: "test-id".to_string(),
            name: "Test User".to_string(),
            email: "test@example.com".to_string(),
            age: 25,
            created_at: NaiveDateTime::from_timestamp_opt(0, 0).unwrap(),
        };

        let json = serde_json::to_string(&user).unwrap();
        assert!(json.contains("Test User"));
        assert!(json.contains("test@example.com"));
    }

    #[test]
    fn test_create_user_request() {
        use crate::models::CreateUserRequest;

        let req = CreateUserRequest {
            name: "Test".to_string(),
            email: "test@test.com".to_string(),
            age: 30,
        };

        assert_eq!(req.name, "Test");
        assert_eq!(req.email, "test@test.com");
        assert_eq!(req.age, 30);
    }
}
