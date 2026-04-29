# rust-rabbitmq

RabbitMQ producer/consumer with DLQ, topic exchange, and manual ack.

## Quick Start

```bash
docker compose up -d
cargo run
```

## Tech Stack

- **HTTP:** Axum
- **RabbitMQ:** lapin + tokio
- **Async:** tokio
- **Serialization:** serde

## What You'll Learn

- TopicExchange routing with lapin
- Dead Letter Exchange (DLX) setup
- Manual message acknowledgment
- Queue binding with routing keys

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /messages | Publish message to RabbitMQ |

## Demo

```bash
docker compose up -d
cargo run

curl -X POST http://localhost:8081/messages \
  -H "Content-Type: application/json" \
  -d '{"content": "test order"}'
```

## Project Structure

```
src/
  main.rs       — Entry point, Axum router
  config.rs     — App configuration
  producer.rs   — RabbitMQ producer with TopicExchange
  consumer.rs   — Consumer with manual ack
  dlq.rs        — Dead letter queue consumer
  handlers.rs   — HTTP handlers
  models.rs     — Request/response types
```
