# Go Multi-Service Architecture

## Quick Start

```bash
# Sync workspace
go work sync

# Run individual services (3 terminals)
go run ./order-service    # Port 8094
go run ./inventory-service # Port 8095
go run ./gateway           # Port 8096

# Or run all with Docker Compose
docker-compose up -d
```

## Tech Stack

- **Framework:** Gin
- **Structure:** Go workspaces (go.work)
- **Architecture:** Multi-service with shared library
- **Gateway:** HTTP proxy pattern

## What You'll Learn

- Go workspace management (go.work)
- Shared library patterns
- API Gateway pattern
- Service-to-service communication
- Docker Compose orchestration

## API Endpoints

### Gateway (8096)
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /orders | Create order (validates inventory) |
| GET | /orders/{id} | Get order |
| GET | /health | Health check (checks all services) |

### Order Service (8094)
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /orders | Create order |
| GET | /orders/{id} | Get order |
| GET | /health | Health check |

### Inventory Service (8095)
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /products | Add product |
| GET | /products/{id} | Get product |
| PUT | /products/{id}/quantity | Update quantity |
| GET | /health | Health check |

## Demo

```bash
# 1. Start all services
docker-compose up -d

# 2. Add product
curl -X POST http://localhost:8095/products -H "Content-Type: application/json" -d '{"name":"Widget","price":29.99,"quantity":100}'

# 3. Create order via gateway
curl -X POST http://localhost:8096/orders -H "Content-Type: application/json" -d '{"customer":"John","product_id":"prod-1","quantity":5}'

# 4. Check health
curl http://localhost:8096/health
```

## Project Structure

```
go-multi-service/
├── go.work                          # Go workspace
├── docker-compose.yml               # Docker orchestration
├── shared/                          # Shared library
│   ├── go.mod
│   ├── models.go                    # Shared data models
│   └── responses.go                 # Shared response types
├── order-service/                   # Order microservice (8094)
│   ├── main.go
│   ├── go.mod
│   └── Dockerfile
├── inventory-service/               # Inventory microservice (8095)
│   ├── main.go
│   ├── go.mod
│   └── Dockerfile
├── gateway/                         # API Gateway (8096)
│   ├── main.go
│   ├── go.mod
│   └── Dockerfile
├── test.http                        # HTTP test file
└── README.md
```
