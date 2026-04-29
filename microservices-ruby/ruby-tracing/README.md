# Ruby Tracing

Distributed tracing with OpenTelemetry and Jaeger for a Sinatra microservice.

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
| Tracing | OpenTelemetry SDK |
| Exporter | Jaeger |
| Visualization | Jaeger UI |
| Container | Docker + Compose |

## What You'll Learn

- OpenTelemetry SDK setup and configuration
- Span lifecycle: creation, attributes, status, errors
- Context propagation between services
- Jaeger all-in-one deployment
- Distributed trace visualization
- Error recording on spans

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/orders` | Create a new order |
| GET | `/orders/{orderId}` | Get order by ID |

## Demo

```bash
# Create an order
curl -X POST http://localhost:8092/orders \
  -H "Content-Type: application/json" \
  -d '{"customer":"Alice","product":"Laptop","amount":999.99}'

# Get order
curl http://localhost:8092/orders/1

# View traces
open http://localhost:16686
```

## Project Structure

```
ruby-tracing/
├── Gemfile
├── config.ru
├── app.rb              # Sinatra app with tracing middleware
├── tracing.rb          # OpenTelemetry configuration
├── order_service.rb    # Business logic
├── order_handler.rb    # Route handlers with spans
├── models.rb           # Order model
├── docker-compose.yml  # App + Jaeger
├── test.http
└── README.md
```
