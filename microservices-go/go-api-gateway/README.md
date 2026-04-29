# go-api-gateway

API Gateway with dynamic routing, rate limiting, and circuit breaker built with Go and Gin.

## Quick Start

```bash
go mod tidy
go run .
```

Gateway runs on `http://localhost:8080`.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP | Gin |
| Routing | gorilla/mux patterns |
| Rate Limiting | golang.org/x/time/rate |
| Logging | slog |

## What You'll Learn

- Reverse proxy with httputil
- Dynamic route matching
- Rate limiting per client IP
- Circuit breaker pattern
- Request logging middleware

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |
| * | `/api/orders/*` | Proxy to Orders service (:8081) |
| * | `/api/users/*` | Proxy to Users service (:8082) |
| * | `/api/products/*` | Proxy to Products service (:8083) |

## Demo

```bash
# Health check
curl http://localhost:8080/health

# Route to orders (backend must be running on :8081)
curl http://localhost:8080/api/orders

# Route to users (backend must be running on :8082)
curl http://localhost:8080/api/users
```

## Project Structure

```
go-api-gateway/
├── main.go            # Gin server entry
├── gateway.go         # Reverse proxy logic
├── middleware.go      # Rate limit, logging, circuit breaker
├── config.go          # Route configuration
├── test.http          # HTTP test file
└── README.md
```
