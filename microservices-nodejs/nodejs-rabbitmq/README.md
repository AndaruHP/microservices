# Node.js RabbitMQ Microservice

Express service with RabbitMQ topic exchange, DLQ, and manual acknowledgment.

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
| Message Broker | RabbitMQ 3.13 |
| AMQP Client | amqplib 0.10.x |

## What You'll Learn

- Topic exchange routing with wildcards
- Dead Letter Exchange (DLX) patterns
- Manual message acknowledgment
- Message prefetch and QoS

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /messages | Publish a message to the exchange |
| GET | /health | Check RabbitMQ connectivity |

## Demo

```bash
curl -X POST http://localhost:8081/messages \
  -H "Content-Type: application/json" \
  -d '{"content":"test order"}'
```

## Project Structure

```
nodejs-rabbitmq/
├── src/
│   ├── index.js       # Express entry point
│   ├── config.js      # RabbitMQ connection & topology
│   ├── producer.js    # Message publisher
│   ├── consumer.js    # Message consumer with manual ack
│   ├── dlq.js         # Dead letter queue consumer
│   └── models.js      # Validation
├── docker-compose.yml
├── test.http
├── package.json
└── README.md
```
