# Python Redis Advanced Microservice

## Quick Start

```bash
docker compose up -d
pip install -r requirements.txt
uvicorn main:app --port 8088
```

## Tech Stack

- **FastAPI** — Async HTTP framework
- **Redis 7** — In-memory data store
- **redis-py** — Redis Python client
- **Pydantic** — Data validation

## What You'll Learn

- Distributed locking with Redis
- Rate limiting using sorted sets
- Caching strategies with TTL
- Pub/Sub messaging patterns

## API Endpoints

| Method   | Endpoint                      | Description           |
|----------|-------------------------------|-----------------------|
| GET      | /data/{key}                   | Get cached data       |
| POST     | /data/{key}                   | Store data            |
| DELETE   | /data/{key}                   | Delete data           |
| POST     | /data/notify                  | Publish notification  |
| GET      | /rate-limit/{clientId}        | Check rate limit      |
| POST     | /locks/acquire/{lockKey}      | Acquire distributed lock |
| POST     | /locks/execute/{lockKey}      | Release lock          |

## Demo

```bash
# Store data
curl -X POST http://localhost:8088/data/mykey \
  -H "Content-Type: application/json" \
  -d '{"value":"hello redis"}'

# Acquire lock
curl -X POST http://localhost:8088/locks/acquire/resource-1 \
  -H "Content-Type: application/json" \
  -d '{"ttl":30}'
```

## Project Structure

```
python-redis-advanced/
├── main.py            # FastAPI entry point
├── redis_config.py    # Redis connection
├── lock_service.py    # Distributed locks
├── rate_limiter.py    # Rate limiting
├── cache_service.py   # Caching layer
├── pubsub.py          # Pub/Sub messaging
├── models.py          # Pydantic models
├── docker-compose.yml # Redis container
├── requirements.txt
├── test.http
└── README.md
```
