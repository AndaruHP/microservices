use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteConfig {
    pub prefix: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    pub routes: Vec<RouteConfig>,
    pub rate_limit_per_second: u64,
    pub circuit_breaker_threshold: u32,
    pub timeout_ms: u64,
}

impl Default for GatewayConfig {
    fn default() -> Self {
        GatewayConfig {
            routes: vec![
                RouteConfig {
                    prefix: "/api/orders".into(),
                    target: "http://localhost:8081".into(),
                },
                RouteConfig {
                    prefix: "/api/users".into(),
                    target: "http://localhost:8082".into(),
                },
                RouteConfig {
                    prefix: "/api/products".into(),
                    target: "http://localhost:8083".into(),
                },
            ],
            rate_limit_per_second: 100,
            circuit_breaker_threshold: 5,
            timeout_ms: 5000,
        }
    }
}
