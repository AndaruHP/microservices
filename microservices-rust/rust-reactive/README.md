# rust-reactive

Reactive microservice in Rust with non-blocking I/O, backpressure, and streaming.

## Quick Start

```bash
docker-compose up -d
cargo run
```

Server runs on `http://localhost:8090`.

## Tech Stack

- **HTTP**: Axum
- **Database**: PostgreSQL 16 (via sqlx)
- **Async Runtime**: tokio + futures
- **Streaming**: async-stream
- **Serialization**: serde, serde_json
- **UUID**: uuid v4
- **Logging**: tracing + tracing-subscriber
- **Docker**: PostgreSQL 16

## What You'll Learn

- Non-blocking database I/O with sqlx
- Reactive patterns with tokio and futures
- Backpressure handling in async streams
- Database connection pooling
- Bulk operations with async iteration
- Search with ILIKE patterns

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/users` | Create a new user |
| GET | `/users/{id}` | Get user by ID |
| PUT | `/users/{id}` | Update a user |
| DELETE | `/users/{id}` | Delete a user |
| GET | `/users/search?q=` | Search users by name/email |
| GET | `/users/stream` | Stream all users |
| GET | `/users/count` | Get total user count |
| POST | `/users/bulk` | Bulk create users |

## Demo

```bash
# Create user
curl -X POST http://localhost:8090/users \
  -H "Content-Type: application/json" \
  -d '{"name":"John Doe","email":"john@example.com","age":30}'

# Get user
curl http://localhost:8090/users/{id}

# Search users
curl "http://localhost:8090/users/search?q=John"

# Stream all users
curl http://localhost:8090/users/stream

# Get count
curl http://localhost:8090/users/count

# Bulk create
curl -X POST http://localhost:8090/users/bulk \
  -H "Content-Type: application/json" \
  -d '{"users":[{"name":"Alice","email":"alice@example.com","age":25}]}'
```

## Project Structure

```
src/
├── main.rs            # Entry point, Axum router, DB init
├── user_service.rs    # Service layer with DB initialization
├── user_handler.rs    # HTTP handlers for all endpoints
├── repository.rs      # Data access layer (CRUD operations)
└── models.rs          # User model and request/response types
```
