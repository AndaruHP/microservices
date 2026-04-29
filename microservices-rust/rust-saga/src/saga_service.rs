use serde_json::json;
use uuid::Uuid;

use crate::models::{CreateOrderRequest, Order, OrderStatus, SagaStep};
use crate::outbox_service::OutboxService;
use crate::repository::OrderRepository;

#[derive(Clone)]
pub struct SagaService {
    order_repo: OrderRepository,
    outbox: OutboxService,
}

impl SagaService {
    pub fn new(order_repo: OrderRepository, outbox: OutboxService) -> Self {
        SagaService { order_repo, outbox }
    }

    pub async fn execute_order_saga(&self, request: CreateOrderRequest) -> Result<Order, String> {
        let order_id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let product_id = request.product_id.clone();
        let customer_id = request.customer_id.clone();

        let order = Order {
            id: order_id.clone(),
            customer_id,
            product_id: product_id.clone(),
            quantity: request.quantity,
            total_price: request.total_price,
            status: OrderStatus::Pending,
            created_at: now.clone(),
            updated_at: now,
        };

        self.order_repo.save(order.clone()).await?;
        self.order_repo.update_status(&order_id, OrderStatus::Processing).await?;

        let mut steps: Vec<SagaStep> = Vec::new();

        // Step 1: Process Payment
        tracing::info!(order_id = %order_id, "Step 1: Processing payment");
        match self.process_payment(&order_id, request.total_price).await {
            Ok(()) => {
                self.order_repo.update_status(&order_id, OrderStatus::PaymentConfirmed).await?;
                steps.push(SagaStep { step_name: "payment".into(), status: "success".into(), compensated: false, error: None });
                let _ = self.outbox.publish("PaymentConfirmed", &order_id, &json!({ "amount": request.total_price })).await;
            }
            Err(e) => {
                self.order_repo.update_status(&order_id, OrderStatus::PaymentFailed).await?;
                steps.push(SagaStep { step_name: "payment".into(), status: "failed".into(), compensated: false, error: Some(e.clone()) });
                let _ = self.outbox.publish("PaymentFailed", &order_id, &json!({ "error": e })).await;
                return Err(format!("Payment failed: {}", e));
            }
        }

        // Step 2: Reserve Inventory
        tracing::info!(order_id = %order_id, "Step 2: Reserving inventory");
        match self.reserve_inventory(&order_id, &product_id, request.quantity).await {
            Ok(()) => {
                self.order_repo.update_status(&order_id, OrderStatus::InventoryReserved).await?;
                steps.push(SagaStep { step_name: "inventory".into(), status: "success".into(), compensated: false, error: None });
                let _ = self.outbox.publish("InventoryReserved", &order_id, &json!({ "product_id": product_id, "quantity": request.quantity })).await;
            }
            Err(e) => {
                self.order_repo.update_status(&order_id, OrderStatus::InventoryFailed).await?;
                steps.push(SagaStep { step_name: "inventory".into(), status: "failed".into(), compensated: false, error: Some(e.clone()) });
                let _ = self.outbox.publish("InventoryFailed", &order_id, &json!({ "error": e })).await;
                let _ = self.compensate_payment(&order_id, request.total_price).await;
                steps.push(SagaStep { step_name: "compensate_payment".into(), status: "success".into(), compensated: true, error: None });
                return Err(format!("Inventory reservation failed, payment compensated: {}", e));
            }
        }

        // Step 3: Schedule Shipping
        tracing::info!(order_id = %order_id, "Step 3: Scheduling shipping");
        match self.schedule_shipping(&order_id, &product_id).await {
            Ok(()) => {
                self.order_repo.update_status(&order_id, OrderStatus::ShippingScheduled).await?;
                steps.push(SagaStep { step_name: "shipping".into(), status: "success".into(), compensated: false, error: None });
                let _ = self.outbox.publish("ShippingScheduled", &order_id, &json!({ "product_id": product_id })).await;
            }
            Err(e) => {
                self.order_repo.update_status(&order_id, OrderStatus::ShippingFailed).await?;
                steps.push(SagaStep { step_name: "shipping".into(), status: "failed".into(), compensated: false, error: Some(e.clone()) });
                let _ = self.outbox.publish("ShippingFailed", &order_id, &json!({ "error": e })).await;
                let _ = self.compensate_inventory(&order_id, &product_id, request.quantity).await;
                steps.push(SagaStep { step_name: "compensate_inventory".into(), status: "success".into(), compensated: true, error: None });
                let _ = self.compensate_payment(&order_id, request.total_price).await;
                steps.push(SagaStep { step_name: "compensate_payment".into(), status: "success".into(), compensated: true, error: None });
                return Err(format!("Shipping failed, inventory and payment compensated: {}", e));
            }
        }

        self.order_repo.update_status(&order_id, OrderStatus::Completed).await?;
        let _ = self.outbox.publish("OrderCompleted", &order_id, &json!({ "steps": steps })).await;

        let mut final_order = self.order_repo.find_by_id(&order_id).await?.unwrap();
        final_order.status = OrderStatus::Completed;
        Ok(final_order)
    }

    async fn process_payment(&self, order_id: &str, amount: f64) -> Result<(), String> {
        tracing::info!(order_id = %order_id, amount = amount, "Processing payment");
        if amount <= 0.0 {
            return Err("Invalid payment amount".into());
        }
        Ok(())
    }

    async fn reserve_inventory(&self, order_id: &str, product_id: &str, quantity: i32) -> Result<(), String> {
        tracing::info!(order_id = %order_id, product_id = %product_id, quantity = quantity, "Reserving inventory");
        if quantity <= 0 {
            return Err("Invalid quantity".into());
        }
        Ok(())
    }

    async fn schedule_shipping(&self, order_id: &str, product_id: &str) -> Result<(), String> {
        tracing::info!(order_id = %order_id, product_id = %product_id, "Scheduling shipping");
        Ok(())
    }

    async fn compensate_payment(&self, order_id: &str, amount: f64) -> Result<(), String> {
        tracing::info!(order_id = %order_id, amount = amount, "Compensating payment (refund)");
        let _ = self.outbox.publish("PaymentRefunded", order_id, &json!({ "amount": amount })).await;
        Ok(())
    }

    async fn compensate_inventory(&self, order_id: &str, product_id: &str, quantity: i32) -> Result<(), String> {
        tracing::info!(order_id = %order_id, product_id = %product_id, quantity = quantity, "Compensating inventory (release)");
        let _ = self.outbox.publish("InventoryReleased", order_id, &json!({ "product_id": product_id, "quantity": quantity })).await;
        Ok(())
    }
}
