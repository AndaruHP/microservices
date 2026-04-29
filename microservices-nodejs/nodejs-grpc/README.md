# Node.js gRPC Microservice

Express REST gateway proxying to a gRPC server with unary, streaming, and interceptor support.

## Quick Start

```bash
npm install
npm start
```

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP | Express 4 |
| gRPC | @grpc/grpc-js 1.x |
| Proto Loader | @grpc/proto-loader 0.7.x |

## What You'll Learn

- Unary RPC calls
- Server-side streaming
- Client-side streaming
- Bidirectional streaming
- gRPC interceptors for logging

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /api/orders | Create order (REST → gRPC unary) |
| GET | /api/orders/{customer} | Get orders (REST → gRPC server stream) |
| GET | /health | Health check |

## Demo

```bash
# Create an order
curl -X POST http://localhost:8083/api/orders \
  -H "Content-Type: application/json" \
  -d '{"customer":"alice","item":"laptop","quantity":2}'

# Get orders by customer
curl http://localhost:8083/api/orders/alice
```

## Project Structure

```
nodejs-grpc/
├── src/
│   ├── index.js            # Entry point
│   ├── grpcServer.js       # gRPC server with all RPC types
│   ├── grpcInterceptor.js  # Logging interceptor
│   ├── restGateway.js      # Express REST → gRPC proxy
│   └── models.js           # Validation
├── proto/
│   └── order.proto         # Protocol Buffers definition
├── test.http
├── package.json
└── README.md
```
