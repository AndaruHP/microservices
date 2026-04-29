use std::sync::Arc;
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct Bulkhead {
    semaphore: Arc<Semaphore>,
    max_concurrent: u32,
}

impl Bulkhead {
    pub fn new(max_concurrent: u32) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_concurrent as usize)),
            max_concurrent,
        }
    }

    pub async fn execute<F, Fut, T>(&self, f: F) -> Result<T, String>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = T>,
    {
        match self.semaphore.try_acquire() {
            Ok(_permit) => {
                let result = f().await;
                Ok(result)
            }
            Err(_) => Err("Bulkhead limit reached - too many concurrent requests".to_string()),
        }
    }

    pub fn available_permits(&self) -> usize {
        self.semaphore.available_permits()
    }

    pub fn max_concurrent(&self) -> u32 {
        self.max_concurrent
    }
}
