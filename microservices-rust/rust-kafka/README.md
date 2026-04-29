# rust-kafka

Kafka producer/consumer microservice with Axum HTTP API.

## Quick Start

```bash
docker compose up -d
cargo run
```

## Tech Stack

- **HTTP:** Axum
- **Kafka:** rdkafka + tokio
- **Async:** tokio
- **Serialization:** serde

## What You'll Learn

- Kafka producer with acks and delivery confirmation
- Kafka consumer with consumer groups and auto-commit
- Integrating async Kafka clients with Axum handlers
- Error handling with thiserror

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /orders | Create order, produces to Kafka |

## Demo

```bash
# Start infrastructure
docker compose up -d

# Run service
cargo run

# Create order
curl -X POST http://localhost:8080/orders \
  -H "Content-Type: application/json" \
  -d '{"item": "laptop", "quantity": 2}'
```

## Project Structure

```
src/
  main.rs       — Entry point, Axum router
  producer.rs   — Kafka producer
  consumer.rs   — Kafka consumer with group
  handlers.rs   — HTTP handlers
  models.rs     — Request/response types
```
