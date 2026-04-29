# rust-observability

HTTP service with Prometheus metrics and Grafana dashboards.

## Quick Start

```bash
cargo run
```

In another terminal:

```bash
docker compose up -d
```

## Tech Stack

- **HTTP**: Axum
- **Metrics**: prometheus + opentelemetry-prometheus
- **Monitoring**: Prometheus (9090) + Grafana (3000)
- **Port**: 8091

## What You'll Learn

- Custom Prometheus counters, gauges, and histograms
- OpenTelemetry integration with Prometheus exporter
- Request duration tracking and latency histograms
- Health check endpoints
- Grafana dashboard configuration

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /orders | Create a new order |
| GET | /orders/{orderId} | Get order by ID |
| GET | /orders/count | Get total order count |
| GET | /health | Health check |
| GET | /metrics | Prometheus metrics |

## Demo

```bash
# Create orders
curl -X POST http://localhost:8091/orders \
  -H "Content-Type: application/json" \
  -d '{"product":"Laptop","quantity":1,"price":999.99}'

# Check metrics
curl http://localhost:8091/metrics

# View Grafana: http://localhost:3000 (admin/admin)
```

## Project Structure

```
src/
  main.rs           — Entry point, Axum server, middleware
  metrics.rs        — Prometheus counters, gauges, histograms
  health.rs         — Health check endpoint
  order_service.rs  — Order business logic
  order_handler.rs  — HTTP handlers
  models.rs         — Order, request/response types
prometheus.yml      — Prometheus scrape config
docker-compose.yml  — Prometheus + Grafana
grafana-dashboard.json
test.http
```
