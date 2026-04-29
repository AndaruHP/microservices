# go-resilience

Resilience patterns in Go: circuit breaker, bulkhead, retry, rate limiter, time limiter.

## Quick Start

```bash
go mod tidy
go run .
```

Server starts on **port 8089**. No external dependencies.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Gin |
| Circuit Breaker | sony/gobreaker |
| Logging | slog (standard library) |
| Rate Limiter | Token bucket (custom) |

## What You'll Learn

- Circuit breaker pattern (open/closed/half-open states)
- Bulkhead pattern (concurrency limiting)
- Retry with exponential backoff
- Token bucket rate limiting
- Time limiter (timeout enforcement)
- Fault tolerance in distributed systems

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/resilience/circuit-breaker` | Call with circuit breaker protection |
| POST | `/resilience/bulkhead` | Execute with concurrency limit |
| POST | `/resilience/rate-limiter` | Check rate limit |
| POST | `/resilience/time-limiter` | Execute with timeout |
| POST | `/resilience/retry` | Retry with exponential backoff |
| POST | `/resilience/external-service/fail` | Simulate service failure |
| POST | `/resilience/external-service/recover` | Simulate service recovery |
| GET | `/resilience/external-service/count` | Get call count |

## Demo

```bash
# Circuit breaker
curl -X POST http://localhost:8089/resilience/circuit-breaker

# Bulkhead
curl -X POST http://localhost:8089/resilience/bulkhead \
  -H "Content-Type: application/json" \
  -d '{"duration": 500}'

# Rate limiter
curl -X POST http://localhost:8089/resilience/rate-limiter

# Time limiter
curl -X POST http://localhost:8089/resilience/time-limiter \
  -H "Content-Type: application/json" \
  -d '{"duration": 1000}'
```

## Project Structure

```
go-resilience/
├── main.go             # Entry point, Gin router
├── circuit_breaker.go  # Circuit breaker (gobreaker)
├── bulkhead.go         # Bulkhead concurrency limiter
├── rate_limiter.go     # Token bucket rate limiter
├── retry.go            # Retry with exponential backoff
├── time_limiter.go     # Timeout enforcement
├── external_service.go # Simulated external service
├── test.http           # HTTP test file
├── go.mod              # Go module definition
└── README.md           # This file
```
