# Python Reactive Microservice

## Quick Start

```bash
docker compose up -d
pip install -r requirements.txt
uvicorn main:app --port 8090
```

## Tech Stack

- **FastAPI** — Async HTTP framework
- **asyncpg** — Async PostgreSQL driver
- **PostgreSQL 16** — Relational database
- **Pydantic** — Data validation

## What You'll Learn

- Non-blocking I/O with async/await
- Connection pooling with asyncpg
- Server-sent streaming (NDJSON)
- Backpressure handling via async generators
- Bulk operations with transactions

## API Endpoints

| Method | Endpoint            | Description          |
|--------|---------------------|----------------------|
| POST   | /users              | Create a user        |
| GET    | /users              | List all users       |
| PUT    | /users/{id}         | Update a user        |
| DELETE | /users/{id}         | Delete a user        |
| GET    | /users/search       | Search users         |
| GET    | /users/stream       | Stream users (NDJSON)|
| GET    | /users/count        | Get user count       |
| POST   | /users/bulk         | Bulk create users    |

## Demo

```bash
# Create user
curl -X POST http://localhost:8090/users \
  -H "Content-Type: application/json" \
  -d '{"name":"John","email":"john@example.com"}'

# Stream users
curl http://localhost:8090/users/stream
```

## Project Structure

```
python-reactive/
├── main.py            # FastAPI entry point
├── user_service.py    # Business logic
├── user_handler.py    # Request handlers (in main.py)
├── models.py          # Pydantic models
├── repository.py      # Database pool & schema
├── docker-compose.yml # PostgreSQL container
├── requirements.txt
├── test.http
└── README.md
```
