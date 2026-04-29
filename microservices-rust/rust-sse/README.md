# rust-sse

Server-Sent Events (SSE) service with real-time event streaming, type filtering, and backpressure handling.

## Quick Start

```bash
cargo run
```

Server starts on `http://localhost:8085`. Events stream automatically every 2 seconds.

## Tech Stack

| Component       | Library              |
|-----------------|----------------------|
| HTTP Server     | Axum 0.7             |
| SSE             | axum-extra (SSE)     |
| Async Streams   | tokio-stream + futures|
| UUID Generation | uuid                 |

## What You'll Learn

- SSE streaming with `axum::sse`
- Real-time event broadcasting via `tokio::sync::broadcast`
- Path parameter filtering
- Backpressure handling with channel buffering
- Event dashboard with vanilla JavaScript

## API Endpoints

| Method | Endpoint              | Description              |
|--------|-----------------------|--------------------------|
| GET    | /stream/events        | Stream all events (SSE)  |
| GET    | /stream/events/{type} | Stream filtered events   |
| GET    | /events               | Event dashboard (HTML)   |
| GET    | /events/count         | Active subscriber count  |

## Demo

```bash
# Start server
cargo run

# Stream all events
curl -N http://localhost:8085/stream/events

# Stream only order events
curl -N http://localhost:8085/stream/events/order

# Open dashboard in browser
open http://localhost:8085/events

# Check subscriber count
curl http://localhost:8085/events/count
```

## Project Structure

```
rust-sse/
├── Cargo.toml
├── src/
│   ├── main.rs          # Entry point, event generator
│   ├── event_service.rs # Broadcast channel service
│   ├── sse_handler.rs   # SSE stream handlers
│   └── models.rs        # Event, EventFilter
├── test.http
└── README.md
```
