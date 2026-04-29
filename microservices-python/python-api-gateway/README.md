# Python API Gateway

FastAPI API Gateway with dynamic routing, rate limiting, and circuit breaker patterns.

## Quick Start

```bash
cd python-api-gateway
pip install -r requirements.txt
uvicorn main:app --port 8080
```

## Tech Stack

- **FastAPI** — Async HTTP framework
- **httpx** — Async HTTP client for proxying
- **slowapi** — Rate limiting
- **uvicorn** — ASGI server

## What You'll Learn

- API Gateway pattern
- Dynamic request routing
- Rate limiting implementation
- Circuit breaker pattern
- Upstream service proxying

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |
| GET | `/services` | List backend services |
| * | `/api/orders/**` | Proxy to orders service |
| * | `/api/users/**` | Proxy to users service |
| * | `/api/products/**` | Proxy to products service |

## Demo

```bash
# Health check
curl http://localhost:8080/health

# List services
curl http://localhost:8080/services

# Proxy to orders
curl http://localhost:8080/api/orders

# Proxy to users
curl http://localhost:8080/api/users

# Proxy to products
curl http://localhost:8080/api/products
```

## Project Structure

```
python-api-gateway/
├── main.py          # FastAPI entry + gateway routes
├── gateway.py       # Proxy request handling
├── middleware.py    # Rate limiter + circuit breaker
├── config.py        # Service configuration
├── requirements.txt
├── test.http
└── README.md
```
