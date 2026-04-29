use std::time::Duration;
use tokio::time::sleep;

pub async fn retry_with_backoff<F, Fut, T>(
    mut f: F,
    max_retries: u32,
    base_delay_ms: u64,
) -> Result<T, String>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, String>>,
{
    let mut last_error = String::from("No attempts made");

    for attempt in 1..=max_retries {
        match f().await {
            Ok(result) => return Ok(result),
            Err(e) => {
                last_error = e;
                if attempt < max_retries {
                    let delay = base_delay_ms * attempt as u64;
                    sleep(Duration::from_millis(delay)).await;
                }
            }
        }
    }

    Err(format!("All {} retries failed. Last error: {}", max_retries, last_error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[tokio::test]
    async fn test_retry_succeeds_eventually() {
        let counter = AtomicU32::new(0);

        let result = retry_with_backoff(
            || async {
                let count = counter.fetch_add(1, Ordering::SeqCst);
                if count >= 2 {
                    Ok("success")
                } else {
                    Err("failed".to_string())
                }
            },
            5,
            10,
        )
        .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "success");
    }
}
