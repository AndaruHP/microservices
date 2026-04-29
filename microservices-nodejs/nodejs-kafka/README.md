# Node.js Kafka Microservice

Express service producing and consuming order events via Apache Kafka.

## Quick Start

```bash
docker-compose up -d
npm install
npm start
```

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP | Express 4 |
| Message Broker | Apache Kafka (Confluent 7.6.0) |
| Kafka Client | kafkajs 2.x |

## What You'll Learn

- Kafka producer with key-based partitioning
- Kafka consumer with consumer groups
- Topic creation via admin client
- Health checks with Kafka connectivity

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /orders | Create and publish an order |
| GET | /health | Check Kafka connectivity |

## Demo

```bash
curl -X POST http://localhost:8080/orders \
  -H "Content-Type: application/json" \
  -d '{"item":"laptop","quantity":2}'
```

## Project Structure

```
nodejs-kafka/
├── src/
│   ├── index.js       # Express entry point
│   ├── producer.js    # Kafka producer
│   ├── consumer.js    # Kafka consumer
│   └── models.js      # Validation
├── docker-compose.yml
├── test.http
├── package.json
└── README.md
```
