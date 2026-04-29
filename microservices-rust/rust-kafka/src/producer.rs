use rdkafka::producer::{FutureProducer, FutureRecord};
use rdkafka::util::Timeout;
use std::sync::Arc;
use std::time::Duration;
use tracing::info;

use crate::models::{AppError, OrderEvent};

#[derive(Clone)]
pub struct KafkaProducer {
    producer: Arc<FutureProducer>,
}

impl KafkaProducer {
    pub fn new(brokers: &str) -> Result<Self, AppError> {
        let producer: FutureProducer = rdkafka::config::ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("message.timeout.ms", "5000")
            .create()
            .map_err(|e| AppError::ProducerError(e.to_string()))?;

        info!("Kafka producer connected to {}", brokers);
        Ok(Self {
            producer: Arc::new(producer),
        })
    }

    pub async fn send_order(&self, topic: &str, event: &OrderEvent) -> Result<(), AppError> {
        let payload = serde_json::to_string(event)
            .map_err(|e| AppError::SerializationError(e.to_string()))?;

        let delivery = self
            .producer
            .send(
                FutureRecord::to(topic)
                    .payload(&payload)
                    .key(&event.order_id),
                Timeout::After(Duration::from_secs(5)),
            )
            .await
            .map_err(|(e, _)| AppError::ProducerError(e.to_string()))?;

        let (partition, offset) = delivery;
        info!(
            "Order {} sent to partition {} offset {}",
            event.order_id, partition, offset
        );

        Ok(())
    }
}
