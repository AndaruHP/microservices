# nodejs-resilience

Resilience patterns: circuit breaker, bulkhead, retry, rate limiter, and time limiter.

## Quick Start

```bash
npm install
npm start
```

Server runs on port **8089**.

## Tech Stack

- **Runtime:** Node.js
- **HTTP:** Express
- **Resilience:** opossum (circuit breaker)

## What You'll Learn

- Circuit breaker pattern (fail fast + recover)
- Bulkhead isolation (concurrency limits)
- Exponential backoff retry
- Request rate limiting
- Timeout enforcement

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/resilience/circuit-breaker` | Trigger circuit breaker |
| POST | `/resilience/bulkhead` | Execute with bulkhead |
| POST | `/resilience/rate-limiter` | Execute with rate limiter |
| POST | `/resilience/time-limiter` | Execute with timeout |
| POST | `/resilience/external-service/fail` | Set fail mode |
| POST | `/resilience/external-service/recover` | Recover service |
| GET | `/resilience/external-service/count` | Get call count |
| POST | `/resilience/retry` | Test retry pattern |

## Demo

```bash
# Trigger circuit breaker
curl -X POST http://localhost:8089/resilience/circuit-breaker

# Set external service to fail
curl -X POST http://localhost:8089/resilience/external-service/fail

# Call will trigger circuit breaker
curl -X POST http://localhost:8089/resilience/circuit-breaker

# Recover service
curl -X POST http://localhost:8089/resilience/external-service/recover
```

## Project Structure

```
src/
  index.js             # Express entry point
  circuitBreaker.js    # Circuit breaker (opossum)
  bulkhead.js          # Bulkhead isolation
  rateLimiter.js       # Rate limiting
  retry.js             # Retry with backoff
  timeLimiter.js       # Timeout enforcement
  externalService.js   # Simulated external service
test.http              # HTTP test file
```
