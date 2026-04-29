# Spring Boot Distributed Tracing

A Spring Boot application demonstrating distributed tracing with OpenTelemetry and Jaeger. Covers span lifecycle, context propagation, baggage, and sampling strategies.

## Quick Start

1. **Start Jaeger:**
   ```bash
   docker-compose up -d
   ```
   This starts Jaeger all-in-one with the UI at http://localhost:16686.

2. **Run the application:**
   ```bash
   mvn spring-boot:run
   ```
   The app starts on port **8092**.

3. **Open `test.http` in your IDE and run requests:**
   - IntelliJ: Click the green play button next to each request.
   - VS Code: Install the "REST Client" extension, then click "Send Request".
   After making requests, open Jaeger UI to view the distributed traces.

## Tech Stack

- **Spring Boot 3.3.0** — Application framework
- **Java 21** — Runtime
- **OpenTelemetry 1.33.0** — Tracing SDK and API
- **Jaeger** — Distributed tracing backend and UI

## What You'll Learn

- Distributed tracing with span creation and management
- Context propagation across HTTP requests and service calls
- Baggage for passing custom key-value pairs across boundaries
- Sampling strategies: always_on, always_off, probabilistic
- Span lifecycle: start, set attributes, record exceptions, set status, end
- HTTP instrumentation via filters (server-side) and interceptors (client-side)

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/orders` | Create an order (generates a trace) |
| `GET` | `/orders/{id}` | Get order by ID (generates a trace) |
| `GET` | `/actuator/health` | Application health check |

## Demo

**Create an order:**
```bash
curl -X POST http://localhost:8092/orders \
  -H "Content-Type: application/json" \
  -d '{"productName":"Smartphone","quantity":1,"price":699.99,"customerName":"Jane Smith"}'
```

**Get an order:**
```bash
curl http://localhost:8092/orders/1
```

**View traces in Jaeger:**
1. Open http://localhost:16686
2. Select service: `spring-boot-tracing`
3. Click "Find Traces"
4. Click on a trace to see the full span hierarchy:
   - `HTTP POST /orders` (TracingFilter)
   - `createOrder` (OrderService)
   - `processPayment` (PaymentService)
   - `sendNotification` (NotificationService)

## Project Structure

```
spring-boot-tracing/
├── pom.xml
├── docker-compose.yml
├── test.http
└── src/
    ├── main/java/com/example/tracing/
    │   ├── TracingApplication.java
    │   ├── controller/OrderController.java
    │   ├── service/
    │   │   ├── OrderService.java
    │   │   ├── PaymentService.java
    │   │   └── NotificationService.java
    │   ├── filter/TracingFilter.java
    │   └── interceptor/TracingInterceptor.java
    ├── main/resources/
    │   └── application.yml
    └── test/java/com/example/tracing/
        └── TracingIntegrationTest.java
```
