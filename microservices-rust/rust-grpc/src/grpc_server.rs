use tonic::{Request, Response, Status, Streaming};
use tokio_stream::{Stream, StreamExt};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::info;
use uuid::Uuid;

use crate::proto::order::order_service_server::OrderService;
use crate::proto::order::{
    ChatMessage, CreateOrderRequest, CreateOrderResponse, GetOrdersRequest, Order,
    ProcessOrderRequest, ProcessOrderResponse,
};

pub struct OrderServiceImpl {
    orders: Arc<Mutex<HashMap<String, Vec<Order>>>>,
}

impl OrderServiceImpl {
    pub fn new() -> Self {
        Self {
            orders: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

type OrderStream = Pin<Box<dyn Stream<Item = Result<Order, Status>> + Send>>;
type ChatStream = Pin<Box<dyn Stream<Item = Result<ChatMessage, Status>> + Send>>;

#[tonic::async_trait]
impl OrderService for OrderServiceImpl {
    async fn create_order(
        &self,
        request: Request<CreateOrderRequest>,
    ) -> Result<Response<CreateOrderResponse>, Status> {
        let req = request.into_inner();
        let order_id = Uuid::new_v4().to_string();

        info!("Creating order {} for {}", order_id, req.customer);

        let order = Order {
            order_id: order_id.clone(),
            customer: req.customer.clone(),
            item: req.item,
            quantity: req.quantity,
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        let mut orders = self.orders.lock().await;
        orders
            .entry(req.customer)
            .or_default()
            .push(order);

        Ok(Response::new(CreateOrderResponse {
            order_id,
            status: "created".to_string(),
        }))
    }

    type GetOrdersByCustomerStream = OrderStream;

    async fn get_orders_by_customer(
        &self,
        request: Request<GetOrdersRequest>,
    ) -> Result<Response<Self::GetOrdersByCustomerStream>, Status> {
        let customer = request.into_inner().customer;
        let orders = self.orders.lock().await;
        let customer_orders = orders.get(&customer).cloned().unwrap_or_default();

        let stream = tokio_stream::iter(
            customer_orders
                .into_iter()
                .map(Ok)
                .collect::<Vec<Result<Order, Status>>>(),
        );

        Ok(Response::new(Box::pin(stream) as Self::GetOrdersByCustomerStream))
    }

    async fn process_orders(
        &self,
        request: Request<Streaming<ProcessOrderRequest>>,
    ) -> Result<Response<ProcessOrderResponse>, Status> {
        let mut stream = request.into_inner();
        let mut processed = 0u32;

        while let Some(req) = stream.next().await {
            let req = req?;
            info!("Processing order {}: {}", req.order_id, req.action);
            processed += 1;
        }

        Ok(Response::new(ProcessOrderResponse {
            processed,
            summary: format!("Processed {} orders", processed),
        }))
    }

    type ChatStream = ChatStream;

    async fn chat(
        &self,
        request: Request<Streaming<ChatMessage>>,
    ) -> Result<Response<Self::ChatStream>, Status> {
        let mut stream = request.into_inner();
        let (tx, rx) = tokio::sync::mpsc::channel(32);

        tokio::spawn(async move {
            while let Some(msg) = stream.next().await {
                match msg {
                    Ok(message) => {
                        info!("Chat: {} - {}", message.sender, message.content);
                        let response = ChatMessage {
                            sender: "server".to_string(),
                            content: format!("Echo: {}", message.content),
                            timestamp: chrono::Utc::now().timestamp(),
                        };
                        if tx.send(Ok(response)).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        tracing::error!("Chat stream error: {}", e);
                        break;
                    }
                }
            }
        });

        let output = tokio_stream::wrappers::ReceiverStream::new(rx);
        Ok(Response::new(Box::pin(output) as Self::ChatStream))
    }
}
