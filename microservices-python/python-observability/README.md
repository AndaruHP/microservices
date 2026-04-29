# Python Observability

FastAPI service with Prometheus metrics and Grafana dashboards.

## Quick Start

```bash
pip install -r requirements.txt
uvicorn main:app --host 0.0.0.0 --port 8091
docker compose up -d
```

Open http://localhost:3000 (admin/admin) and import `grafana-dashboard.json`.

## Tech Stack

- **HTTP:** FastAPI + uvicorn
- **Metrics:** prometheus-client
- **Visualization:** Prometheus + Grafana

## What You'll Learn

- Custom Prometheus counters, gauges, and histograms
- `/metrics` endpoint for Prometheus scraping
- Grafana dashboard configuration
- Health check endpoints with uptime tracking

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/orders/` | Create an order |
| GET | `/orders/{id}` | Get order by ID |
| GET | `/orders/count` | Total order count |
| GET | `/health` | Health check |
| GET | `/metrics` | Prometheus metrics |

## Demo

```bash
curl -X POST http://localhost:8091/orders/ -H "Content-Type: application/json" -d '{"product":"Widget","quantity":5,"customer":"Alice"}'
curl http://localhost:8091/metrics
```

## Project Structure

```
python-observability/
├── main.py                  # FastAPI entry point
├── metrics.py               # Prometheus metrics definitions
├── health.py                # Health check endpoint
├── order_service.py         # Order business logic
├── order_handler.py         # Order API routes
├── models.py                # Pydantic models
├── prometheus.yml           # Prometheus configuration
├── docker-compose.yml       # Prometheus + Grafana
├── grafana-dashboard.json   # Pre-built dashboard
├── requirements.txt
├── test.http
├── test_observability.py
└── README.md
```
