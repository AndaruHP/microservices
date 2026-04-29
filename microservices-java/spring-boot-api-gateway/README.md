# Spring Boot API Gateway

A Spring Cloud Gateway project demonstrating API Gateway patterns: dynamic routing, request/response transformation, rate limiting, and circuit breaker integration.

## Quick Start

1. Start the downstream services first (each in its own terminal):
   ```bash
   # Order Service (port 8081)
   cd ../spring-boot-order-service && mvn spring-boot:run

   # User Service (port 8082)
   cd ../spring-boot-user-service && mvn spring-boot:run

   # Product Service (port 8083)
   cd ../spring-boot-product-service && mvn spring-boot:run
   ```

2. Start the API Gateway:
   ```bash
   mvn spring-boot:run
   ```

3. Open `test.http` in your IDE and run the requests through the gateway on port 8080.

## Tech Stack

- Java 21
- Spring Boot 3.3.0
- Spring Cloud Gateway
- Resilience4j (circuit breaker)
- Lombok

## What You'll Learn

- API Gateway Pattern — Single entry point for all microservice requests
- Dynamic Routing — Path-based routing to downstream services
- Global Filters — Cross-cutting concerns (logging, rate limiting, circuit breaking)
- Request/Response Transformation — Header manipulation, body modification
- Rate Limiting — Per-client request throttling
- Circuit Breaker — Fault tolerance with open/half-open/closed states
- Error Handling — Centralized error responses

## API Endpoints

| Method | Path | Routes To | Description |
|--------|------|-----------|-------------|
| GET | `/api/orders` | localhost:8081 | Get all orders |
| GET | `/api/orders/{id}` | localhost:8081 | Get order by ID |
| POST | `/api/orders` | localhost:8081 | Create order |
| PUT | `/api/orders/{id}` | localhost:8081 | Update order |
| DELETE | `/api/orders/{id}` | localhost:8081 | Delete order |
| GET | `/api/users` | localhost:8082 | Get all users |
| GET | `/api/users/{id}` | localhost:8082 | Get user by ID |
| POST | `/api/users` | localhost:8082 | Create user |
| PUT | `/api/users/{id}` | localhost:8082 | Update user |
| DELETE | `/api/users/{id}` | localhost:8082 | Delete user |
| GET | `/api/products` | localhost:8083 | Get all products |
| GET | `/api/products/{id}` | localhost:8083 | Get product by ID |
| POST | `/api/products` | localhost:8083 | Create product (body transformed) |
| PUT | `/api/products/{id}` | localhost:8083 | Update product |
| DELETE | `/api/products/{id}` | localhost:8083 | Delete product |

## Demo

### Route to Order Service

```bash
curl http://localhost:8080/api/orders/1
# Routes to: http://localhost:8081/orders/1
# Headers added: X-Gateway-Source: api-gateway
```

### Route to User Service

```bash
curl http://localhost:8080/api/users/1
# Routes to: http://localhost:8082/users/1
```

### Route to Product Service (with body transform)

```bash
curl -X POST http://localhost:8080/api/products \
  -H "Content-Type: application/json" \
  -d '{"name":"laptop","price":999}'
# Request body is transformed before forwarding
# Routes to: http://localhost:8083/products
```

## Project Structure

```
spring-boot-api-gateway/
├── pom.xml
├── test.http
└── src/main/java/com/example/gateway/
    ├── GatewayApplication.java
    ├── config/
    │   └── GatewayConfig.java        # Route definitions
    ├── filter/
    │   ├── RequestLoggingFilter.java # Global request logging
    │   ├── RateLimitFilter.java      # Per-client rate limiting
    │   └── CircuitBreakerFilter.java # Circuit breaker pattern
    └── handler/
        └── ErrorHandler.java         # Centralized error handling
```
