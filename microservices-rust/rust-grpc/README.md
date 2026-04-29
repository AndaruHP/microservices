# rust-grpc

gRPC service with REST gateway, supporting unary, server stream, client stream, and bidi stream.

## Quick Start

```bash
cargo run
```

## Tech Stack

- **HTTP:** Axum
- **gRPC:** tonic + prost
- **Async:** tokio
- **Codegen:** tonic-build

## What You'll Learn

- gRPC service definition with proto3
- Server streaming and client streaming
- Bidirectional streaming
- REST gateway pattern over gRPC
- gRPC interceptors

## API

### REST

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /api/orders | Create order (REST) |
| GET | /api/orders/{customer} | Get orders by customer |

### gRPC (port 9090)

| RPC | Type | Description |
|-----|------|-------------|
| CreateOrder | Unary | Create a single order |
| GetOrdersByCustomer | Server Stream | Stream orders for a customer |
| ProcessOrders | Client Stream | Stream orders to process |
| Chat | Bidirectional | Bidi chat stream |

## Demo

```bash
cargo run

# REST
curl -X POST http://localhost:8083/api/orders \
  -H "Content-Type: application/json" \
  -d '{"customer": "alice", "item": "laptop", "quantity": 1}'

# gRPC (use grpcurl or a gRPC client)
grpcurl -plaintext -d '{"customer":"alice","item":"laptop","quantity":1}' \
  localhost:9090 order.OrderService/CreateOrder
```

## Project Structure

```
proto/
  order.proto     — Protobuf service definition
src/
  main.rs         — Entry point, starts gRPC + HTTP servers
  grpc_server.rs  — gRPC service implementation
  grpc_interceptor.rs — Logging interceptor
  rest_gateway.rs — REST-to-gRPC gateway
  models.rs       — REST request/response types
```
