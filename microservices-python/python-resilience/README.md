# Python Resilience Patterns Microservice

## Quick Start

```bash
pip install -r requirements.txt
uvicorn main:app --port 8089
```

## Tech Stack

- **FastAPI** — Async HTTP framework
- **pybreaker** — Circuit breaker implementation
- **Pydantic** — Data validation
- **asyncio** — Async concurrency

## What You'll Learn

- Circuit breaker pattern for fault tolerance
- Bulkhead isolation for concurrency control
- Rate limiting to protect resources
- Retry policies with exponential backoff
- Time limiter (timeout) pattern

## API Endpoints

| Method | Endpoint                                    | Description              |
|--------|---------------------------------------------|--------------------------|
| POST   | /resilience/circuit-breaker                 | Test circuit breaker     |
| POST   | /resilience/bulkhead                        | Test bulkhead            |
| POST   | /resilience/rate-limiter                    | Test rate limiter        |
| POST   | /resilience/time-limiter                    | Test time limiter        |
| POST   | /resilience/external-service/fail           | Enable failure mode      |
| POST   | /resilience/external-service/recover        | Recover service          |
| GET    | /resilience/external-service/count          | Get call count & state   |

## Demo

```bash
# Test circuit breaker
curl -X POST http://localhost:8089/resilience/circuit-breaker

# Enable failures
curl -X POST http://localhost:8089/resilience/external-service/fail

# Check circuit state
curl http://localhost:8089/resilience/external-service/count
```

## Project Structure

```
python-resilience/
├── main.py              # FastAPI entry point
├── circuit_breaker.py   # Circuit breaker pattern
├── bulkhead.py          # Bulkhead isolation
├── rate_limiter.py      # Rate limiting
├── retry.py             # Retry + time limiter
├── time_limiter.py      # Timeout pattern
├── external_service.py  # Simulated external service
├── requirements.txt
├── test.http
└── README.md
```
