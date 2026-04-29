# go-reactive

Reactive patterns in Go: non-blocking I/O, streaming, backpressure, concurrency.

## Quick Start

```bash
docker-compose up -d
go mod tidy
go run .
```

Server starts on **port 8090**, PostgreSQL on **port 5432**.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Gin |
| Database | PostgreSQL 16 |
| DB Driver | lib/pq |
| Concurrency | goroutines + channels |
| Logging | slog (standard library) |

## What You'll Learn

- Non-blocking I/O with goroutines and channels
- Server-Sent Events (SSE) streaming
- Backpressure via buffered channels
- Concurrent bulk operations with worker pools
- Database connection pooling
- Reactive data patterns in Go

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/users` | Create user |
| GET | `/users/:id` | Get user by ID |
| PUT | `/users/:id` | Update user |
| DELETE | `/users/:id` | Delete user |
| GET | `/users/search` | Search users (name, email, age range) |
| GET | `/users/stream` | Stream all users (SSE) |
| GET | `/users/count` | Get total user count |
| POST | `/users/bulk` | Bulk create users (concurrent) |

## Demo

```bash
# Create user
curl -X POST http://localhost:8090/users \
  -H "Content-Type: application/json" \
  -d '{"name":"Alice","email":"alice@example.com","age":30}'

# Search
curl "http://localhost:8090/users/search?name=Alice"

# Stream (SSE)
curl http://localhost:8090/users/stream

# Bulk create
curl -X POST http://localhost:8090/users/bulk \
  -H "Content-Type: application/json" \
  -d '{"users":[{"name":"Bob","email":"bob@example.com","age":25}]}'
```

## Project Structure

```
go-reactive/
├── main.go            # Entry point, Gin router
├── user_service.go    # Business logic, concurrency patterns
├── user_handler.go    # HTTP handlers, SSE streaming
├── models.go          # Request/response models
├── repository.go      # PostgreSQL data access
├── docker-compose.yml # PostgreSQL container
├── test.http          # HTTP test file
├── go.mod             # Go module definition
└── README.md          # This file
```
