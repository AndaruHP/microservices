# ruby-resilience

Resilience patterns in Ruby using Sinatra: circuit breaker, bulkhead, retry, rate limiter, and time limiter.

## Quick Start

```bash
cd ruby-resilience
bundle install
ruby app.rb
```

Server runs on http://localhost:8089

## Tech Stack

- **HTTP Framework:** Sinatra
- **Patterns:** Circuit Breaker, Bulkhead, Retry, Rate Limiter, Time Limiter

## What You'll Learn

- Circuit breaker pattern (closed/open/half-open states)
- Bulkhead isolation pattern
- Exponential backoff retry
- Token bucket rate limiting
- Timeout enforcement

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /resilience/circuit-breaker | Test circuit breaker |
| POST | /resilience/bulkhead | Test bulkhead isolation |
| POST | /resilience/rate-limiter | Test rate limiting |
| POST | /resilience/time-limiter | Test time limiting |
| POST | /resilience/external-service/fail | Set external service to fail |
| POST | /resilience/external-service/recover | Recover external service |
| GET | /resilience/external-service/count | Get external service stats |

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

# Simulate external service failure
curl -X POST http://localhost:8089/resilience/external-service/fail

# Check service status
curl http://localhost:8089/resilience/external-service/count

# Recover service
curl -X POST http://localhost:8089/resilience/external-service/recover
```

## Project Structure

```
ruby-resilience/
├── Gemfile
├── config.ru
├── app.rb              # Sinatra routes
├── circuit_breaker.rb  # Circuit breaker pattern
├── bulkhead.rb         # Bulkhead isolation
├── rate_limiter.rb     # Rate limiting
├── retry.rb            # Retry with backoff
├── time_limiter.rb     # Timeout enforcement
├── external_service.rb # Simulated external service
├── test.http
└── README.md
```
