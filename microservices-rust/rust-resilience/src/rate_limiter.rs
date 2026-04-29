use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::{Instant, Duration};

#[derive(Clone)]
pub struct RateLimiter {
    requests: Arc<Mutex<Vec<Instant>>>,
    max_requests: usize,
    window: Duration,
}

impl RateLimiter {
    pub fn new(max_requests: usize, window_secs: u64) -> Self {
        Self {
            requests: Arc::new(Mutex::new(Vec::new())),
            max_requests,
            window: Duration::from_secs(window_secs),
        }
    }

    pub async fn allow(&self) -> bool {
        let mut requests = self.requests.lock().await;
        let now = Instant::now();

        requests.retain(|&time| now.duration_since(time) < self.window);

        if requests.len() < self.max_requests {
            requests.push(now);
            true
        } else {
            false
        }
    }

    pub async fn remaining(&self) -> usize {
        let requests = self.requests.lock().await;
        self.max_requests.saturating_sub(requests.len())
    }
}
