# Spring Boot gRPC

A complete Spring Boot + gRPC project demonstrating all four gRPC patterns, interceptors, and a REST gateway.

## Quick Start

1. **Run the application** — Execute `mvn spring-boot:run` to start the REST gateway (port 8083) and gRPC server (port 9090). No Docker required.
2. **Test the REST API** — Open `test.http` in your IDE and run the HTTP requests:
   - **VS Code**: Install the "REST Client" extension, then click **Send Request**.
   - **IntelliJ**: Use the built-in HTTP Client and click the green play button.
3. **Test gRPC directly** — Install [grpcurl](https://github.com/fullstorydev/grpcurl) and run the gRPC examples below in your terminal.

## Tech Stack

- **Spring Boot 3.3** — Application framework
- **gRPC** — High-performance RPC framework
- **Protocol Buffers** — Language-neutral serialization format
- **Java 21** — Runtime

## What You'll Learn

- **Unary RPC** — Single request, single response (`CreateOrder`)
- **Server streaming** — Single request, stream of responses (`GetOrders`)
- **Client streaming** — Stream of requests, single response (`BulkCreateOrders`)
- **Bidirectional streaming** — Both sides send streams (`Chat`)
- **gRPC interceptors** — Cross-cutting concerns like logging and auth
- **REST gateway pattern** — HTTP/JSON wrapper over gRPC for browser/client compatibility

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/api/orders` | Create an order (REST gateway → gRPC unary) |
| `GET` | `/api/orders/{customerId}` | Get orders by customer (REST gateway → gRPC server streaming) |

## Demo

**Create an order via REST:**

```http
POST http://localhost:8083/api/orders
Content-Type: application/json

{
  "customerId": "CUST-001",
  "productName": "Laptop Pro 15",
  "quantity": 2,
  "unitPrice": 1299.99
}
```

**Get orders by customer via REST:**

```http
GET http://localhost:8083/api/orders/CUST-001
```

**Direct gRPC (run in terminal):**

```bash
# Unary — Create an order
grpcurl -plaintext \
  -d '{"customerId":"CUST-001","productName":"Laptop Pro 15","quantity":2,"unitPrice":"1299.99"}' \
  localhost:9090 order.OrderService/CreateOrder

# Server streaming — Get orders by customer
grpcurl -plaintext \
  -d '{"customerId":"CUST-001"}' \
  localhost:9090 order.OrderService/GetOrdersByCustomer
```

## Project Structure

```
spring-boot-grpc/
├── pom.xml
├── test.http                       # API test requests
└── src/main/
    ├── proto/order.proto           # Protocol Buffers service definition
    └── java/com/example/grpc/
        ├── GrpcApplication.java
        ├── service/OrderGrpcService.java
        ├── interceptor/
        │   ├── LoggingInterceptor.java
        │   └── GrpcServerConfig.java
        └── rest/OrderRestController.java
```
