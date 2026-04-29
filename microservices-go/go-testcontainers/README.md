# Go Testcontainers Service

## Quick Start

```bash
# Run the service (requires PostgreSQL)
go run .

# Run integration tests (auto-spins up PostgreSQL via Testcontainers)
go test -v ./...
```

## Tech Stack

- **Framework:** Gin
- **Testing:** testcontainers-go
- **Database:** PostgreSQL
- **Driver:** lib/pq

## What You'll Learn

- Containerized integration tests with Testcontainers
- PostgreSQL testing without local database
- Full CRUD operations with real database
- Test lifecycle management

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /products | Create a product |
| GET | /products/{id} | Get product by ID |
| PUT | /products/{id} | Update a product |
| DELETE | /products/{id} | Delete a product |

## Demo

```bash
# 1. Run integration tests (PostgreSQL container auto-starts)
go test -v ./...

# 2. Start the service
go run .

# 3. Create a product
curl -X POST http://localhost:8093/products -H "Content-Type: application/json" -d '{"name":"Widget","price":29.99,"quantity":100}'
```

## Project Structure

```
go-testcontainers/
├── main.go                 # Entry point with Gin server
├── repository.go           # PostgreSQL repository with SQL queries
├── product_service.go      # Product business logic
├── product_handler.go      # HTTP handlers
├── models.go               # Data models
├── product_test.go         # Integration tests with Testcontainers
├── test.http               # HTTP test file
└── README.md
```
