# nodejs-cqrs

CQRS (Command Query Responsibility Segregation) pattern with event sourcing in Node.js.

## Quick Start

```bash
npm install
npm start
```

Server runs on port **8087**.

## Tech Stack

- **Runtime:** Node.js
- **HTTP:** Express
- **Pattern:** CQRS + Event Sourcing
- **ID Generation:** uuid

## What You'll Learn

- Command/Query separation
- Event sourcing fundamentals
- Aggregate root pattern
- Event replay for state reconstruction

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/products` | Create a product (command) |
| PUT | `/products/:id` | Update a product (command) |
| DELETE | `/products/:id` | Delete a product (command) |
| GET | `/products/:id` | Get product by ID (query) |
| GET | `/products` | List all products (query) |
| GET | `/products/:id/history` | Get event history (query) |

## Demo

```bash
# Create product
curl -X POST http://localhost:8087/products \
  -H "Content-Type: application/json" \
  -d '{"name":"Laptop","price":999.99,"quantity":50}'

# Query products
curl http://localhost:8087/products

# View event history
curl http://localhost:8087/products/{id}/history
```

## Project Structure

```
src/
  index.js          # Express entry point
  commandHandler.js # Command processing
  queryHandler.js   # Query processing
  aggregate.js      # Aggregate root
  eventStore.js     # Event store
  models.js         # Domain models
test.http           # HTTP test file
```
