# ruby-api-gateway

API Gateway with dynamic routing, rate limiting, and circuit breaker built on Sinatra.

## Quick Start

```bash
cd ruby-api-gateway
bundle install
ruby app.rb
```

## Tech Stack

- **HTTP**: Sinatra
- **Proxy**: rack-proxy / Net::HTTP
- **Server**: Puma

## What You'll Learn

- API Gateway pattern for microservices
- Dynamic request routing and proxying
- Rate limiting with sliding window
- Circuit breaker pattern for fault tolerance
- Upstream service configuration

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Gateway info |
| GET | `/health` | Health check |
| * | `/api/orders/**` | Orders service proxy |
| * | `/api/users/**` | Users service proxy |
| * | `/api/products/**` | Products service proxy |

## Demo

```bash
# Gateway info
curl http://localhost:8080/

# Proxy to orders service
curl http://localhost:8080/api/orders

# Proxy to users service
curl http://localhost:8080/api/users
```

## Project Structure

```
ruby-api-gateway/
├── Gemfile
├── config.ru
├── app.rb          # Sinatra entry point
├── gateway.rb      # Proxy & circuit breaker
├── middleware.rb   # Rate limiter
├── config.rb       # Upstream configuration
├── test.http
└── README.md
```
