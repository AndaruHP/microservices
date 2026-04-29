# rust-resilience

Resilience patterns in Rust: circuit breaker, bulkhead, rate limiter, retry, and time limiter.

## Quick Start

```bash
cargo run
```

Server runs on `http://localhost:8089`.

## Tech Stack

- **HTTP**: Axum
- **Async Runtime**: tokio
- **Resilience**: Custom implementations
- **Serialization**: serde, serde_json
- **Logging**: tracing + tracing-subscriber

## What You'll Learn

- Circuit breaker pattern: preventing cascade failures
- Bulkhead pattern: isolating concurrent requests
- Rate limiting: controlling request throughput
- Retry pattern: automatic retry with configurable attempts
- Time limiter: enforcing operation timeouts
- Building resilient microservice patterns from scratch

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/resilience/circuit-breaker` | Test circuit breaker pattern |
| POST | `/resilience/bulkhead` | Test bulkhead concurrency limit |
| POST | `/resilience/rate-limiter` | Test rate limiting |
| POST | `/resilience/time-limiter` | Test time-based timeout |
| POST | `/resilience/retry` | Test retry with max attempts |
| POST | `/resilience/external-service/fail` | Mark external service as failed |
| POST | `/resilience/external-service/recover` | Recover external service |
| GET | `/resilience/external-service/count` | Get external service call count |

## Demo

```bash
# Test circuit breaker
curl -X POST http://localhost:8089/resilience/circuit-breaker

# Test bulkhead
curl -X POST http://localhost:8089/resilience/bulkhead

# Test rate limiter
curl -X POST http://localhost:8089/resilience/rate-limiter

# Test time limiter
curl -X POST http://localhost:8089/resilience/time-limiter

# Test retry
curl -X POST http://localhost:8089/resilience/retry \
  -H "Content-Type: application/json" \
  -d '{"max_retries": 5}'
```

## Project Structure

```
src/
├── main.rs              # Entry point, Axum router
├── circuit_breaker.rs   # Circuit breaker state machine
├── bulkhead.rs          # Bulkhead concurrency limiter
├── rate_limiter.rs      # Sliding window rate limiter
├── retry.rs             # Retry logic
├── time_limiter.rs      # Operation timeout enforcement
└── external_service.rs  # External service simulation + resilience endpoints
```
