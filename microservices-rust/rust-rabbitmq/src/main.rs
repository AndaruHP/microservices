mod config;
mod consumer;
mod dlq;
mod handlers;
mod models;
mod producer;

use axum::routing::post;
use axum::Router;
use config::AppConfig;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_rabbitmq=info".into()),
        )
        .init();

    let config = AppConfig {
        amqp_url: std::env::var("AMQP_URL")
            .unwrap_or_else(|_| "amqp://guest:guest@localhost:5672".to_string()),
        ..Default::default()
    };

    let producer = producer::RabbitMqProducer::new(config.clone())
        .await
        .expect("Failed to create RabbitMQ producer");

    consumer::RabbitMqConsumer::new(&config)
        .await
        .expect("Failed to create RabbitMQ consumer");

    dlq::DeadLetterQueue::new(&config)
        .await
        .expect("Failed to create DLQ consumer");

    let app = Router::new()
        .route("/messages", post(handlers::create_message))
        .with_state(producer);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8081")
        .await
        .expect("Failed to bind port 8081");

    tracing::info!("Server running on http://0.0.0.0:8081");
    axum::serve(listener, app)
        .await
        .expect("Server failed");
}

#[cfg(test)]
mod tests {
    use crate::config::AppConfig;
    use crate::models::MessageEvent;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.exchange, "order_exchange");
        assert_eq!(config.queue, "order_queue");
    }

    #[test]
    fn test_message_event_serialization() {
        let event = MessageEvent {
            message_id: "msg-123".to_string(),
            content: "test".to_string(),
            timestamp: "2024-01-01T00:00:00Z".to_string(),
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("msg-123"));
    }
}
