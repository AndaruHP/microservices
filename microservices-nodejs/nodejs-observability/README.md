# Node.js Observability Service

Prometheus metrics and Grafana dashboards for a Node.js microservice.

## Quick Start

```bash
npm install
npm start
```

The service runs on port **8091**.

## Tech Stack

| Technology | Purpose |
|---|---|
| Express.js | HTTP server |
| prom-client | Prometheus metrics collection |
| Prometheus | Metrics scraping and storage |
| Grafana | Metrics visualization |
| Docker Compose | Local infrastructure |

## What You'll Learn

- Collecting default Node.js metrics (memory, CPU, event loop)
- Creating custom counters, gauges, and histograms
- Exposing `/metrics` endpoint for Prometheus scraping
- Building Grafana dashboards for real-time monitoring
- Health check endpoint design

## API

| Method | Endpoint | Description |
|---|---|---|
| POST | `/orders` | Create a new order |
| GET | `/orders/{orderId}` | Get order by ID |
| GET | `/orders/count` | Get total order count |
| GET | `/health` | Health check with system info |
| GET | `/metrics` | Prometheus metrics |

## Demo

```bash
# Start the service
npm start

# Start Prometheus and Grafana
npm run docker:up

# Create an order
curl -X POST http://localhost:8091/orders \
  -H "Content-Type: application/json" \
  -d '{"customerName":"John","product":"Laptop","quantity":1,"price":999.99}'

# View metrics
curl http://localhost:8091/metrics

# Open Grafana
open http://localhost:3000  # admin / admin
```

## Project Structure

```
nodejs-observability/
├── src/
│   ├── index.js           # Express entry point
│   ├── metrics.js         # Prometheus metrics setup
│   ├── health.js          # Health check handler
│   ├── orderService.js    # Business logic
│   ├── orderHandler.js    # Route handlers
│   └── models.js          # In-memory data store
├── prometheus.yml         # Prometheus configuration
├── docker-compose.yml     # Prometheus + Grafana
├── grafana-dashboard.json # Pre-built dashboard
├── test.http              # HTTP test file
├── package.json
└── README.md
```
