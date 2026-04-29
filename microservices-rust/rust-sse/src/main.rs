mod event_service;
mod models;
mod sse_handler;

use axum::extract::Extension;
use axum::routing::get;
use axum::Router;
use event_service::EventService;
use models::Event;
use std::net::SocketAddr;
use tokio::time::{interval, Duration};
use tracing_subscriber::prelude::*;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_sse=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let service = EventService::new(1024);
    let service_clone = service.clone();

    tokio::spawn(async move {
        let mut interval = interval(Duration::from_secs(2));
        let event_types = vec!["order", "payment", "shipping", "notification", "inventory"];
        let mut counter = 0;
        loop {
            interval.tick().await;
            counter += 1;
            let event_type = event_types[counter % event_types.len()];
            let event = Event::new(
                event_type.to_string(),
                format!("Event #{} - {} event data", counter, event_type),
            );
            service_clone.publish(event).await;
        }
    });

    let app = Router::new()
        .route("/stream/events", get(sse_handler::stream_events))
        .route("/stream/events/{type}", get(sse_handler::stream_events_by_type))
        .route("/events", get(sse_handler::events_page))
        .route("/events/count", get(sse_handler::events_count))
        .layer(Extension(service));

    let addr = SocketAddr::from(([0, 0, 0, 0], 8085));
    tracing::info!("SSE server listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_events_count() {
        let service = EventService::new(1024);
        let app = Router::new()
            .route("/events/count", get(sse_handler::events_count))
            .layer(Extension(service));

        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/events/count")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_events_page() {
        let service = EventService::new(1024);
        let app = Router::new()
            .route("/events", get(sse_handler::events_page))
            .layer(Extension(service));

        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/events")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}
