# rust-multi-service

Multi-service architecture with Cargo workspace, shared library, and API gateway.

## Quick Start

```bash
# Terminal 1 - Inventory Service (8095)
cargo run -p inventory-service

# Terminal 2 - Order Service (8094)
cargo run -p order-service

# Terminal 3 - Gateway (8096)
cargo run -p gateway
```

Or with Docker:

```bash
docker compose up --build
```

## Tech Stack

- **HTTP**: Axum
- **Structure**: Cargo workspace
- **Ports**: order-service=8094, inventory-service=8095, gateway=8096

## What You'll Learn

- Cargo workspace configuration
- Shared library patterns
- Service-to-service communication
- API gateway pattern
- Docker Compose orchestration

## API

| Method | Endpoint | Service | Description |
|--------|----------|---------|-------------|
| POST | /inventory | inventory | Create inventory item |
| GET | /inventory/{id} | inventory | Get inventory item |
| POST | /orders | order | Create order (checks inventory) |
| GET | /orders/{id} | order | Get order |
| GET | /status | gateway | Gateway status |

## Demo

```bash
# Add inventory
curl -X POST http://localhost:8095/inventory \
  -H "Content-Type: application/json" \
  -d '{"name":"Laptop","stock":50,"price":1299.99}'

# Create order (validates against inventory)
curl -X POST http://localhost:8094/orders \
  -H "Content-Type: application/json" \
  -d '{"product_id":"INVENTORY_ID","quantity":2}'

# Via gateway
curl http://localhost:8096/status
```

## Project Structure

```
Cargo.toml              — Workspace root
shared/                 — Shared types (Order, InventoryItem)
order-service/          — Order management (8094)
inventory-service/      — Inventory management (8095)
gateway/                — API gateway (8096)
docker-compose.yml      — Service orchestration
test.http
```
