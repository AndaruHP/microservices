# Python Tracing

FastAPI service with OpenTelemetry distributed tracing and Jaeger.

## Quick Start

```bash
pip install -r requirements.txt
docker compose up -d
uvicorn main:app --host 0.0.0.0 --port 8092
```

Open http://localhost:16686 to view traces in the Jaeger UI.

## Tech Stack

- **HTTP:** FastAPI + uvicorn
- **Tracing:** OpenTelemetry SDK + Jaeger exporter
- **Visualization:** Jaeger all-in-one

## What You'll Learn

- OpenTelemetry tracer setup and span lifecycle
- Automatic instrumentation with `FastAPIInstrumentor`
- Custom spans with attributes and status
- Context propagation for distributed tracing
- Jaeger all-in-one deployment

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/orders/` | Create an order |
| GET | `/orders/{id}` | Get order by ID |

## Demo

```bash
curl -X POST http://localhost:8092/orders/ -H "Content-Type: application/json" -d '{"product":"Gadget","quantity":3,"customer":"Bob"}'
curl http://localhost:8092/orders/<order-id>
```

Then check http://localhost:16686 for trace details.

## Project Structure

```
python-tracing/
├── main.py              # FastAPI entry point + tracing setup
├── tracing.py           # OpenTelemetry configuration
├── order_service.py     # Order business logic with spans
├── order_handler.py     # Order API routes
├── models.py            # Pydantic models
├── docker-compose.yml   # Jaeger all-in-one
├── requirements.txt
├── test.http
├── test_tracing.py
└── README.md
```
