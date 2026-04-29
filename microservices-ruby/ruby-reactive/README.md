# ruby-reactive

Reactive patterns in Ruby using Sinatra: non-blocking I/O, backpressure, and streaming with PostgreSQL.

## Quick Start

```bash
cd ruby-reactive
docker-compose up -d
bundle install
ruby app.rb
```

Server runs on http://localhost:8090

## Tech Stack

- **HTTP Framework:** Sinatra
- **Async:** async gem
- **Database:** PostgreSQL 16
- **Patterns:** Non-blocking I/O, Backpressure, Streaming

## What You'll Learn

- Non-blocking I/O with async/await
- Backpressure handling with enumerators
- NDJSON streaming responses
- Database connection management
- Reactive data processing

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /users | Create a user (async) |
| GET | /users | List all users |
| PUT | /users/:id | Update a user |
| DELETE | /users/:id | Delete a user |
| GET | /users/search?q= | Search users by name/email |
| GET | /users/stream | Stream users as NDJSON |
| GET | /users/count | Get user count (async) |
| POST | /users/bulk | Bulk create users |

## Demo

```bash
# Create a user
curl -X POST http://localhost:8090/users \
  -H "Content-Type: application/json" \
  -d '{"name":"Alice","email":"alice@example.com","age":30}'

# List all users
curl http://localhost:8090/users

# Search users
curl "http://localhost:8090/users/search?q=alice"

# Stream users (NDJSON)
curl http://localhost:8090/users/stream

# Get count
curl http://localhost:8090/users/count

# Bulk create
curl -X POST http://localhost:8090/users/bulk \
  -H "Content-Type: application/json" \
  -d '{"users":[{"name":"Bob","email":"bob@example.com","age":25},{"name":"Charlie","email":"charlie@example.com","age":35}]}'
```

## Project Structure

```
ruby-reactive/
├── Gemfile
├── config.ru
├── app.rb              # Sinatra routes
├── user_service.rb     # Business logic
├── user_handler.rb     # Async handler with backpressure
├── models.rb           # User model
├── repository.rb       # PostgreSQL repository
├── docker-compose.yml
├── test.http
└── README.md
```
