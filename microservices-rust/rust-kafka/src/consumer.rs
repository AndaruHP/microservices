use rdkafka::consumer::{Consumer, DefaultConsumerContext, StreamConsumer};
use rdkafka::message::Message;
use rdkafka::ClientConfig;
use tracing::info;

use crate::models::AppError;

pub struct KafkaConsumer {
    _consumer: StreamConsumer<DefaultConsumerContext>,
}

impl KafkaConsumer {
    pub fn new(brokers: &str, group_id: &str, topics: &[&str]) -> Result<Self, AppError> {
        let consumer: StreamConsumer<DefaultConsumerContext> = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("group.id", group_id)
            .set("enable.auto.commit", "true")
            .set("auto.offset.reset", "earliest")
            .create()
            .map_err(|e| AppError::ConsumerError(e.to_string()))?;

        consumer
            .subscribe(topics)
            .map_err(|e| AppError::ConsumerError(e.to_string()))?;

        info!(
            "Kafka consumer connected to {} subscribed to {:?}",
            brokers, topics
        );

        Ok(Self {
            _consumer: consumer,
        })
    }

    pub async fn run(&self) {
        let consumer = &self._consumer;
        loop {
            match consumer.recv().await {
                Ok(message) => {
                    if let Some(payload) = message.payload() {
                        let payload_str = String::from_utf8_lossy(payload);
                        info!(
                            "Consumed from {:?}:{}, key={:?}: {}",
                            message.topic(),
                            message.partition(),
                            message.key(),
                            payload_str
                        );
                    }
                }
                Err(e) => {
                    tracing::error!("Consumer error: {}", e);
                }
            }
        }
    }
}
