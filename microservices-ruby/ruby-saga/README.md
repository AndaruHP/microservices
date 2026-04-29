# ruby-saga

Saga pattern with Transactional Outbox, built on Sinatra, PostgreSQL, and Kafka.

## Quick Start

```bash
cd ruby-saga
docker-compose up -d    # PostgreSQL + Kafka
bundle install
ruby app.rb
```

## Tech Stack

- **HTTP**: Sinatra
- **Database**: PostgreSQL (via Sequel ORM)
- **Messaging**: Kafka (via ruby-kafka)
- **Pattern**: Saga + Transactional Outbox

## What You'll Learn

- Saga pattern for distributed transactions
- Transactional Outbox pattern
- Compensation (rollback) in sagas
- Event-driven architecture with Kafka
- Multi-step orchestration

## Saga Steps

| Step | Action | Compensation |
|------|--------|-------------|
| 1 | Create Order | Cancel Order |
| 2 | Process Payment | Refund Payment |
| 3 | Ship Order | Cancel Order |

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Service info |
| POST | `/orders` | Create order (triggers saga) |
| GET | `/orders/:id` | Get order by ID |
| GET | `/orders` | List all orders |

## Demo

```bash
# Create an order (runs full saga)
curl -X POST http://localhost:8086/orders \
  -H "Content-Type: application/json" \
  -d '{"customer": "John", "items": [{"product": "Widget", "quantity": 2, "price": 29.99}], "total": 59.98}'

# Check order status
curl http://localhost:8086/orders/YOUR_ORDER_ID
```

## Project Structure

```
ruby-saga/
├── Gemfile
├── config.ru
├── app.rb             # Sinatra entry point
├── order_service.rb   # Order creation
├── saga_service.rb    # Saga orchestration + compensation
├── outbox_service.rb  # Transactional outbox publisher
├── event_listener.rb  # Kafka event listener
├── models.rb          # Sequel models
├── repository.rb      # Data access layer
├── docker-compose.yml # PostgreSQL + Kafka
├── test.http
└── README.md
```
