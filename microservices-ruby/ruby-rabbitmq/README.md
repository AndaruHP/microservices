# Ruby RabbitMQ Microservice

Message queuing service using RabbitMQ with topic exchange, DLX, and manual acknowledgment.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Sinatra |
| Message Broker | RabbitMQ (bunny gem) |
| Container | Docker Compose (RabbitMQ 3.13) |
| Testing | RSpec |

## Quick Start

```bash
# Start RabbitMQ
docker compose up -d

# Install dependencies
bundle install

# Start consumer in background
ruby -e "require 'consumer'; RabbitMQConsumer.consume" &

# Start the service
bundle exec rackup config.ru -p 8081
```

## What You'll Learn

- Topic exchange routing patterns
- Dead Letter Exchange (DLX) configuration
- Manual acknowledgment patterns
- Queue binding with routing keys
- Message durability and prefetch

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Service info |
| GET | `/health` | Health check with RabbitMQ connectivity |
| POST | `/messages` | Publish message to topic exchange |
| GET | `/messages` | List consumed messages |
| DELETE | `/messages` | Clear all messages |

## Demo

```bash
# Publish a message
curl -X POST http://localhost:8081/messages \
  -H "Content-Type: application/json" \
  -d '{"content": "test order"}'

# View consumed messages
curl http://localhost:8081/messages
```

## Project Structure

```
ruby-rabbitmq/
├── app.rb           # Sinatra application
├── config.rb        # RabbitMQ configuration
├── producer.rb      # Bunny producer (topic exchange)
├── consumer.rb      # Bunny consumer (manual ack)
├── dlq.rb           # Dead letter queue consumer
├── models.rb        # Message model
├── config.ru        # Rack config
├── Gemfile
├── docker-compose.yml
├── test.http
└── spec/
    └── app_spec.rb
```
