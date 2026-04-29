# Python Saga Service

FastAPI Saga pattern implementation with Transactional Outbox, Kafka integration, and PostgreSQL.

## Quick Start

```bash
cd python-saga
docker-compose up -d
pip install -r requirements.txt
uvicorn main:app --port 8086
```

## Tech Stack

- **FastAPI** — Async HTTP framework
- **kafka-python** — Kafka producer/consumer
- **SQLAlchemy** — ORM for PostgreSQL
- **asyncpg** — Async PostgreSQL driver
- **uvicorn** — ASGI server

## What You'll Learn

- Saga orchestration pattern
- Transactional Outbox pattern
- Event-driven compensation
- Multi-step distributed transactions
- Kafka event publishing

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/orders` | Create order (triggers saga) |
| GET | `/orders/{id}` | Get order by ID |
| GET | `/health` | Health check |

## Saga Steps

1. **Validate Order** — Validate order data
2. **Reserve Inventory** — Reserve product inventory
3. **Process Payment** — Process payment

### Compensation Actions

- Step 1 failure → No compensation needed
- Step 2 failure → Cancel inventory reservation
- Step 3 failure → Refund payment + cancel inventory

## Demo

```bash
# Create order (triggers saga)
curl -X POST http://localhost:8086/orders \
  -H "Content-Type: application/json" \
  -d '{"customer_id":"cust-001","product_id":"prod-100","quantity":3,"total_amount":29.97}'

# Get order status
curl http://localhost:8086/orders/{order_id}
```

## Project Structure

```
python-saga/
├── main.py            # FastAPI entry + order endpoints
├── order_service.py   # Order business logic
├── saga_service.py    # Saga orchestrator + compensation
├── outbox_service.py  # Transactional Outbox
├── event_listener.py  # Kafka event publishing
├── models.py          # Pydantic models
├── repository.py      # In-memory data layer
├── docker-compose.yml # PostgreSQL + Kafka
├── requirements.txt
├── test.http
└── README.md
```
