mod grpc_interceptor;
mod grpc_server;
mod models;
mod rest_gateway;

pub mod proto {
    pub mod order {
        tonic::include_proto!("order");
    }
}

use grpc_interceptor::logging_interceptor;
use grpc_server::OrderServiceImpl;
use rest_gateway::{create_order_rest, get_orders_rest};
use tonic::transport::Server;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_grpc=info".into()),
        )
        .init();

    let grpc_service = OrderServiceImpl::new();

    let grpc_addr = "0.0.0.0:9090".parse().expect("Invalid gRPC address");
    let svc = proto::order::order_service_server::OrderServiceServer::with_interceptor(
        grpc_service,
        logging_interceptor,
    );

    let grpc_server = Server::builder()
        .add_service(svc)
        .serve_with_shutdown(grpc_addr, async {
            tokio::signal::ctrl_c().await.ok();
        });

    let app = axum::Router::new()
        .route("/api/orders", axum::routing::post(create_order_rest))
        .route("/api/orders/{customer}", axum::routing::get(get_orders_rest));

    let http_addr: std::net::SocketAddr = "0.0.0.0:8083".parse().expect("Invalid HTTP address");
    let http_server = axum::serve(
        tokio::net::TcpListener::bind(http_addr)
            .await
            .expect("Failed to bind 8083"),
        app,
    );

    tracing::info!("gRPC server running on http://0.0.0.0:9090");
    tracing::info!("REST gateway running on http://0.0.0.0:8083");

    tokio::select! {
        _ = grpc_server => tracing::info!("gRPC server stopped"),
        _ = http_server => tracing::info!("HTTP server stopped"),
    }
}

#[cfg(test)]
mod tests {
    use crate::models::CreateOrderRequest;

    #[test]
    fn test_create_order_request_deserialization() {
        let json = r#"{"customer": "alice", "item": "laptop", "quantity": 1}"#;
        let req: CreateOrderRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.customer, "alice");
        assert_eq!(req.item, "laptop");
        assert_eq!(req.quantity, 1);
    }
}
