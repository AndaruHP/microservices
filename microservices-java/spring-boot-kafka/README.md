# Spring Boot + Kafka

Event-driven messaging with Apache Kafka and Spring Kafka, demonstrating producer/consumer patterns with order event processing.

## Quick Start

1. **Start infrastructure** — Run `docker-compose up -d` to start Zookeeper (port 2181) and Kafka (port 9092) using Confluent Platform 7.6.0.
2. **Run the application** — Execute `mvn spring-boot:run` to start the Spring Boot app on port 8080.
3. **Test the API** — Open `test.http` in your IDE and run the requests:
   - **VS Code**: Install the "REST Client" extension, then click **Send Request**.
   - **IntelliJ**: Use the built-in HTTP Client and click the green play button.

## Tech Stack

- **Spring Boot 3.x** — Application framework
- **Spring Kafka** — Kafka integration for Spring
- **Apache Kafka** (Confluent 7.6.0) — Distributed event streaming platform
- **Zookeeper** — Kafka coordination service
- **Docker & Docker Compose** — Containerized infrastructure

## What You'll Learn

- Producer/consumer patterns with `KafkaTemplate` and `@KafkaListener`
- Topic design — publishing to the `order-events` topic
- Consumer groups — using `order-group` for coordinated consumption
- JSON serialization/deserialization with type mapping
- At-least-once delivery with consumer group offset management and deduplication tracking

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/actuator/health` | Health check endpoint |
| `POST` | `/orders` | Create an order and publish to Kafka topic `order-events` |

## Demo

**Create an order:**

```http
POST http://localhost:8080/orders
Content-Type: application/json

{"item": "laptop"}
```

**Response:**

```json
{"orderId": "a1b2c3d4-...", "status": "sent"}
```

**Console output:**

```
Producer: Sending event: OrderEvent{orderId='a1b2c3d4-...', item='laptop'}
Consumer: Received event: orderId=a1b2c3d4-..., type=ORDER_CREATED
```

## Project Structure

```
spring-boot-kafka/
├── docker-compose.yml          # Zookeeper + Kafka containers
├── pom.xml
├── test.http                   # API test requests
└── src/main/java/com/example/kafka/
    ├── KafkaApplication.java
    ├── producer/OrderProducer.java
    ├── consumer/OrderConsumer.java
    ├── controller/OrderController.java
    └── model/OrderEvent.java
```
