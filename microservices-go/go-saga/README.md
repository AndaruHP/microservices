# go-saga

Saga pattern implementation with Transactional Outbox built with Go, Gin, and PostgreSQL.

## Quick Start

```bash
# Start dependencies
docker compose up -d

# Run the service
go mod tidy
go run .
```

Server runs on `http://localhost:8086`.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP | Gin |
| Database | PostgreSQL |
| Kafka | confluent-kafka-go |
| Logging | slog |

## What You'll Learn

- Saga orchestration pattern
- Transactional Outbox pattern
- Compensation logic for rollback
- Event-driven architecture
- PostgreSQL persistence

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/orders` | Create order (triggers saga) |
| GET | `/orders/:orderId` | Get order status |
| GET | `/health` | Health check |

## Demo

```bash
# Create an order
curl -X POST http://localhost:8086/orders \
  -H "Content-Type: application/json" \
  -d '{"customer": "Alice", "amount": 99.99}'

# Check order status
curl http://localhost:8086/orders/YOUR_ORDER_ID
```

## Project Structure

```
go-saga/
├── main.go            # Gin server entry
├── order_service.go   # Order CRUD handlers
├── saga_service.go    # Saga orchestration
├── outbox_service.go  # Transactional outbox
├── event_listener.go  # Outbox event processor
├── models.go          # Data models
├── repository.go      # PostgreSQL persistence
├── docker-compose.yml # PostgreSQL + Kafka
├── test.http          # HTTP test file
└── README.md
```
