# Node.js Multi-Service Monorepo

npm workspaces monorepo with multiple microservices and a gateway.

## Quick Start

```bash
npm install
npm run start:all
```

Services run on ports:
- **Order Service**: 8094
- **Inventory Service**: 8095
- **Gateway**: 8096

## Tech Stack

| Technology | Purpose |
|---|---|
| Express.js | HTTP server for all services |
| npm workspaces | Monorepo package management |
| http-proxy-middleware | API gateway proxying |
| Docker Compose | Multi-service orchestration |
| concurrently | Run multiple services locally |

## What You'll Learn

- Building a monorepo with npm workspaces
- Creating a shared library package
- API gateway pattern with request proxying
- Docker Compose for multi-service orchestration
- Inter-service communication patterns

## API (via Gateway on port 8096)

| Method | Endpoint | Description |
|---|---|---|
| GET | `/health` | Gateway health check |
| POST | `/api/orders` | Create a new order |
| GET | `/api/orders` | Get all orders |
| GET | `/api/orders/:id` | Get order by ID |
| POST | `/api/inventory` | Create inventory item |
| GET | `/api/inventory` | Get all inventory |
| GET | `/api/inventory/:id` | Get inventory item by ID |
| PUT | `/api/inventory/:id` | Update inventory item |

## Demo

```bash
# Install and start all services
npm install
npm run start:all

# Create an order
curl -X POST http://localhost:8096/api/orders \
  -H "Content-Type: application/json" \
  -d '{"customerName":"John","product":"Laptop","quantity":1,"price":999.99}'

# Create inventory
curl -X POST http://localhost:8096/api/inventory \
  -H "Content-Type: application/json" \
  -d '{"name":"Laptop","sku":"LAPTOP-001","quantity":50,"price":999.99}'

# View orders
curl http://localhost:8096/api/orders

# View inventory
curl http://localhost:8096/api/inventory

# Or use Docker Compose
npm run docker:up
```

## Project Structure

```
nodejs-multi-service/
├── package.json              # Workspace root
├── docker-compose.yml        # Multi-service orchestration
├── test.http                 # HTTP test file
├── README.md
└── packages/
    ├── shared/               # Shared library
    │   ├── package.json
    │   └── src/
    │       └── index.js      # formatResponse, formatError, generateId
    ├── order-service/        # Order microservice (port 8094)
    │   ├── package.json
    │   ├── Dockerfile
    │   └── index.js
    ├── inventory-service/    # Inventory microservice (port 8095)
    │   ├── package.json
    │   ├── Dockerfile
    │   └── index.js
    └── gateway/              # API Gateway (port 8096)
        ├── package.json
        ├── Dockerfile
        └── index.js
```
