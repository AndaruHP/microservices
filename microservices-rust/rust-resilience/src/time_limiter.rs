use std::time::Duration;
use tokio::time::timeout;

pub async fn with_time_limit<Fut, T>(future: Fut, limit_ms: u64) -> Result<T, String>
where
    Fut: std::future::Future<Output = Result<T, String>>,
{
    match timeout(Duration::from_millis(limit_ms), future).await {
        Ok(result) => result,
        Err(_) => Err(format!("Operation timed out after {}ms", limit_ms)),
    }
}
