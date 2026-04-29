# nodejs-saga

Saga orchestration with Transactional Outbox pattern using PostgreSQL and Kafka.

## Quick Start

```bash
# Start infrastructure
docker-compose up -d

# Install and run
npm install
npm start
```

Service runs on **http://localhost:8086**

## Tech Stack

| Technology | Purpose |
|---|---|
| Express | HTTP server |
| KafkaJS | Event streaming |
| pg (node-postgres) | PostgreSQL client |
| PostgreSQL | Persistent storage |
| Kafka | Event bus |
| Jest + Supertest | Testing |

## What You'll Learn

- Saga orchestration pattern
- Transactional Outbox pattern
- Compensation actions for rollback
- Event-driven architecture with Kafka
- Multi-step distributed transactions

## API Endpoints

| Method | Endpoint | Description |
|---|---|---|
| POST | /orders | Create a new order (triggers saga) |
| GET | /orders/{orderId} | Get order status and saga progress |

## Saga Steps

| Step | Action | Compensation |
|---|---|---|
| 1 | Validate Order | No-op |
| 2 | Reserve Inventory | Release reservation |
| 3 | Process Payment | Refund payment |

## Demo

```bash
# Create order (triggers saga)
curl -X POST http://localhost:8086/orders \
  -H "Content-Type: application/json" \
  -d '{"itemId": "item_001", "quantity": 2, "customerEmail": "user@example.com"}'

# Check order status
curl http://localhost:8086/orders/{orderId}
```

## Project Structure

```
src/
  index.js            # Express entry point
  orderService.js     # Order creation and status
  sagaService.js      # Saga orchestration + compensation
  outboxService.js    # Transactional outbox
  eventListener.js    # Outbox polling
  repository.js       # In-memory order store
  models.js           # Constants
docker-compose.yml    # PostgreSQL + Kafka + Zookeeper
```
