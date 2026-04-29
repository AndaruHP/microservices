use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AppConfig {
    pub amqp_url: String,
    pub exchange: String,
    pub queue: String,
    pub dlx_exchange: String,
    pub dlq_queue: String,
    pub routing_key: String,
    pub dlx_routing_key: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            amqp_url: "amqp://guest:guest@localhost:5672".to_string(),
            exchange: "order_exchange".to_string(),
            queue: "order_queue".to_string(),
            dlx_exchange: "order_dlx".to_string(),
            dlq_queue: "order_dlq".to_string(),
            routing_key: "order.create".to_string(),
            dlx_routing_key: "order.dead".to_string(),
        }
    }
}
