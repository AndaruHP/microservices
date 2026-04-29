# rust-testcontainers

HTTP service with containerized integration tests using testcontainers.

## Quick Start

```bash
cargo run
```

Run tests:

```bash
cargo test
```

## Tech Stack

- **HTTP**: Axum
- **Testing**: testcontainers + tokio-test
- **Port**: 8093

## What You'll Learn

- Containerized integration tests with testcontainers
- Full CRUD API with Axum
- Repository pattern in Rust
- Async test execution

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /products | Create a product |
| GET | /products/{id} | Get product by ID |
| PUT | /products/{id} | Update product |
| DELETE | /products/{id} | Delete product |

## Demo

```bash
# Create a product
curl -X POST http://localhost:8093/products \
  -H "Content-Type: application/json" \
  -d '{"name":"Laptop","price":999.99,"stock":10}'

# Run integration tests
cargo test
```

## Project Structure

```
src/
  main.rs             — Entry point, Axum server
  product_service.rs  — Product business logic
  product_handler.rs  — HTTP handlers
  models.rs           — Product, request/response types
  repository.rs       — In-memory repository
tests/
  product_test.rs     — Integration tests
test.http
```
