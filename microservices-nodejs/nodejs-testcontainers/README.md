# Node.js Testcontainers Service

Containerized integration tests for a Node.js microservice using Testcontainers.

## Quick Start

```bash
npm install
npm start
```

The service runs on port **8093**.

## Tech Stack

| Technology | Purpose |
|---|---|
| Express.js | HTTP server |
| pg | PostgreSQL client |
| testcontainers-node | Containerized integration tests |
| Jest | Test framework |
| supertest | HTTP testing |

## What You'll Learn

- Writing integration tests with real PostgreSQL containers
- Using Testcontainers to spin up dependencies on demand
- Testing CRUD operations against a real database
- Container lifecycle management in tests
- Avoiding mocks for database integration testing

## API

| Method | Endpoint | Description |
|---|---|---|
| POST | `/products` | Create a new product |
| GET | `/products/{productId}` | Get product by ID |
| PUT | `/products/{productId}` | Update a product |
| DELETE | `/products/{productId}` | Delete a product |

## Demo

```bash
# Start the service
npm start

# Run integration tests (spins up PostgreSQL automatically)
npm test

# Create a product
curl -X POST http://localhost:8093/products \
  -H "Content-Type: application/json" \
  -d '{"name":"Wireless Mouse","price":29.99,"category":"electronics"}'

# Get the product
curl http://localhost:8093/products/1

# Update the product
curl -X PUT http://localhost:8093/products/1 \
  -H "Content-Type: application/json" \
  -d '{"name":"Wireless Mouse Pro","price":39.99}'

# Delete the product
curl -X DELETE http://localhost:8093/products/1
```

## Project Structure

```
nodejs-testcontainers/
├── src/
│   ├── index.js             # Express entry point
│   ├── productService.js    # Business logic
│   ├── productHandler.js    # Route handlers
│   ├── models.js            # Product model factory
│   └── repository.js        # PostgreSQL repository
├── tests/
│   └── product.test.js      # Integration tests with Testcontainers
├── test.http                # HTTP test file
├── package.json
└── README.md
```
