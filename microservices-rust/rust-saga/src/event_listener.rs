use crate::models::OutboxEvent;
use crate::outbox_service::OutboxService;
use tokio::time::{interval, Duration};

pub struct EventListener {
    outbox: OutboxService,
}

impl EventListener {
    pub fn new(outbox: OutboxService) -> Self {
        EventListener { outbox }
    }

    pub async fn start_polling(&self) {
        tracing::info!("Starting outbox event listener (polling mode)");
        let mut poll_interval = interval(Duration::from_secs(5));

        loop {
            poll_interval.tick().await;
            let events = self.outbox.get_unprocessed().await;

            for event in events {
                match self.process_event(&event).await {
                    Ok(()) => {
                        if let Err(e) = self.outbox.mark_processed(&event.id).await {
                            tracing::error!(event_id = %event.id, error = %e, "Failed to mark event as processed");
                        }
                    }
                    Err(e) => {
                        tracing::error!(event_id = %event.id, error = %e, "Failed to process event");
                    }
                }
            }
        }
    }

    async fn process_event(&self, event: &OutboxEvent) -> Result<(), String> {
        tracing::info!(
            event_id = %event.id,
            event_type = %event.event_type,
            aggregate_id = %event.aggregate_id,
            "Processing outbox event"
        );

        match event.event_type.as_str() {
            "PaymentConfirmed" => {
                tracing::info!("Payment confirmed for order {}", event.aggregate_id);
            }
            "PaymentFailed" => {
                tracing::warn!("Payment failed for order {}", event.aggregate_id);
            }
            "InventoryReserved" => {
                tracing::info!("Inventory reserved for order {}", event.aggregate_id);
            }
            "InventoryReleased" => {
                tracing::info!("Inventory released for order {}", event.aggregate_id);
            }
            "ShippingScheduled" => {
                tracing::info!("Shipping scheduled for order {}", event.aggregate_id);
            }
            "ShippingFailed" => {
                tracing::warn!("Shipping failed for order {}", event.aggregate_id);
            }
            "OrderCompleted" => {
                tracing::info!("Order completed: {}", event.aggregate_id);
            }
            "PaymentRefunded" => {
                tracing::info!("Payment refunded for order {}", event.aggregate_id);
            }
            _ => {
                tracing::warn!("Unknown event type: {}", event.event_type);
            }
        }

        Ok(())
    }
}
