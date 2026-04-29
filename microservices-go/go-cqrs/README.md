# go-cqrs

CQRS (Command Query Responsibility Segregation) pattern in Go with event sourcing.

## Quick Start

```bash
go mod tidy
go run .
```

Server starts on **port 8087**.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Gin |
| Logging | slog (standard library) |
| Event Store | In-memory (sync.Mutex protected) |

## What You'll Learn

- CQRS pattern: separating reads and writes
- Event sourcing: reconstructing state from events
- Aggregate roots and domain events
- Command/Query handler separation
- In-memory event store with concurrency safety

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/products` | Create product (command) |
| PUT | `/products/{id}` | Update product (command) |
| DELETE | `/products/{id}` | Delete product (command) |
| GET | `/products/{id}` | Get product by ID (query) |
| GET | `/products` | Get all products (query) |
| GET | `/products/{id}/history` | Get event history (query) |

## Demo

```bash
# Create
curl -X POST http://localhost:8087/products \
  -H "Content-Type: application/json" \
  -d '{"name":"Laptop","price":999.99}'

# Query
curl http://localhost:8087/products

# Event history
curl http://localhost:8087/products/{id}/history
```

## Project Structure

```
go-cqrs/
├── main.go            # Entry point, Gin router setup
├── command_handler.go # Write operations (Create/Update/Delete)
├── query_handler.go   # Read operations (Get/GetAll/History)
├── aggregate.go       # ProductAggregate with event replay
├── event_store.go     # In-memory event store
├── models.go          # Domain models and commands
├── test.http          # HTTP test file
├── go.mod             # Go module definition
└── README.md          # This file
```
