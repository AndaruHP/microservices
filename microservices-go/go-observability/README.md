# Go Observability Service

## Quick Start

```bash
# Run the service
go run .

# Run with Docker Compose (Prometheus + Grafana)
docker-compose up -d
```

## Tech Stack

- **Framework:** Gin
- **Metrics:** prometheus/client_golang
- **Logging:** slog
- **Monitoring:** Prometheus (9090), Grafana (3000)

## What You'll Learn

- Custom Prometheus metrics (counters, gauges, histograms)
- HTTP middleware for metrics collection
- Health check endpoints (liveness, readiness)
- Prometheus scraping configuration
- Grafana dashboard setup

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /orders | Create a new order |
| GET | /orders/{orderId} | Get order by ID |
| GET | /orders/count | Get total order count |
| GET | /actuator/health | Health check |
| GET | /actuator/readiness | Readiness probe |
| GET | /actuator/liveness | Liveness probe |
| GET | /metrics | Prometheus metrics |

## Demo

```bash
# 1. Start the service
go run .

# 2. Create orders
curl -X POST http://localhost:8091/orders -H "Content-Type: application/json" -d '{"customer":"John","product":"Widget","quantity":5}'

# 3. Check metrics
curl http://localhost:8091/metrics | grep orders

# 4. Open Prometheus: http://localhost:9090
# 5. Open Grafana: http://localhost:3000 (admin/admin)
```

## Project Structure

```
go-observability/
├── main.go                 # Entry point with Gin server
├── metrics.go              # Prometheus metrics definitions & middleware
├── health.go               # Health check endpoints
├── order_service.go        # Order business logic
├── order_handler.go        # HTTP handlers
├── models.go               # Data models
├── metrics_test.go         # Tests
├── prometheus.yml          # Prometheus configuration
├── grafana-dashboard.json  # Grafana dashboard
├── docker-compose.yml      # Docker orchestration
├── Dockerfile              # Container build
├── test.http               # HTTP test file
└── README.md
```
