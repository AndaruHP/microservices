use std::sync::Arc;
use tokio::sync::RwLock;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq)]
pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
}

impl std::fmt::Display for CircuitState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CircuitState::Closed => write!(f, "Closed"),
            CircuitState::Open => write!(f, "Open"),
            CircuitState::HalfOpen => write!(f, "HalfOpen"),
        }
    }
}

#[derive(Clone)]
pub struct CircuitBreaker {
    state: Arc<RwLock<CircuitState>>,
    failure_count: Arc<RwLock<u32>>,
    success_count: Arc<RwLock<u32>>,
    last_failure_time: Arc<RwLock<Option<DateTime<Utc>>>>,
    failure_threshold: u32,
    recovery_timeout_secs: u64,
}

impl CircuitBreaker {
    pub fn new(failure_threshold: u32, recovery_timeout_secs: u64) -> Self {
        Self {
            state: Arc::new(RwLock::new(CircuitState::Closed)),
            failure_count: Arc::new(RwLock::new(0)),
            success_count: Arc::new(RwLock::new(0)),
            last_failure_time: Arc::new(RwLock::new(None)),
            failure_threshold,
            recovery_timeout_secs,
        }
    }

    pub async fn can_execute(&self) -> bool {
        let state = self.state.read().await;
        match *state {
            CircuitState::Closed => true,
            CircuitState::Open => {
                let last_failure = self.last_failure_time.read().await;
                if let Some(time) = *last_failure {
                    let elapsed = Utc::now().signed_duration_since(time).num_seconds() as u64;
                    if elapsed >= self.recovery_timeout_secs {
                        drop(last_failure);
                        drop(state);
                        let mut state = self.state.write().await;
                        *state = CircuitState::HalfOpen;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            CircuitState::HalfOpen => true,
        }
    }

    pub async fn record_success(&self) {
        let mut failures = self.failure_count.write().await;
        let mut successes = self.success_count.write().await;
        *successes += 1;

        let state = self.state.read().await;
        if *state == CircuitState::HalfOpen && *successes >= 3 {
            drop(state);
            let mut state = self.state.write().await;
            *state = CircuitState::Closed;
            *failures = 0;
            *successes = 0;
        }
    }

    pub async fn record_failure(&self) {
        let mut failures = self.failure_count.write().await;
        let mut successes = self.success_count.write().await;
        *failures += 1;
        *successes = 0;

        let mut last_failure = self.last_failure_time.write().await;
        *last_failure = Some(Utc::now());

        if *failures >= self.failure_threshold {
            let mut state = self.state.write().await;
            *state = CircuitState::Open;
        }
    }

    pub async fn get_state(&self) -> String {
        let state = self.state.read().await;
        let failures = self.failure_count.read().await;
        format!("State: {}, Failures: {}", *state, *failures)
    }
}
