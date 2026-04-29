# Node.js Tracing Service

Distributed tracing with OpenTelemetry and Jaeger for a Node.js microservice.

## Quick Start

```bash
npm install
npm run docker:up
npm start
```

The service runs on port **8092**. Jaeger UI is at **16686**.

## Tech Stack

| Technology | Purpose |
|---|---|
| Express.js | HTTP server |
| @opentelemetry/api | Tracing API |
| @opentelemetry/sdk-node | OpenTelemetry SDK |
| @opentelemetry/exporter-jaeger | Jaeger trace exporter |
| @opentelemetry/auto-instrumentations-node | Auto-instrumentation |
| Jaeger | Distributed tracing backend |

## What You'll Learn

- Setting up OpenTelemetry SDK with Jaeger exporter
- Creating manual spans for business logic
- Recording exceptions and setting span status
- Auto-instrumentation for Express and HTTP
- Span lifecycle management
- Context propagation patterns

## API

| Method | Endpoint | Description |
|---|---|---|
| POST | `/orders` | Create a new order |
| GET | `/orders/{orderId}` | Get order by ID |

## Demo

```bash
# Start Jaeger
npm run docker:up

# Start the service
npm start

# Create an order
curl -X POST http://localhost:8092/orders \
  -H "Content-Type: application/json" \
  -d '{"customerName":"John","product":"Laptop","quantity":1,"price":999.99}'

# Get the order
curl http://localhost:8092/orders/1

# View traces in Jaeger UI
open http://localhost:16686
```

## Project Structure

```
nodejs-tracing/
├── src/
│   ├── index.js           # Express entry point
│   ├── tracing.js         # OpenTelemetry SDK setup
│   ├── orderService.js    # Business logic with spans
│   ├── orderHandler.js    # Route handlers
│   └── models.js          # In-memory data store
├── docker-compose.yml     # Jaeger all-in-one
├── test.http              # HTTP test file
├── package.json
└── README.md
```
