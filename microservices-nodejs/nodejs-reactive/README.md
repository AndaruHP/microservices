# nodejs-reactive

Reactive patterns with streams, non-blocking I/O, and backpressure handling.

## Quick Start

```bash
docker-compose up -d
npm install
npm start
```

Server runs on port **8090**. PostgreSQL available on port **5432**.

## Tech Stack

- **Runtime:** Node.js
- **HTTP:** Express
- **Database:** PostgreSQL 16
- **DB Client:** pg (node-postgres)
- **Streams:** Node.js Readable streams

## What You'll Learn

- Non-blocking database I/O
- Streaming responses with backpressure
- Connection pooling
- Bulk operations with transactions

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/users` | Create a user |
| GET | `/users` | List all users |
| PUT | `/users/:id` | Update a user |
| DELETE | `/users/:id` | Delete a user |
| GET | `/users/search?q=` | Search users |
| GET | `/users/stream` | Stream users (NDJSON) |
| GET | `/users/count` | Get user count |
| POST | `/users/bulk` | Bulk create users |

## Demo

```bash
# Create user
curl -X POST http://localhost:8090/users \
  -H "Content-Type: application/json" \
  -d '{"name":"John","email":"john@example.com","age":30}'

# Stream users
curl http://localhost:8090/users/stream

# Bulk create
curl -X POST http://localhost:8090/users/bulk \
  -H "Content-Type: application/json" \
  -d '{"users":[{"name":"Alice","email":"a@ex.com","age":25},{"name":"Bob","email":"b@ex.com","age":28}]}'
```

## Project Structure

```
src/
  index.js           # Express entry point
  userService.js     # Business logic
  userHandler.js     # Request handlers
  models.js          # User model
  repository.js      # PostgreSQL repository
docker-compose.yml   # PostgreSQL container
test.http            # HTTP test file
```
