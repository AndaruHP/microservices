# Python Multi-Service

Monorepo with FastAPI microservices, shared models, API gateway, and Docker Compose orchestration.

## Quick Start

```bash
pip install -r requirements.txt

# Terminal 1
uvicorn order-service.main:app --host 0.0.0.0 --port 8094

# Terminal 2
uvicorn inventory-service.main:app --host 0.0.0.0 --port 8095

# Terminal 3
uvicorn gateway.main:app --host 0.0.0.0 --port 8096
```

Or with Docker:
```bash
docker compose up --build
```

## Tech Stack

- **HTTP:** FastAPI + uvicorn
- **Structure:** Monorepo with shared library
- **Orchestration:** Docker Compose
- **Service Communication:** httpx

## What You'll Learn

- Monorepo structure with shared code
- Inter-service communication via HTTP
- API gateway pattern
- Docker Compose for multi-service orchestration
- Service discovery and dependency management

## API

| Method | Endpoint | Service | Description |
|--------|----------|---------|-------------|
| POST | `/inventory/` | Inventory (8095) | Create inventory item |
| GET | `/inventory/` | Inventory (8095) | List all items |
| GET | `/inventory/{id}` | Inventory (8095) | Get item |
| POST | `/orders/` | Order (8094) | Create order |
| GET | `/orders/` | Order (8094) | List orders |
| GET | `/orders/{id}` | Order (8094) | Get order |
| POST | `/gateway/orders` | Gateway (8096) | Create order via gateway |
| GET | `/gateway/orders/{id}` | Gateway (8096) | Get order via gateway |
| GET | `/gateway/inventory/` | Gateway (8096) | List inventory via gateway |
| GET | `/gateway/health` | Gateway (8096) | Health check |

## Demo

```bash
# Create inventory
curl -X POST http://localhost:8095/inventory/ -H "Content-Type: application/json" -d '{"name":"Widget","stock":100,"price":29.99}'

# Create order (check inventory first)
curl -X POST http://localhost:8094/orders/ -H "Content-Type: application/json" -d '{"product_id":"<id>","quantity":5,"customer":"Alice"}'

# Via gateway
curl -X POST http://localhost:8096/gateway/orders -H "Content-Type: application/json" -d '{"product_id":"<id>","quantity":3,"customer":"Bob"}'
```

## Project Structure

```
python-multi-service/
├── requirements.txt              # Workspace dependencies
├── docker-compose.yml            # Multi-service orchestration
├── shared/
│   └── models.py                 # Shared Pydantic models
├── order-service/
│   ├── main.py                   # Order service (port 8094)
│   └── Dockerfile
├── inventory-service/
│   ├── main.py                   # Inventory service (port 8095)
│   └── Dockerfile
├── gateway/
│   ├── main.py                   # API gateway (port 8096)
│   └── Dockerfile
├── test.http
└── README.md
```
