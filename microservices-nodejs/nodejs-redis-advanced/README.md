# nodejs-redis-advanced

Advanced Redis patterns: distributed locks, rate limiting, caching, and Pub/Sub.

## Quick Start

```bash
docker-compose up -d
npm install
npm start
```

Server runs on port **8088**. Redis available on port **6379**.

## Tech Stack

- **Runtime:** Node.js
- **HTTP:** Express
- **Redis Client:** ioredis
- **Redis Server:** Redis 7 Alpine

## What You'll Learn

- Distributed locking with Redis
- Token bucket rate limiting
- Cache-aside pattern
- Redis Pub/Sub messaging

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/data/:key` | Get cached data |
| POST | `/data/:key` | Store data with TTL |
| DELETE | `/data/:key` | Delete data |
| POST | `/data/notify` | Publish notification |
| GET | `/rate-limit/:clientId` | Check rate limit |
| POST | `/locks/acquire/:lockKey` | Acquire distributed lock |
| POST | `/locks/execute/:lockKey` | Execute with lock |

## Demo

```bash
# Store data
curl -X POST http://localhost:8088/data/mykey \
  -H "Content-Type: application/json" \
  -d '{"value":{"msg":"hello"},"ttl":120}'

# Acquire lock
curl -X POST http://localhost:8088/locks/acquire/resource-1 \
  -H "Content-Type: application/json" \
  -d '{"clientId":"worker-1","ttl":10000}'

# Check rate limit
curl http://localhost:8088/rate-limit/client-1?maxRequests=10&windowMs=60000
```

## Project Structure

```
src/
  index.js           # Express entry point
  redisConfig.js     # Redis connection
  lockService.js     # Distributed locks
  rateLimiter.js     # Rate limiting
  cacheService.js    # Caching layer
  pubsub.js          # Pub/Sub handler
  models.js          # Data models
docker-compose.yml   # Redis container
test.http            # HTTP test file
```
