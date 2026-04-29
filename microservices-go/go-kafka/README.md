# go-kafka

Go microservice demonstrating Kafka producer/consumer patterns with HTTP API.

## Quick Start

1. Start Kafka: `docker-compose up -d`
2. Wait ~30 seconds for Kafka to initialize
3. Run the service: `go run .`
4. Test with: `curl -X POST http://localhost:8080/orders -H "Content-Type: application/json" -d '{"item":"laptop"}'`

## Tech Stack

- **HTTP:** Gin framework
- **Kafka:** confluent-kafka-go v2
- **Logging:** slog (Go 1.21+)

## What You'll Learn

- Kafka producer with async delivery reports
- Kafka consumer with consumer groups
- JSON serialization for event payloads
- Graceful shutdown with context cancellation

## API Endpoints

| Method | Endpoint       | Description           |
|--------|----------------|-----------------------|
| POST   | /orders        | Create order event    |

## Demo

```bash
# Start infrastructure
docker-compose up -d

# Run service
go run .

# Send orders
curl -X POST http://localhost:8080/orders \
  -H "Content-Type: application/json" \
  -d '{"item":"laptop"}'

curl -X POST http://localhost:8080/orders \
  -H "Content-Type: application/json" \
  -d '{"item":"keyboard"}'
```

## Project Structure

```
go-kafka/
├── main.go          # Entry point, Gin server, Kafka init
├── producer.go      # Kafka producer with delivery reports
├── consumer.go      # Kafka consumer with group ID
├── models.go        # Order and OrderEvent structs
├── docker-compose.yml # Zookeeper + Kafka (Confluent 7.6.0)
├── test.http        # HTTP test file
├── go.mod           # Go module definition
└── README.md        # This file
```
