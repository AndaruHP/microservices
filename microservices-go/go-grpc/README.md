# go-grpc

Go microservice demonstrating gRPC with REST gateway, streaming, and interceptors.

## Quick Start

1. Run the service: `go run .`
2. gRPC server runs on port **9090**
3. REST gateway runs on port **8083**
4. Test with: `curl -X POST http://localhost:8083/api/orders -H "Content-Type: application/json" -d '{"customer":"alice","item":"laptop","quantity":1,"price":999.99}'`

## Tech Stack

- **HTTP:** Gin framework (REST gateway)
- **gRPC:** grpc-go
- **Protobuf:** protobuf v3
- **Logging:** slog (Go 1.21+)

## What You'll Learn

- Unary RPC methods
- Server streaming RPC
- Client streaming RPC
- Bidirectional streaming RPC
- gRPC interceptors (logging)
- REST-to-gRPC gateway pattern

## API Endpoints

### REST Gateway

| Method | Endpoint              | Description              |
|--------|-----------------------|--------------------------|
| POST   | /api/orders           | Create order (REST)      |
| GET    | /api/orders/{customer}| Get orders by customer   |

### gRPC Service (proto/order.proto)

| RPC Method     | Type              | Description              |
|----------------|-------------------|--------------------------|
| CreateOrder    | Unary             | Create single order      |
| GetOrders      | Server Stream     | Stream orders by customer|
| StreamOrders   | Server Stream     | Real-time order stream   |
| BulkCreate     | Client Stream     | Bulk create orders       |
| Chat           | Bidirectional     | Chat with server         |

## Demo

```bash
# Run service
go run .

# REST API
curl -X POST http://localhost:8083/api/orders \
  -H "Content-Type: application/json" \
  -d '{"customer":"alice","item":"laptop","quantity":1,"price":999.99}'

curl http://localhost:8083/api/orders/alice

# gRPC (requires grpcurl: https://github.com/fullstorydev/grpcurl)
grpcurl -plaintext \
  -d '{"customer":"alice","item":"laptop","quantity":1,"price":999.99}' \
  localhost:9090 order.OrderService/CreateOrder

grpcurl -plaintext \
  -d '{"customer":"alice"}' \
  localhost:9090 order.OrderService/GetOrders
```

## Project Structure

```
go-grpc/
├── main.go              # Entry point, gRPC + REST servers, service impl
├── main_test.go         # Tests for REST handler and order store
├── proto/order.proto    # Protobuf service definition
├── test.http            # HTTP test file
├── go.mod               # Go module definition
└── README.md            # This file
```
