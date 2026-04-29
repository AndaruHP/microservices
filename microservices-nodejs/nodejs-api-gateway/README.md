# nodejs-api-gateway

API Gateway with dynamic routing, rate limiting, and circuit breaker pattern.

## Quick Start

```bash
npm install
npm start
```

Gateway runs on **http://localhost:8080**

## Tech Stack

| Technology | Purpose |
|---|---|
| Express | HTTP server |
| http-proxy-middleware | Reverse proxy |
| express-rate-limit | Rate limiting |
| Jest + Supertest | Testing |

## What You'll Learn

- API Gateway pattern implementation
- Dynamic route proxying with http-proxy-middleware
- Rate limiting with express-rate-limit
- Circuit breaker pattern for fault tolerance
- Error handling in proxy scenarios

## API Endpoints

| Method | Endpoint | Description |
|---|---|---|
| GET | /health | Gateway health check |
| * | /api/orders/** | Proxy to Order Service (8081) |
| * | /api/users/** | Proxy to User Service (8082) |
| * | /api/products/** | Proxy to Product Service (8083) |

## Demo

```bash
# Health check
curl http://localhost:8080/health

# Route to orders (requires backend on 8081)
curl http://localhost:8080/api/orders

# Route to users (requires backend on 8082)
curl http://localhost:8080/api/users

# Route to products (requires backend on 8083)
curl http://localhost:8080/api/products
```

Rate limit: 30 requests per minute per client. Returns 429 when exceeded.

## Project Structure

```
src/
  index.js          # Express entry point
  gateway.js        # Route registration with proxy middleware
  middleware.js     # Rate limiter + Circuit breaker
  config.js         # Route configuration
```
