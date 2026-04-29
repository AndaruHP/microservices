# Ruby Observability

Prometheus metrics and Grafana dashboards for a Sinatra microservice.

## Quick Start

```bash
bundle install
bundle exec ruby app.rb
```

Or with Docker:

```bash
docker-compose up
```

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Sinatra |
| Metrics | prometheus-client |
| Visualization | Grafana |
| Metrics Storage | Prometheus |
| Container | Docker + Compose |

## What You'll Learn

- Custom Prometheus counters, gauges, and histograms
- HTTP request duration tracking with histograms
- Application-level metrics (orders, errors)
- Health check endpoints with system info
- Grafana dashboard configuration
- Prometheus scrape configuration

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/orders` | Create a new order |
| GET | `/orders/{orderId}` | Get order by ID |
| GET | `/orders/count` | Get total order count |
| GET | `/health` | Health check with uptime |
| GET | `/metrics` | Prometheus metrics |

## Demo

```bash
# Create orders
curl -X POST http://localhost:8091/orders \
  -H "Content-Type: application/json" \
  -d '{"customer":"Alice","product":"Laptop","amount":999.99}'

# View metrics
curl http://localhost:8091/metrics

# Open Grafana
open http://localhost:3000
```

## Project Structure

```
ruby-observability/
├── Gemfile
├── config.ru
├── app.rb              # Sinatra app with middleware
├── metrics.rb          # Prometheus metrics definitions
├── health.rb           # Health check endpoint
├── order_service.rb    # Business logic
├── order_handler.rb    # Route handlers
├── models.rb           # Order model
├── prometheus.yml      # Prometheus config
├── docker-compose.yml  # App + Prometheus + Grafana
├── grafana-dashboard.json
├── test.http
└── README.md
```
