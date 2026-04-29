# Python gRPC Microservice

## Quick Start

```bash
pip install -r requirements.txt

# Generate gRPC stubs (first time only)
python -m grpc_tools.protoc -Iproto --python_out=. --grpc_python_out=proto/order_pb2.py proto/order.proto

python main.py
```

## Tech Stack

- **HTTP:** FastAPI + uvicorn
- **gRPC:** grpcio + grpcio-tools
- **REST Gateway:** FastAPI wrapping gRPC patterns

## What You'll Learn

- Unary RPC (single request/response)
- Server streaming RPC
- Client streaming RPC
- Bidirectional streaming RPC
- gRPC interceptors for logging

## API

| Method | Endpoint              | Description           |
|--------|-----------------------|-----------------------|
| GET    | /health               | Health check          |
| POST   | /api/orders           | Create an order       |
| GET    | /api/orders/{customer}| Get orders by customer|
| gRPC   | OrderService/CreateOrder | Unary RPC          |
| gRPC   | OrderService/GetOrdersByCustomer | Server stream |
| gRPC   | OrderService/BatchCreateOrders | Client stream  |
| gRPC   | OrderService/Chat     | Bidirectional stream  |

## Demo

```bash
curl -X POST http://localhost:8083/api/orders -H "Content-Type: application/json" -d '{"customer":"alice","item":"laptop","quantity":1}'
curl http://localhost:8083/api/orders/alice
```

## Project Structure

```
python-grpc/
├── main.py                # FastAPI entry point
├── grpc_server.py         # gRPC server with all RPC types
├── grpc_interceptor.py    # Logging interceptor
├── rest_gateway.py        # Standalone REST gateway
├── models.py              # Pydantic models
├── proto/order.proto      # Protobuf definition
├── requirements.txt
├── test.http
└── README.md
```
