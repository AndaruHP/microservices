# rust-cqrs

CQRS (Command Query Responsibility Segregation) with Event Sourcing in Rust.

## Quick Start

```bash
cargo run
```

Server runs on `http://localhost:8087`.

## Tech Stack

- **HTTP**: Axum
- **Pattern**: CQRS + Event Sourcing
- **Serialization**: serde, serde_json
- **UUID**: uuid v4
- **Logging**: tracing + tracing-subscriber

## What You'll Learn

- Command/Query separation patterns
- Event sourcing: all state changes are stored as events
- Aggregate root pattern for domain consistency
- Rebuilding state from event history
- In-memory event store implementation

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/products` | Create a new product (Command) |
| GET | `/products/{id}` | Get product by ID (Query) |
| PUT | `/products/{id}` | Update a product (Command) |
| DELETE | `/products/{id}` | Delete a product (Command) |
| GET | `/products` | List all products (Query) |

## Demo

```bash
# Create a product
curl -X POST http://localhost:8087/products \
  -H "Content-Type: application/json" \
  -d '{"name":"Laptop","price":999.99,"quantity":10}'

# Get product
curl http://localhost:8087/products/{id}

# Update product
curl -X PUT http://localhost:8087/products/{id} \
  -H "Content-Type: application/json" \
  -d '{"price":1299.99}'

# List all products
curl http://localhost:8087/products

# Delete product
curl -X DELETE http://localhost:8087/products/{id}
```

## Project Structure

```
src/
├── main.rs           # Entry point, Axum router
├── command_handler.rs # Command handlers (C in CQRS)
├── query_handler.rs   # Query handlers (Q in CQRS)
├── aggregate.rs       # Aggregate root pattern
├── event_store.rs     # In-memory event store
└── models.rs          # Domain models and events
```
