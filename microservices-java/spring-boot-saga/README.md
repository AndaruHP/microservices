# Spring Boot Saga Pattern

Distributed transaction management using the **Saga Pattern** with **Transactional Outbox** and **Kafka** event choreography.

## Quick Start

1. Start the infrastructure (PostgreSQL + Kafka):
   ```bash
   docker-compose up -d
   ```
   This starts PostgreSQL on port 5432 and Kafka on port 9092.

2. Run the application:
   ```bash
   mvn spring-boot:run
   ```

3. Open `test.http` in your IDE and run the requests, or use curl:
   ```bash
   curl -X POST http://localhost:8086/orders \
     -H "Content-Type: application/json" \
     -d '{"customer":"John Doe","item":"Laptop","quantity":1,"totalAmount":"999.99"}'
   ```

## Tech Stack

- Java 21
- Spring Boot 3.3
- Saga Pattern (Choreography-based)
- Transactional Outbox
- Apache Kafka
- PostgreSQL
- Spring Data JPA
- Testcontainers

## What You'll Learn

- Distributed Transactions — Maintain data consistency across services without 2PC
- Choreography vs Orchestration — Services communicate via events
- Compensation Logic — Implement rollback/compensation actions when saga steps fail
- Transactional Outbox — Ensure events are published atomically with database writes
- Kafka Event Publishing — Reliable event-driven communication

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/orders` | Create a new order (triggers saga) |
| GET | `/orders/{id}` | Get order by ID |
| GET | `/actuator/health` | Health check |
| GET | `/actuator/info` | Application info |

## Demo

### Create an order

```bash
curl -X POST http://localhost:8086/orders \
  -H "Content-Type: application/json" \
  -d '{"customer":"John Doe","item":"Laptop","quantity":1,"totalAmount":"999.99"}'
```

Response:
```json
{
  "orderId": "uuid-here",
  "status": "SHIPPED"
}
```

### Get order status

```bash
curl http://localhost:8086/orders/{orderId}
```

### Observe saga steps in logs

```
Executing saga step: approve-order
Executing saga step: process-payment
Executing saga step: ship-order
```

## Project Structure

```
spring-boot-saga/
├── pom.xml
├── docker-compose.yml
├── test.http
└── src/main/java/com/example/saga/
    ├── SagaApplication.java
    ├── config/
    │   └── SagaConfig.java
    ├── controller/
    │   └── OrderController.java
    ├── event/
    │   └── OrderEvents.java
    ├── listener/
    │   └── OrderEventListener.java
    ├── model/
    │   ├── Order.java
    │   └── OutboxEvent.java
    ├── repository/
    │   ├── OrderRepository.java
    │   └── OutboxRepository.java
    └── service/
        ├── OutboxService.java
        └── SagaService.java
```
