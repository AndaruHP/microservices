mod consumer;
mod handlers;
mod models;
mod producer;

use axum::routing::post;
use axum::Router;
use consumer::KafkaConsumer;
use producer::KafkaProducer;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_kafka=info".into()),
        )
        .init();

    let brokers = std::env::var("KAFKA_BROKERS").unwrap_or_else(|_| "localhost:9092".to_string());

    let producer = KafkaProducer::new(&brokers).expect("Failed to create Kafka producer");
    let consumer =
        KafkaConsumer::new(&brokers, "order-group", &["order-events"]).expect("Failed to create Kafka consumer");

    tokio::spawn(async move {
        consumer.run().await;
    });

    let app = Router::new()
        .route("/orders", post(handlers::create_order_with_kafka))
        .with_state(producer);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("Failed to bind port 8080");

    tracing::info!("Server running on http://0.0.0.0:8080");
    axum::serve(listener, app)
        .await
        .expect("Server failed");
}

#[cfg(test)]
mod tests {
    use crate::models::{CreateOrderRequest, OrderEvent};

    #[test]
    fn test_order_event_serialization() {
        let event = OrderEvent {
            order_id: "test-123".to_string(),
            item: "laptop".to_string(),
            quantity: 2,
            timestamp: "2024-01-01T00:00:00Z".to_string(),
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("laptop"));
        assert!(json.contains("test-123"));
    }

    #[test]
    fn test_create_order_request_deserialization() {
        let json = r#"{"item": "keyboard", "quantity": 3}"#;
        let req: CreateOrderRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.item, "keyboard");
        assert_eq!(req.quantity, Some(3));
    }
}
