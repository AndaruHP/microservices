# Spring Boot Multi-Module Project

A complete Maven multi-module Spring Boot project with shared library patterns, Docker Compose orchestration, and cross-service microservice communication via an API gateway.

## Quick Start

1. **Build all modules:**
   ```bash
   mvn clean install
   ```

2. **Start everything with Docker Compose:**
   ```bash
   docker-compose up -d
   ```
   This starts order-service (8094), inventory-service (8095), gateway (8096), and their PostgreSQL databases.

3. **Open `test.http` in your IDE and run requests:**
   - IntelliJ: Click the green play button next to each request.
   - VS Code: Install the "REST Client" extension, then click "Send Request".

## Tech Stack

- **Java 21** — Runtime
- **Spring Boot 3.3.0** — Application framework
- **Maven** — Multi-module project structure
- **PostgreSQL 16** — Database (via Docker)
- **Docker Compose** — Full stack orchestration
- **Lombok** — Boilerplate reduction

## What You'll Learn

- Multi-module Maven project structure with parent POM and shared dependency management
- Shared library patterns: common base entities, configuration, and exception handling
- Docker Compose orchestration with health checks and service dependencies
- REST-based cross-service communication between microservices
- JPA entity inheritance with `@MappedSuperclass` for shared audit fields
- API gateway routing to backend services

## API Endpoints

| Service | Method | Path | Description |
|---------|--------|------|-------------|
| Order | `POST` | `/api/orders` | Create a new order |
| Order | `GET` | `/api/orders/{id}` | Get order by ID |
| Order | `GET` | `/api/orders` | Get all orders |
| Order | `PUT` | `/api/orders/{id}` | Update an order |
| Order | `DELETE` | `/api/orders/{id}` | Delete an order |
| Inventory | `POST` | `/api/inventory` | Create an inventory item |
| Inventory | `GET` | `/api/inventory/{item}` | Get inventory by item name |
| Inventory | `GET` | `/api/inventory` | Get all inventory items |
| Inventory | `PUT` | `/api/inventory/{id}` | Update an inventory item |
| Inventory | `POST` | `/api/inventory/{item}/reduce` | Reduce stock for an item |
| Inventory | `DELETE` | `/api/inventory/{id}` | Delete an inventory item |
| Gateway | `POST` | `/api/orders` | Create order via gateway |
| Gateway | `GET` | `/api/orders` | Get all orders via gateway |
| Gateway | `GET` | `/api/inventory` | Get all inventory via gateway |

## Demo

**Create an order:**
```bash
curl -X POST http://localhost:8094/api/orders \
  -H "Content-Type: application/json" \
  -d '{"productName":"Mechanical Keyboard","quantity":1,"price":149.99,"customerName":"Alice Johnson"}'
```

**Create inventory:**
```bash
curl -X POST http://localhost:8095/api/inventory \
  -H "Content-Type: application/json" \
  -d '{"itemName":"Mechanical Keyboard","quantity":500,"warehouse":"Main Warehouse"}'
```

**Route through gateway:**
```bash
curl http://localhost:8096/api/orders
curl http://localhost:8096/api/inventory
```

## Project Structure

```
spring-boot-multi-module/
├── pom.xml                          # Parent POM
├── docker-compose.yml
├── test.http
├── shared-library/                  # Shared utilities and base classes
│   ├── BaseEntity                   # JPA base entity with audit fields
│   ├── CommonConfig                 # Shared Spring configuration
│   └── GlobalExceptionHandler       # Cross-service error handling
├── order-service/                   # Order microservice (port 8094)
│   ├── OrderApplication
│   ├── OrderController
│   ├── OrderService
│   └── Order
├── inventory-service/               # Inventory microservice (port 8095)
│   ├── InventoryApplication
│   ├── InventoryController
│   ├── InventoryService
│   └── Inventory
└── gateway-service/                 # API Gateway (port 8096)
    └── GatewayApplication
```
