# Ruby Multi-Service

Monorepo Sinatra microservices with shared library, service communication, and Docker Compose orchestration.

## Quick Start

```bash
bundle install
```

Run services individually:

```bash
# Terminal 1
ruby order-service/app.rb

# Terminal 2
ruby inventory-service/app.rb

# Terminal 3
ruby gateway/app.rb
```

Or with Docker Compose:

```bash
docker-compose up
```

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Sinatra |
| Structure | Monorepo |
| Service Communication | Faraday |
| Shared Code | shared/models.rb |
| Orchestration | Docker Compose |

## What You'll Learn

- Monorepo project structure with shared libraries
- Multi-service architecture with independent deployments
- Inter-service communication via HTTP
- Docker Compose for local development
- Gateway pattern for service aggregation
- Environment-based service discovery

## Architecture

```
┌─────────┐     ┌─────────────────┐
│ Gateway │────▶│ Order Service   │
│ (8096)  │     │ (8094)          │
│         │     └─────────────────┘
│         │     ┌───────────────────┐
└─────────┘────▶│ Inventory Service │
                │ (8095)            │
                └───────────────────┘
```

## API

### Gateway

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/orders` | Place order (aggregates services) |
| GET | `/orders/:id` | Get order |
| GET | `/inventory` | List inventory |
| GET | `/health` | Gateway health |

### Order Service

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/orders` | Create order |
| GET | `/orders/:id` | Get order |
| GET | `/health` | Health check |

### Inventory Service

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/inventory` | Add inventory item |
| GET | `/inventory/:id` | Get inventory item |
| PUT | `/inventory/:id` | Update inventory |
| GET | `/inventory` | List all items |
| GET | `/health` | Health check |

## Demo

```bash
# Place an order through the gateway
curl -X POST http://localhost:8096/orders \
  -H "Content-Type: application/json" \
  -d '{"customer":"Alice","product":"Laptop","quantity":2}'

# Check inventory
curl http://localhost:8096/inventory

# Or hit services directly
curl http://localhost:8094/orders/1
curl http://localhost:8095/inventory
```

## Project Structure

```
ruby-multi-service/
├── Gemfile                 # Workspace root dependencies
├── docker-compose.yml      # All services + networking
├── shared/
│   └── models.rb           # Shared Order & InventoryItem models
├── order-service/
│   ├── app.rb              # Order CRUD service
│   └── Dockerfile
├── inventory-service/
│   ├── app.rb              # Inventory CRUD service
│   └── Dockerfile
├── gateway/
│   ├── app.rb              # API Gateway
│   └── Dockerfile
├── test.http
└── README.md
```
