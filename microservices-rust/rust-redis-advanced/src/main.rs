mod models;
mod redis_config;
mod lock_service;
mod rate_limiter;
mod cache_service;
mod pubsub;

use axum::{routing::{get, post, delete}, Router};
use redis_config::create_pool;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let pool = create_pool().await;

    let app = Router::new()
        .route("/data/{key}", get(cache_service::get_data))
        .route("/data/{key}", post(cache_service::set_data))
        .route("/data/{key}", delete(cache_service::delete_data))
        .route("/data/notify", post(pubsub::notify))
        .route("/rate-limit/{client_id}", get(rate_limiter::check_rate_limit))
        .route("/locks/acquire/{lock_key}", post(lock_service::acquire_lock))
        .route("/locks/execute/{lock_key}", post(lock_service::execute_with_lock))
        .with_state(pool);

    tracing::info!("Redis Advanced server starting on port 8088");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8088").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_rate_limit_constants() {
        const RATE_LIMIT: i64 = 10;
        const RATE_WINDOW: u64 = 60;
        assert_eq!(RATE_LIMIT, 10);
        assert_eq!(RATE_WINDOW, 60);
    }

    #[test]
    fn test_lock_key_format() {
        let lock_key = "test_lock";
        let full_key = format!("lock:{}", lock_key);
        assert_eq!(full_key, "lock:test_lock");
    }

    #[test]
    fn test_rate_limit_key_format() {
        let client_id = "client_1";
        let key = format!("rate_limit:{}", client_id);
        assert_eq!(key, "rate_limit:client_1");
    }
}
