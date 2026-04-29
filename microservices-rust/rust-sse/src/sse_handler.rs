use axum::extract::Path;
use axum::response::sse::{Event, Sse};
use axum::Extension;
use futures::stream::{self, Stream};
use std::convert::Infallible;
use tokio::sync::broadcast;

use crate::event_service::EventService;

pub async fn stream_events(
    Extension(service): Extension<EventService>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = service.subscribe();

    let stream = stream::unfold(rx, |rx| async move {
        let mut rx = rx;
        loop {
            match rx.recv().await {
                Ok(event) => {
                    let sse_event = Event::default()
                        .id(event.id.clone())
                        .event(event.event_type.clone())
                        .json_data(&event)
                        .unwrap_or_default();
                    return Some((Ok(sse_event), rx));
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!("Subscriber lagged behind by {} events", n);
                    continue;
                }
                Err(broadcast::error::RecvError::Closed) => {
                    return None;
                }
            }
        }
    });

    Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(std::time::Duration::from_secs(10))
            .text("keep-alive"),
    )
}

pub async fn stream_events_by_type(
    Path(event_type): Path<String>,
    Extension(service): Extension<EventService>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = service.subscribe();

    let stream = stream::unfold((rx, event_type.clone()), |(mut rx, filter_type)| async move {
        loop {
            match rx.recv().await {
                Ok(event) if event.event_type == filter_type => {
                    let sse_event = Event::default()
                        .id(event.id.clone())
                        .event(event.event_type.clone())
                        .json_data(&event)
                        .unwrap_or_default();
                    return Some((Ok(sse_event), (rx, filter_type)));
                }
                Ok(_) => continue,
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!("Subscriber lagged behind by {} events", n);
                    continue;
                }
                Err(broadcast::error::RecvError::Closed) => {
                    return None;
                }
            }
        }
    });

    Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(std::time::Duration::from_secs(10))
            .text("keep-alive"),
    )
}

pub async fn events_page() -> &'static str {
    r#"<!DOCTYPE html>
<html>
<head><title>Event Stream Dashboard</title></head>
<body>
<h1>Real-time Event Feed</h1>
<div id="events"></div>
<script>
const evtSource = new EventSource("/stream/events");
const eventsDiv = document.getElementById("events");
evtSource.onmessage = (event) => {
    const div = document.createElement("div");
    div.textContent = event.data;
    div.style.padding = "8px";
    div.style.borderBottom = "1px solid #ccc";
    eventsDiv.prepend(div);
};
evtSource.onerror = () => {
    const div = document.createElement("div");
    div.textContent = "Connection lost";
    div.style.color = "red";
    eventsDiv.prepend(div);
};
</script>
</body>
</html>"#
}

pub async fn events_count(Extension(service): Extension<EventService>) -> axum::Json<serde_json::Value> {
    let count = service.subscriber_count();
    axum::Json(serde_json::json!({ "subscribers": count }))
}
