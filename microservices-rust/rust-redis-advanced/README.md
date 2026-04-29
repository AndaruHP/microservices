# rust-redis-advanced

Advanced Redis patterns in Rust: distributed locks, rate limiting, caching, and Pub/Sub.

## Quick Start

```bash
docker-compose up -d
cargo run
```

Server runs on `http://localhost:8088`.

## Tech Stack

- **HTTP**: Axum
- **Redis Client**: redis + deadpool-redis (connection pool)
- **Serialization**: serde, serde_json
- **UUID**: uuid v4
- **Logging**: tracing + tracing-subscriber
- **Docker**: Redis 7 Alpine

## What You'll Learn

- Redis connection pooling with deadpool
- Distributed locking with SET NX/EX
- Rate limiting using INCR + EXPIRE
- Caching with TTL support
- Pub/Sub messaging patterns
- Connection pool management

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/data/{key}` | Get cached data |
| POST | `/data/{key}` | Store data with optional TTL |
| DELETE | `/data/{key}` | Delete cached data |
| POST | `/data/notify` | Publish Pub/Sub message |
| GET | `/rate-limit/{clientId}` | Check rate limit for client |
| POST | `/locks/acquire/{lockKey}` | Acquire distributed lock |
| POST | `/locks/execute/{lockKey}` | Execute critical section with lock |

## Demo

```bash
# Store data
curl -X POST http://localhost:8088/data/mykey \
  -H "Content-Type: application/json" \
  -d '{"key":"mykey","value":"hello","ttl":300}'

# Get data
curl http://localhost:8088/data/mykey

# Send notification
curl -X POST http://localhost:8088/data/notify \
  -H "Content-Type: application/json" \
  -d '{"channel":"news","message":"Hello!"}'

# Check rate limit
curl http://localhost:8088/rate-limit/client_1

# Acquire lock
curl -X POST http://localhost:8088/locks/acquire/resource1
```

## Project Structure

```
src/
├── main.rs            # Entry point, Axum router
├── redis_config.rs    # Redis connection pool setup
├── lock_service.rs    # Distributed lock operations
├── rate_limiter.rs    # Rate limiting with INCR/EXPIRE
├── cache_service.rs   # GET/SET/DELETE cache operations
├── pubsub.rs          # Pub/Sub notification handler
└── models.rs          # Request/response models
```
