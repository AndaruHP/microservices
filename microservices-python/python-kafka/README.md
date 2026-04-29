# Python Kafka Microservice

## Quick Start

```bash
docker compose up -d
pip install -r requirements.txt
python main.py
```

## Tech Stack

- **HTTP:** FastAPI + uvicorn
- **Message Broker:** Apache Kafka (Confluent 7.6.0)
- **Library:** kafka-python

## What You'll Learn

- Kafka producer with sync send and error handling
- Kafka consumer with consumer group and auto-commit
- Async FastAPI integration with blocking Kafka calls

## API

| Method | Endpoint       | Description          |
|--------|----------------|----------------------|
| GET    | /health        | Health check         |
| POST   | /orders        | Create an order      |

## Demo

```bash
curl -X POST http://localhost:8080/orders -H "Content-Type: application/json" -d '{"item":"laptop"}'
```

## Project Structure

```
python-kafka/
├── main.py              # FastAPI entry point
├── producer.py          # Kafka producer
├── consumer.py          # Kafka consumer
├── models.py            # Pydantic models
├── requirements.txt
├── docker-compose.yml
├── test.http
└── README.md
```
