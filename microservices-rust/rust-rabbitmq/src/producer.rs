use lapin::{Channel, Connection, ConnectionProperties, options::*, ExchangeKind, BasicProperties};
use futures_util::stream::StreamExt;
use tracing::info;

use crate::config::AppConfig;
use crate::models::{AppError, MessageEvent};

pub struct RabbitMqProducer {
    channel: Channel,
    config: AppConfig,
}

impl Clone for RabbitMqProducer {
    fn clone(&self) -> Self {
        Self {
            channel: self.channel.clone(),
            config: self.config.clone(),
        }
    }
}

impl RabbitMqProducer {
    pub async fn new(config: AppConfig) -> Result<Self, AppError> {
        let conn = Connection::connect(&config.amqp_url, ConnectionProperties::default())
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        let channel = conn
            .create_channel()
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        channel
            .exchange_declare(
                &config.exchange,
                ExchangeKind::Topic,
                ExchangeDeclareOptions::default(),
                Default::default(),
            )
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        let queue = channel
            .queue_declare(
                &config.queue,
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                Default::default(),
            )
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        channel
            .queue_bind(
                queue.name().as_str(),
                &config.exchange,
                &config.routing_key,
                QueueBindOptions::default(),
                Default::default(),
            )
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        info!(
            "RabbitMQ producer connected, exchange={}, queue={}",
            config.exchange, config.queue
        );

        Ok(Self { channel, config })
    }

    pub async fn publish(&self, event: &MessageEvent) -> Result<(), AppError> {
        let payload =
            serde_json::to_vec(event).map_err(|e| AppError::SerializationError(e.to_string()))?;

        self.channel
            .basic_publish(
                &self.config.exchange,
                &self.config.routing_key,
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default()
                    .with_content_type("application/json".into())
                    .with_delivery_mode(2),
            )
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        info!("Message published: {}", event.message_id);
        Ok(())
    }
}
