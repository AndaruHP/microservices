# Ruby gRPC Microservice

gRPC service with REST gateway supporting unary, server-stream, client-stream, and bidirectional-stream RPCs.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Sinatra (REST gateway) |
| gRPC | grpc gem |
| Protocol Buffers | google-protobuf |
| Testing | RSpec |

## Quick Start

```bash
# Install dependencies
bundle install

# Generate gRPC stubs from proto
grpc_tools_ruby_protoc -I proto --ruby_out=lib --grpc_out=lib proto/order.proto

# Start the service (HTTP on 8083, gRPC on 9090)
ruby app.rb
```

## What You'll Learn

- gRPC service definition with Protocol Buffers
- Unary RPC pattern
- Server-side streaming
- Client-side streaming
- Bidirectional streaming
- gRPC interceptors for logging/metrics
- REST-to-gRPC gateway pattern

## API

### REST Gateway (Port 8083)

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Service info |
| GET | `/health` | Health check |
| POST | `/api/orders` | Create order (REST → gRPC) |
| GET | `/api/orders/{customer}` | Get orders by customer |

### gRPC Service (Port 9090)

| RPC | Type | Description |
|-----|------|-------------|
| `CreateOrder` | Unary | Create a single order |
| `GetOrdersByCustomer` | Server Stream | Stream orders for a customer |
| `BulkCreateOrders` | Client Stream | Bulk create from streamed requests |
| `InteractiveOrders` | Bidi Stream | Interactive create/query stream |

## Demo

### REST Gateway

```bash
# Create an order
curl -X POST http://localhost:8083/api/orders \
  -H "Content-Type: application/json" \
  -d '{"customer": "alice", "item": "laptop", "quantity": 1}'

# Get orders by customer
curl http://localhost:8083/api/orders/alice
```

### gRPC (using grpcurl)

```bash
# Unary
grpcurl -plaintext -d '{"customer":"alice","item":"laptop","quantity":1}' \
  localhost:9090 order.OrderService/CreateOrder

# Server Stream
grpcurl -plaintext -d '{"customer":"alice"}' \
  localhost:9090 order.OrderService/GetOrdersByCustomer
```

## Project Structure

```
ruby-grpc/
├── app.rb                # Sinatra REST gateway
├── grpc_server.rb        # gRPC service implementation
├── grpc_interceptor.rb   # Logging interceptor
├── rest_gateway.rb       # REST → gRPC bridge
├── models.rb             # Order model
├── config.ru             # Rack config
├── proto/
│   └── order.proto       # Protocol Buffers definition
├── Gemfile
├── test.http
└── spec/
    └── app_spec.rb
```
