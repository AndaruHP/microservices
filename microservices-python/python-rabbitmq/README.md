# Python RabbitMQ Microservice

## Quick Start

```bash
docker compose up -d
pip install -r requirements.txt
python main.py
```

## Tech Stack

- **HTTP:** FastAPI + uvicorn
- **Message Broker:** RabbitMQ 3.13 (management UI on :15672)
- **Library:** pika

## What You'll Learn

- TopicExchange routing with pika
- Queue binding with dead-letter exchange (DLX)
- Manual acknowledgment pattern
- Persistent messages (delivery_mode=2)

## API

| Method | Endpoint       | Description          |
|--------|----------------|----------------------|
| GET    | /health        | Health check         |
| POST   | /messages      | Publish a message    |

## Demo

```bash
curl -X POST http://localhost:8081/messages -H "Content-Type: application/json" -d '{"content":"test order"}'
```

## Project Structure

```
python-rabbitmq/
├── main.py              # FastAPI entry point
├── config.py            # RabbitMQ configuration
├── producer.py          # Publisher with DLX setup
├── consumer.py          # Consumer with manual ack
├── dlq.py               # Dead-letter queue consumer
├── models.py            # Pydantic models
├── requirements.txt
├── docker-compose.yml
├── test.http
└── README.md
```
