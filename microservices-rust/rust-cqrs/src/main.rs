mod models;
mod command_handler;
mod query_handler;
mod aggregate;
mod event_store;

use axum::{routing::{post, get, put, delete}, Router, extract::State};
use event_store::EventStore;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let event_store = EventStore::new();

    let app = Router::new()
        .route("/products", post(command_handler::create_product))
        .route("/products/{id}", get(query_handler::get_product))
        .route("/products/{id}", put(command_handler::update_product))
        .route("/products/{id}", delete(command_handler::delete_product))
        .route("/products", get(query_handler::list_products))
        .with_state(event_store);

    tracing::info!("CQRS server starting on port 8087");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8087").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregate::ProductAggregate;
    use crate::models::ProductEvent;
    use chrono::Utc;

    #[test]
    fn test_create_product_aggregate() {
        let mut aggregate = ProductAggregate::new();
        let event = aggregate.create("1".into(), "Test".into(), 10.0, 5);

        match &event {
            ProductEvent::ProductCreated { product_id, name, price, quantity, .. } => {
                assert_eq!(product_id, "1");
                assert_eq!(name, "Test");
                assert_eq!(*price, 10.0);
                assert_eq!(*quantity, 5);
            }
            _ => panic!("Expected ProductCreated event"),
        }

        assert!(aggregate.get_product().is_some());
    }

    #[test]
    fn test_update_product_aggregate() {
        let mut aggregate = ProductAggregate::new();
        aggregate.create("1".into(), "Test".into(), 10.0, 5);

        let event = aggregate.update("1", Some("Updated".into()), Some(20.0), None);
        assert!(event.is_some());

        let product = aggregate.get_product().unwrap();
        assert_eq!(product.name, "Updated");
        assert_eq!(product.price, 20.0);
        assert_eq!(product.quantity, 5);
    }

    #[test]
    fn test_delete_product_aggregate() {
        let mut aggregate = ProductAggregate::new();
        aggregate.create("1".into(), "Test".into(), 10.0, 5);

        let event = aggregate.delete("1");
        assert!(event.is_some());
        assert!(aggregate.get_product().is_none());
    }

    #[test]
    fn test_load_from_events() {
        let events = vec![
            ProductEvent::ProductCreated {
                product_id: "1".into(),
                name: "Test".into(),
                price: 10.0,
                quantity: 5,
                timestamp: Utc::now(),
            },
            ProductEvent::ProductUpdated {
                product_id: "1".into(),
                name: Some("Updated".into()),
                price: None,
                quantity: None,
                timestamp: Utc::now(),
            },
        ];

        let mut aggregate = ProductAggregate::new();
        aggregate.load(&events);

        let product = aggregate.get_product().unwrap();
        assert_eq!(product.name, "Updated");
        assert_eq!(product.price, 10.0);
    }
}
