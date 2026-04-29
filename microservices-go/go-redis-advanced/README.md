# go-redis-advanced

Advanced Redis patterns in Go: distributed locks, rate limiting, caching, Pub/Sub.

## Quick Start

```bash
docker-compose up -d
go mod tidy
go run .
```

Server starts on **port 8088**, Redis on **port 6379**.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Gin |
| Redis Client | go-redis/redis/v9 |
| Logging | slog (standard library) |
| Container | Redis 7 Alpine (Docker) |

## What You'll Learn

- Distributed locking with Redis (Redlock pattern)
- Token bucket rate limiting with sorted sets
- Cache-aside pattern with TTL
- Redis Pub/Sub for real-time notifications
- Concurrency-safe Redis operations

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/data/{key}` | Get cached data |
| POST | `/data/{key}` | Set data with optional TTL |
| DELETE | `/data/{key}` | Delete cached data |
| POST | `/data/notify` | Publish Pub/Sub message |
| GET | `/rate-limit/{clientId}` | Check rate limit status |
| POST | `/locks/acquire/{lockKey}` | Acquire distributed lock |
| POST | `/locks/execute/{lockKey}` | Execute operation with lock |

## Demo

```bash
# Set cached data
curl -X POST http://localhost:8088/data/user:1 \
  -H "Content-Type: application/json" \
  -d '{"value":{"name":"John"},"ttl":300}'

# Get from cache
curl http://localhost:8088/data/user:1

# Acquire lock
curl -X POST http://localhost:8088/locks/acquire/resource-1

# Check rate limit
curl http://localhost:8088/rate-limit/client-1
```

## Project Structure

```
go-redis-advanced/
├── main.go            # Entry point, Gin router
├── redis_config.go    # Redis client setup, cache wrapper
├── lock_service.go    # Distributed locking (Redlock)
├── rate_limiter.go    # Token bucket rate limiter
├── cache_service.go   # Cache-aside pattern
├── pubsub.go          # Pub/Sub publish & subscribe
├── models.go          # Request/response models
├── docker-compose.yml # Redis container
├── test.http          # HTTP test file
├── go.mod             # Go module definition
└── README.md          # This file
```
