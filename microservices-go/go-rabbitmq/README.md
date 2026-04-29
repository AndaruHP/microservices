# go-rabbitmq

Go microservice demonstrating RabbitMQ topic exchange with DLQ, manual ack, and persistent delivery.

## Quick Start

1. Start RabbitMQ: `docker-compose up -d`
2. Wait ~15 seconds for RabbitMQ to initialize
3. Run the service: `go run .`
4. Test with: `curl -X POST http://localhost:8081/messages -H "Content-Type: application/json" -d '{"content":"test order"}'`

## Tech Stack

- **HTTP:** Gin framework
- **RabbitMQ:** amqp091-go
- **Logging:** slog (Go 1.21+)

## What You'll Learn

- Topic exchange routing patterns
- Dead Letter Queue (DLX) configuration
- Manual acknowledgment (manual ack)
- Persistent delivery mode
- QoS prefetch settings

## API Endpoints

| Method | Endpoint     | Description           |
|--------|--------------|-----------------------|
| POST   | /messages    | Send message to queue |

## Demo

```bash
# Start infrastructure
docker-compose up -d

# Run service
go run .

# Send messages
curl -X POST http://localhost:8081/messages \
  -H "Content-Type: application/json" \
  -d '{"content":"test order"}'

curl -X POST http://localhost:8081/messages \
  -H "Content-Type: application/json" \
  -d '{"content":"order #12345"}'

# RabbitMQ Management UI: http://localhost:15672 (guest/guest)
```

## Project Structure

```
go-rabbitmq/
├── main.go          # Entry point, Gin server, RabbitMQ init
├── config.go        # RabbitMQ configuration
├── producer.go      # Publisher with persistent delivery
├── consumer.go      # Consumer with manual ack
├── dlq.go           # Dead letter queue consumer
├── models.go        # Message and MessageEvent structs
├── docker-compose.yml # RabbitMQ 3.13 management
├── test.http        # HTTP test file
├── go.mod           # Go module definition
└── README.md        # This file
```
