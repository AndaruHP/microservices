# Go Tracing Service

## Quick Start

```bash
# Run the service
go run .

# Run with Jaeger (distributed tracing UI)
docker-compose up -d
```

## Tech Stack

- **Framework:** Gin
- **Tracing:** OpenTelemetry (go.opentelemetry.io/otel)
- **Exporter:** Jaeger
- **Logging:** slog

## What You'll Learn

- Distributed tracing with OpenTelemetry
- Span lifecycle management
- Context propagation through HTTP
- Sampling strategies
- Jaeger integration

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /orders | Create a new order |
| GET | /orders/{orderId} | Get order by ID |

## Demo

```bash
# 1. Start Jaeger
docker-compose up -d jaeger

# 2. Start the service
go run .

# 3. Create orders (each generates a trace)
curl -X POST http://localhost:8092/orders -H "Content-Type: application/json" -d '{"customer":"John","product":"Widget","quantity":5}'

# 4. View traces: http://localhost:16686
```

## Project Structure

```
go-tracing/
├── main.go                 # Entry point with Gin server
├── tracing.go              # OpenTelemetry/Jaeger setup
├── order_service.go        # Order business logic with spans
├── order_handler.go        # HTTP handlers with tracing middleware
├── models.go               # Data models
├── tracing_test.go         # Tests
├── docker-compose.yml      # Docker orchestration
├── Dockerfile              # Container build
├── test.http               # HTTP test file
└── README.md
```
