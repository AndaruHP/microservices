use deadpool_redis::{Config, Pool, Runtime};
use tracing;

pub type RedisPool = Pool;

pub async fn create_pool() -> Pool {
    let cfg = Config::from_url("redis://127.0.0.1:6379");
    let pool = cfg.create_pool(Some(Runtime::Tokio1)).expect("Failed to create Redis pool");

    let mut conn = pool.get().await.expect("Failed to get connection");
    let _: () = redis::cmd("PING")
        .query_async(&mut *conn)
        .await
        .expect("Failed to ping Redis");

    tracing::info!("Connected to Redis successfully");
    pool
}
