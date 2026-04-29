use lapin::{Channel, Connection, ConnectionProperties, options::*, BasicProperties};
use futures_util::stream::StreamExt;
use tracing::info;

use crate::config::AppConfig;
use crate::models::AppError;

pub struct RabbitMqConsumer {
    _channel: Channel,
}

impl RabbitMqConsumer {
    pub async fn new(config: &AppConfig) -> Result<Self, AppError> {
        let conn = Connection::connect(&config.amqp_url, ConnectionProperties::default())
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        let channel = conn
            .create_channel()
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        channel
            .basic_qos(1, BasicQosOptions { global: false })
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        let mut consumer = channel
            .basic_consume(
                &config.queue,
                "order-consumer",
                BasicConsumeOptions {
                    no_ack: false,
                    ..Default::default()
                },
                Default::default(),
            )
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        tokio::spawn(async move {
            while let Some(delivery) = consumer.next().await {
                let delivery = delivery.expect("Error in consumer");
                let payload = String::from_utf8_lossy(&delivery.data);
                info!("Consumed: {}", payload);

                delivery
                    .ack(BasicAckOptions::default())
                    .await
                    .expect("Failed to ack");
            }
        });

        info!("RabbitMQ consumer started on queue: {}", config.queue);

        Ok(Self {
            _channel: channel,
        })
    }
}
