# rust-saga

Saga pattern implementation with Transactional Outbox pattern for distributed order processing.

## Quick Start

```bash
# Start dependencies
docker compose up -d

# Run the service
cargo run
```

Server starts on `http://localhost:8086`.

## Tech Stack

| Component       | Library              |
|-----------------|----------------------|
| HTTP Server     | Axum 0.7             |
| Saga Orchestrator| Custom              |
| Message Broker  | rdkafka (Kafka)      |
| Database        | sqlx (PostgreSQL)    |
| Async Runtime   | Tokio                |

## What You'll Learn

- Saga orchestration with compensating transactions
- Transactional Outbox pattern for reliable event publishing
- 3-step saga: Payment → Inventory → Shipping
- Automatic compensation on failure
- Event listener with polling-based outbox processing

## API Endpoints

| Method | Endpoint          | Description              |
|--------|-------------------|--------------------------|
| POST   | /orders           | Create order (triggers saga) |
| GET    | /orders/{orderId} | Get order by ID          |

## Saga Steps

1. **Process Payment** - Validates and processes payment
2. **Reserve Inventory** - Reserves product inventory
3. **Schedule Shipping** - Schedules shipping for the order

### Compensation

- If inventory fails → refund payment
- If shipping fails → release inventory + refund payment

## Demo

```bash
# Start PostgreSQL + Kafka
docker compose up -d

# Start service
cargo run

# Create order (success path)
curl -X POST http://localhost:8086/orders \
  -H "Content-Type: application/json" \
  -d '{"customer_id":"cust-123","product_id":"prod-456","quantity":2,"total_price":59.98}'

# Create order (triggers compensation - invalid amount)
curl -X POST http://localhost:8086/orders \
  -H "Content-Type: application/json" \
  -d '{"customer_id":"cust-123","product_id":"prod-456","quantity":-1,"total_price":0}'

# Get order
curl http://localhost:8086/orders/{orderId}
```

## Project Structure

```
rust-saga/
├── Cargo.toml
├── docker-compose.yml   # PostgreSQL + Kafka
├── src/
│   ├── main.rs           # Entry point, Axum server
│   ├── order_service.rs  # Order CRUD operations
│   ├── saga_service.rs   # Saga orchestration + compensation
│   ├── outbox_service.rs # Transactional outbox
│   ├── event_listener.rs # Outbox event processor
│   ├── models.rs         # Order, OutboxEvent, SagaStep
│   └── repository.rs     # In-memory repositories
├── test.http
└── README.md
```
