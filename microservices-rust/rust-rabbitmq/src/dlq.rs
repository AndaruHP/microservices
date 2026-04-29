use lapin::{Channel, Connection, ConnectionProperties, options::*, ExchangeKind};
use futures_util::stream::StreamExt;
use tracing::info;

use crate::config::AppConfig;
use crate::models::AppError;

pub struct DeadLetterQueue {
    _channel: Channel,
}

impl DeadLetterQueue {
    pub async fn new(config: &AppConfig) -> Result<Self, AppError> {
        let conn = Connection::connect(&config.amqp_url, ConnectionProperties::default())
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        let channel = conn
            .create_channel()
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        channel
            .exchange_declare(
                &config.dlx_exchange,
                ExchangeKind::Topic,
                ExchangeDeclareOptions::default(),
                Default::default(),
            )
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        let queue = channel
            .queue_declare(
                &config.dlq_queue,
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
                &config.dlx_exchange,
                &config.dlx_routing_key,
                QueueBindOptions::default(),
                Default::default(),
            )
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        let mut consumer = channel
            .basic_consume(
                &config.dlq_queue,
                "dlq-consumer",
                BasicConsumeOptions {
                    no_ack: true,
                    ..Default::default()
                },
                Default::default(),
            )
            .await
            .map_err(|e| AppError::RabbitMqError(e.to_string()))?;

        tokio::spawn(async move {
            while let Some(delivery) = consumer.next().await {
                let delivery = delivery.expect("Error in DLQ consumer");
                let payload = String::from_utf8_lossy(&delivery.data);
                info!("Dead letter consumed: {}", payload);
            }
        });

        info!("DLQ consumer started on queue: {}", config.dlq_queue);

        Ok(Self {
            _channel: channel,
        })
    }
}
