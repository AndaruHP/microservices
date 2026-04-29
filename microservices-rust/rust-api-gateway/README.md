# rust-api-gateway

API Gateway with dynamic routing, rate limiting, and circuit breaker pattern using Tower middleware.

## Quick Start

```bash
cargo run
```

Server starts on `http://localhost:8080`. Routes to backend services on ports 8081, 8082, 8083.

## Tech Stack

| Component       | Library                |
|-----------------|------------------------|
| HTTP Server     | Axum 0.7               |
| Gateway/Proxy   | tower + tower-http     |
| Rate Limiting   | tower::limit::RateLimit|
| Circuit Breaker | Custom (DashMap)       |
| HTTP Client     | reqwest                |

## What You'll Learn

- Dynamic request routing with path prefix matching
- Rate limiting with Tower layers
- Circuit breaker pattern implementation
- CORS configuration with `tower-http`
- Request/response proxying with `reqwest`

## API Endpoints

| Method | Endpoint              | Routes To              |
|--------|-----------------------|------------------------|
| *      | /api/orders/**        | http://localhost:8081  |
| *      | /api/users/**         | http://localhost:8082  |
| *      | /api/products/**      | http://localhost:8083  |

## Features

- **Dynamic Routing**: Prefix-based routing to backend services
- **Rate Limiting**: Configurable requests per second (default: 100)
- **Circuit Breaker**: Opens after 5 consecutive failures, recovers after 30s
- **CORS**: Full cross-origin support
- **Tracing**: Request/response logging via `tower-http`

## Demo

```bash
# Start gateway
cargo run

# Route to orders service
curl http://localhost:8080/api/orders

# Route to users service
curl http://localhost:8080/api/users

# Route to products service
curl http://localhost:8080/api/products
```

## Project Structure

```
rust-api-gateway/
├── Cargo.toml
├── src/
│   ├── main.rs       # Entry point, Axum server
│   ├── gateway.rs    # Proxy request handler
│   ├── middleware.rs # Rate limit, circuit breaker, CORS
│   └── config.rs     # Route configuration
├── test.http
└── README.md
```
