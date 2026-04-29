# Ruby Kafka Microservice

Event-driven order processing service using Kafka for message streaming.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Sinatra |
| Message Broker | Apache Kafka (ruby-kafka) |
| Container | Docker Compose (Zookeeper + Kafka) |
| Testing | RSpec |

## Quick Start

```bash
# Start Kafka infrastructure
docker compose up -d

# Install dependencies
bundle install

# Start the consumer in background
ruby -e "require 'consumer'; KafkaConsumer.consume" &

# Start the service
bundle exec rackup config.ru -p 8080
```

## What You'll Learn

- Kafka producer/consumer patterns
- Consumer groups and offset management
- Topic creation and message partitioning
- Async message delivery with ruby-kafka
- Event-driven architecture

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Service info |
| GET | `/health` | Health check with Kafka connectivity |
| POST | `/orders` | Create order, publish to Kafka |
| GET | `/orders` | List all consumed orders |

## Demo

```bash
# Create an order (publishes to order-events topic)
curl -X POST http://localhost:8080/orders \
  -H "Content-Type: application/json" \
  -d '{"item": "laptop"}'

# View consumed orders
curl http://localhost:8080/orders
```

## Project Structure

```
ruby-kafka/
├── app.rb           # Sinatra application
├── producer.rb      # Kafka producer (async)
├── consumer.rb      # Kafka consumer (consumer group)
├── models.rb        # Order model
├── config.ru        # Rack config
├── Gemfile          # Dependencies
├── docker-compose.yml
├── test.http
└── spec/
    └── app_spec.rb
```
