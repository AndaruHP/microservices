# ruby-redis-advanced

Advanced Redis patterns in Ruby using Sinatra: distributed locks, rate limiting, caching, and Pub/Sub.

## Quick Start

```bash
cd ruby-redis-advanced
docker-compose up -d
bundle install
ruby app.rb
```

Server runs on http://localhost:8088

## Tech Stack

- **HTTP Framework:** Sinatra
- **Cache/Store:** Redis 7 (Alpine)
- **Patterns:** Distributed Locks, Rate Limiting, Caching, Pub/Sub

## What You'll Learn

- Distributed locking with Redis SET NX
- Sliding window rate limiting
- Cache-aside pattern
- Redis Pub/Sub messaging
- Connection pooling patterns

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /data/:key | Get data (with caching) |
| POST | /data/:key | Store data |
| DELETE | /data/:key | Delete data |
| POST | /data/notify | Publish Pub/Sub notification |
| GET | /rate-limit/:clientId | Check rate limit for client |
| POST | /locks/acquire/:lockKey | Acquire distributed lock |
| POST | /locks/execute/:lockKey | Execute block with lock |

## Demo

```bash
# Store data
curl -X POST http://localhost:8088/data/user:1 \
  -H "Content-Type: application/json" \
  -d '{"value":"John Doe"}'

# Get data (cached)
curl http://localhost:8088/data/user:1

# Check rate limit
curl http://localhost:8088/rate-limit/client-1

# Acquire lock
curl -X POST http://localhost:8088/locks/acquire/resource-1 \
  -H "Content-Type: application/json" \
  -d '{"client_id":"worker-1"}'

# Execute with lock
curl -X POST http://localhost:8088/locks/execute/resource-2
```

## Project Structure

```
ruby-redis-advanced/
├── Gemfile
├── config.ru
├── app.rb              # Sinatra routes
├── redis_config.rb     # Redis connection
├── lock_service.rb     # Distributed locks
├── rate_limiter.rb     # Sliding window rate limiter
├── cache_service.rb    # Cache-aside pattern
├── pubsub.rb           # Pub/Sub messaging
├── models.rb
├── docker-compose.yml
├── test.http
└── README.md
```
