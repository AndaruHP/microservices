# Spring Boot + RabbitMQ

Message queue patterns with Spring AMQP and RabbitMQ — work queues, pub/sub, dead letter exchange, and message durability.

## Quick Start

1. **Start infrastructure** — Run `docker-compose up -d` to start RabbitMQ 3.13 with the Management UI (port 15672).
2. **Run the application** — Execute `mvn spring-boot:run` to start the Spring Boot app on port 8081.
3. **Test the API** — Open `test.http` in your IDE and run the requests:
   - **VS Code**: Install the "REST Client" extension, then click **Send Request**.
   - **IntelliJ**: Use the built-in HTTP Client and click the green play button.

> **Management UI**: Open http://localhost:15672 in your browser. Login with `guest` / `guest` to inspect queues, exchanges, and messages.

## Tech Stack

- **Spring Boot 3.x** — Application framework
- **Spring AMQP** — Spring abstraction over the RabbitMQ client
- **RabbitMQ** 3.13 — Message broker with Management plugin
- **Docker & Docker Compose** — Containerized infrastructure

## What You'll Learn

- **Work queues** — Distribute messages across consumers with prefetch=1
- **Pub/Sub** — TopicExchange with wildcard routing keys (`order.#`)
- **Dead Letter Exchange (DLX)** — Failed messages routed to a separate queue after max retries
- **Message durability** — Durable queues and persistent delivery mode
- **Manual acknowledgment** — Explicit `basicAck`/`basicNack` for precise control

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/actuator/health` | Health check endpoint |
| `POST` | `/messages` | Publish a message to the RabbitMQ exchange |

## Demo

**Send a message:**

```http
POST http://localhost:8081/messages
Content-Type: application/json

{"content": "test order"}
```

**Response:**

```json
{"messageId": "msg-1", "status": "sent", "exchange": "order-exchange", "routingKey": "order.created"}
```

**Dead Letter Exchange flow:**

1. Producer sends message to `order-exchange` with routing key `order.created`
2. Message routes to `order-queue` (bound with `order.#`)
3. Consumer processes the message — `basicAck` on success, `basicNack` with requeue=false on failure
4. After 3 retry attempts (exponential backoff: 1s, 2s, 4s), Spring's retry gives up
5. RabbitMQ routes the rejected message to `order-dlx` exchange (DLX on `order-queue`)
6. DLX routes it to `order-dlq` with routing key `order.dlq`
7. `DlqConsumer` logs the dead letter for inspection and reprocessing

## Project Structure

```
spring-boot-rabbitmq/
├── docker-compose.yml          # RabbitMQ + Management UI
├── pom.xml
├── test.http                   # API test requests
└── src/main/java/com/example/rabbitmq/
    ├── RabbitMqApplication.java
    ├── config/RabbitMqConfig.java
    ├── producer/MessageProducer.java
    ├── consumer/MessageConsumer.java
    ├── consumer/DlqConsumer.java
    ├── controller/MessageController.java
    └── model/Message.java
```
