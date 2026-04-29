# rust-tracing

HTTP service with distributed tracing via OpenTelemetry and Jaeger.

## Quick Start

```bash
docker compose up -d
cargo run
```

Access Jaeger UI: http://localhost:16686

## Tech Stack

- **HTTP**: Axum
- **Tracing**: opentelemetry + tracing-opentelemetry + jaeger
- **Backend**: Jaeger all-in-one (UI at 16686)
- **Port**: 8092

## What You'll Learn

- Distributed tracing with OpenTelemetry
- Span lifecycle and context propagation
- Structured tracing with `#[tracing::instrument]`
- Trace attribute injection
- Jaeger integration

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /orders | Create a new order |
| GET | /orders/{orderId} | Get order by ID |

## Demo

```bash
# Create an order
curl -X POST http://localhost:8092/orders \
  -H "Content-Type: application/json" \
  -d '{"product":"Laptop","quantity":1,"price":999.99}'

# View traces in Jaeger: http://localhost:16686
```

## Project Structure

```
src/
  main.rs             — Entry point, Axum server, tracing init
  tracing.rs          — OpenTelemetry + Jaeger setup
  order_service.rs    — Order business logic
  order_handler.rs    — HTTP handlers with #[instrument]
  models.rs           — Order, request/response types
docker-compose.yml    — Jaeger all-in-one
test.http
```
